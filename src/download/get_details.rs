use crate::data_models::db_models::*;
use crate::data_models::data_vecs::*;
use super::gen_helper::scrape_page_text_delayed;
use scraper::{Html, Selector, ElementRef};
use crate::AppError;
use sqlx::{Pool, Postgres};
use std::sync::LazyLock;
use regex::Regex;
use reqwest::Client;
use log::info;

// regex expressions

static RE_NCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"NCT[0-9]{8}").unwrap());
static RE_RMP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\([^)]*\)").unwrap());

static RE_Y: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(19|20)[0-9]{2}$").unwrap());
static RE_MY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>0?[1-9]|1[012])/(?<y>(19|20)[0-9]{2})$").unwrap());
static RE_MDY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>0?[1-9]|1[012])/(?<d>[0-9]{1,2})/(?<y>(19|20)[0-9]{2})$").unwrap());
static RE_MWY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>January|February|March|April|May|June|July|August|September|October|November|December) (?<y>(19|20)[0-9]{2})$").unwrap());
static RE_MSY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) (?<y>(19|20)[0-9]{2})$").unwrap());
static RE_MWDY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>January|February|March|April|May|June|July|August|September|October|November|December) (?<d>[0-9]{1,2}), (?<y>(19|20)[0-9]{2})$").unwrap());


// Stud page selectors

struct StudyPageSelectors {
    study_box: Selector,
    box_row: Selector,
    dd_entry: Selector,
    pp_entry: Selector,
    entry_hdr: Selector,
    pp_span: Selector,
    pp_link: Selector,
}
static SEL: LazyLock<StudyPageSelectors> = LazyLock::new(|| {
    let s = |css: &str| Selector::parse(css).expect("valid selector");
    StudyPageSelectors {
        study_box: s("div.study-box"),
        box_row: s("div.row"),
        dd_entry: s("div.col-lg-4 > p"),
        pp_entry: s("div.col-md-12 > p"),
        entry_hdr: s("b"),
        pp_span:s("span.text-break"),
        pp_link:s("a"),
    }
});


pub async fn process_summaries(client: &Client, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let  mut n = 0;
    
    let sql = "select * from sd.study_summaries";
    let summs:Vec<StudySumm> = sqlx::query_as(sql).fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    
    // Vectors to hold data
    
    let vec_size = 400;
    let mut studies = Studies::new(vec_size);
    let mut idents = StudyIdentifiers::new(vec_size);
    let mut conds =  StudyConditions::new(vec_size);
    let mut ies =  StudyIESStatements::new(vec_size);
    let mut dates =  StudyDates::new(vec_size);
    let mut feats =  StudyFeatures::new(vec_size);
    let mut rels =  StudyRelatedStudies::new(vec_size);
    
    for s in summs {
    
        let sd_sid = s.acronym;

        let mut description = "".to_string();
        if let Some(obs) = s.objectives {
            description = format!("Objectives\n{obs}");
        }
        if let Some(bg) = s.background {
            if description == "".to_string() {
                description += &format!("Background\n{bg}");
            }
            else {
                description += &format!("\nBackground\n{bg}");
            }
        }
        
        let page_url = s.biolincc_url.clone();
        let study_type = s.study_type.clone().unwrap_or_default();
        
        let st = Study {sd_sid:sd_sid.clone(), name: s.name, biolincc_url: s.biolincc_url,
            study_type: s.study_type, cohort_type: s.cohort_type, description: description};
        studies.add(&st);
           
        if let Some(bio_id) = s.accession_number {
            let id = StudyIdentifier{sd_sid: sd_sid.clone(), id_value: bio_id, id_type_id: 162}; 
            idents.add(&id);          
        }
    
        if let Some(ct_ids) = s.ctrial_ids {
            for m in RE_NCT.find_iter(&ct_ids) {
                let id = StudyIdentifier{sd_sid: sd_sid.clone(), id_value: m.as_str().to_string(), id_type_id: 120};  
                idents.add(&id);
            }
        }
        
        if let Some(condition) = s.condition {
            let terms: Vec<&str> = condition.split(';').collect();
            for t in terms {
                conds.add(&StudyCondition {sd_sid: sd_sid.clone(), condition: t.trim().to_string()});
            }
        }
    
        if let Some(partic_text) = s.participants {
            ies.add(&StudyIES {sd_sid: sd_sid.clone(), ies_statement: partic_text})
        }
        
        if let Some(d) = s.study_period {

            let d1 =  d.replace("|", ";").replace("\n", ";");    // Regularise separators for multiple dates
            let d1 =  d1.replace("Janury", "January");           // Repairing typo
            let d1 =  d1.replace("-I", "I");                     // Remove confounding additional hyphen in trial name
            let d2 = RE_RMP.replace_all(&d1, "").to_string();    // Remove bracketed text
            
            let date_pairs: Vec<&str> = d2.split(';').collect();
            
            if date_pairs.len() == 1 {                          // Single pair of dates
                
                let(start_date, end_date) = split_date_string(date_pairs[0]);
                let (start_year, start_month, start_day) = resolve_date_string(&start_date);
                let (end_year, end_month, end_day) = resolve_date_string(&end_date);

                let date_data = StudyDate{sd_sid: sd_sid.clone(), orig_string: Some(d), 
                                              start_date: Some(start_date), 
                                              end_date: Some(end_date),
                                              start_year: start_year, start_month: start_month, start_day: start_day, 
                                              end_year: end_year, end_month: end_month, end_day: end_day};
                dates.add(&date_data);
            }
            else {                                              // Multiple dates, find earliest and latest in set

                let mut earliest_year = Some(1900); let mut earliest_month = None; let mut earliest_day = None;
                let mut earliest_value = 23000000;

                let mut latest_year = Some(2300); let mut latest_month = None; let mut latest_day = None;
                let mut latest_value = 19000000;

                for dp in date_pairs {
                    let (mut start_date, end_date) = split_date_string(dp);

                    // In some cases the start date may have a prefix: rather than the end dates having trailing bracket
                    if start_date.contains(":") {  
                        let colon_split: Vec<&str> = start_date.split(':').collect();  // remove colon and preceding text
                        start_date = colon_split[1].trim().to_string();
                    }

                    let (start_year, start_month, start_day) = resolve_date_string(&start_date);
                    let (end_year, end_month, end_day) = resolve_date_string(&end_date);

                    let start_value = get_date_value(start_year, start_month, start_day);
                    let end_value = get_date_value(end_year, end_month, end_day);
                    
                    if start_value < earliest_value {
                        earliest_year = start_year;
                        earliest_month = start_month;
                        earliest_day = start_day;
                        earliest_value = start_value;
                    }

                    if end_value > latest_value {
                        latest_year = end_year;
                        latest_month = end_month;
                        latest_day = end_day;
                        latest_value = end_value;
                    }
                }
                
                let date_data = StudyDate{sd_sid: sd_sid.clone(), orig_string: Some(d), 
                                          start_date: None, end_date: Some(d2),
                                          start_year: earliest_year, start_month: earliest_month, start_day: earliest_day, 
                                          end_year: latest_year, end_month: latest_month, end_day: latest_day};
                dates.add(&date_data);
            }

        }
      
        if let Some(f) = s.design {
            
            // Try and extract features
            
            if study_type == "Clinical Trial" {
                if f.contains("phase 4") || f.contains("phase IV") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 20, type_name: "Phase".to_string(), 
                              category_id: 135, category: "Phase 4".to_string() })
                }
                else if f.contains("phase 3") || f.contains("phase III") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 20, type_name: "Phase".to_string(), 
                              category_id: 130, category: "Phase 3".to_string() })
                }
                else if f.contains("phase 2/3") || f.contains("phase II/III") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 20, type_name: "Phase".to_string(), 
                              category_id: 125, category: "Phase 2/3".to_string() })
                }
                else if f.contains("phase 2") || f.contains("phase II") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 20, type_name: "Phase".to_string(), 
                              category_id: 120, category: "Phase 2".to_string() })
                }

                
                if f.contains("randomize") || f.contains("randomly allocated") 
                        || f.contains("randomly assigned")    {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 22, type_name: "Allocation type".to_string(), 
                              category_id: 205, category: "Randomised".to_string() })
                }

                
                if f.contains("factorial") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 23, type_name: "Intervention model".to_string(), 
                              category_id: 315, category: "Factorial assignment".to_string() })
                }
                else if f.contains("crossover") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 23, type_name: "Intervention model".to_string(), 
                              category_id: 310, category: "Crossover assignment".to_string() })
                }
                else if f.contains("parallel") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 23, type_name: "Intervention model".to_string(), 
                              category_id: 305, category: "Parallel assignment".to_string() })
                }

                
                if f.contains("double-blind") || f.contains("double blind")
                       || f.contains("double-masked") || f.contains("double masked")  {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 24, type_name: "Masking".to_string(), 
                              category_id: 510, category: "Double".to_string() })
                }
                else if f.contains("single-blind") || f.contains("single blind")
                       || f.contains("single-masked") || f.contains("single masked") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 24, type_name: "Masking".to_string(), 
                              category_id: 505, category: "Single".to_string() })
                }
                else if f.contains("unmasked") || f.contains("unblinded")
                       || f.contains("open-label") || f.contains("open label") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 24, type_name: "Masking".to_string(), 
                              category_id: 500, category: "None (Open Label)".to_string() })
                } 
                else if f.contains("blinded") || f.contains("masked") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 24, type_name: "Masking".to_string(), 
                              category_id: 502, category: "Blinded (no details)".to_string() })
                } 
            }

            if study_type == "Epidemiology Study" {
                if f.contains("cohort") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 30, type_name: "Observational model".to_string(), 
                              category_id: 600, category: "Cohort".to_string() })
                }
                
                if f.contains("longitudinal") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 31, type_name: "Time perspective".to_string(), 
                              category_id: 730, category: "Longitudinal".to_string() })
                }
                else if f.contains("prospective") {
                    feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 31, type_name: "Time perspective".to_string(), 
                              category_id: 705, category: "Prospective".to_string() })
                }

                if s.has_specimens == Some(true) {
                    if let Some(mat) = s.material {
                        if mat.contains("DNA") {
                            feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 32, type_name: "Biospecimens retained".to_string(), 
                                      category_id: 805, category: "Samples with DNA".to_string() })
                        }
                        else {
                            feats.add(&StudyFeature {sd_sid: sd_sid.clone(), type_id: 32, type_name: "Biospecimens retained".to_string(), 
                                      category_id: 810, category: "Samples without DNA".to_string() })
                        }
                    }
                }
            }

            // N.B. Studies marked as *both* clinical trials and 
            // epidemiological studies are ignored, as too complex to analyse
        }

       
        // use related to identify study-study links (nature of link?)
        // May be better to use 'pools' of related studies - needs rethinking
            
        if let Some(r) = s.related {
            let rel_studies: Vec<&str> = r.split(';').collect(); 
            for t in rel_studies {
                rels.add(&StudyRelatedStudy {sd_sid: sd_sid.clone(), related_study: t.trim().to_string()});
            }   
        }
        
        // DATA OBJECTS 

        // Create record for the Biolincc page itself (Construct Id)
        // Use page_url and type - little other detail available

        // Create record for website if one listed (Construct Id)
        // essentially just the URL and type

        // If has datasets
        // Construct Id
        // Set up Dataset record
        // Construct any restrictions statement from booleans and specific restriction field

        if s.has_data == Some(true) {
            
        }
        
        // If has samples
        // Set up Samples record
        // Construct Id
        // Get list of material as sample type(s)
        // Construct any restrictions statement from booleans and specific restriction field

        if s.has_specimens == Some(true) {
            
        }
            
        // scrape study specific page for information on additional documents

        let page_text = scrape_page_text_delayed(client, &page_url, 750, 150).await?;
        let study_document = Html::parse_document(&page_text);

        // First examine details box at top of page

        let top_box = study_document.select(&SEL.study_box).next().unwrap();
        let box_rows: Vec<ElementRef> = top_box.select(&SEL.box_row).collect();
        
        if box_rows.len() >= 5 {              // should always be

            info!("");
            info!("{}", sd_sid.clone());      // for now
            
            if s.has_data == Some(true) {
                let data_date_row = box_rows[2];
                let entries: Vec<ElementRef> = data_date_row.select(&SEL.dd_entry).collect();
                if entries.len() == 2 {
                    let hdrs: Vec<ElementRef> = entries[1].select(&SEL.entry_hdr).collect();
                    if hdrs[0].inner_html() == "Dataset(s) Last Updated" {
                        let inner_text = entries[1].text().collect::<Vec<_>>().join(" ");
                        let date_last_edit = inner_text.replace("Dataset(s) Last Updated", "").trim().to_string();
                        info!("DS last edited: {}", date_last_edit);
                    }
                }
            }

            let pri_pub_row = match s.website {    // website entry inserts additional line
                Some(_) => box_rows[5],
                None => box_rows[4],
            };
            let entries: Vec<ElementRef> = pri_pub_row.select(&SEL.pp_entry).collect();
            if entries.len() == 1 {
                let hdrs: Vec<ElementRef> = entries[0].select(&SEL.entry_hdr).collect();
                if hdrs[0].inner_html() == "Primary Publication URLs" {
                    let span: Vec<ElementRef> = entries[0].select(&SEL.pp_span).collect();
                    if span[0].inner_html().trim() == "N/A" {
                        info!("No primary publication data");
                    }
                    else {
                        // process out the <a> elements
                        let links: Vec<ElementRef> = entries[0].select(&SEL.pp_link).collect(); 
                        for pp_link in links {
                            let href = pp_link.value().attr("href").unwrap_or_default();
                            info!("PP link: {href}");
                            let content = pp_link.inner_html().trim().to_string();
                            info!("PP content: {content}");
                        }
                    }
                }
                else {
                    info!("*** Can't find primary publication data!!!");
                }
            }

        }

        
        // get url of publications page, construct for use
        
        // Find and store list of study documents
        
        // process_doc_details(&page_text).await?;

        // Get list of publications
        // First get url of publi8cations page, construct for use
        
        let _url = "dummy".to_string();
        //process_public_details(&url).await?;

        n += 1;
        if n > 10 {break;}
 
    }

    studies.shrink_to_fit();
    idents.shrink_to_fit();
    conds.shrink_to_fit();
    ies.shrink_to_fit();
    dates.shrink_to_fit();
    feats.shrink_to_fit();
    rels.shrink_to_fit();

    studies.store_data(pool).await?;
    idents.store_data(pool).await?;
    conds.store_data(pool).await?;
    ies.store_data(pool).await?;
    dates.store_data(pool).await?;
    feats.store_data(pool).await?;
    rels.store_data(pool).await?;
    
    Ok(())
}


fn split_date_string(ds: &str) ->  (String, String) {

    let ds2 = ds.replace("–", "-");             // regularise n-dashes to hyphens
    let ds2 = ds2.replace(" to ", "-");         // rreplace 'to's
    let start_and_end: Vec<&str> = ds2.split('-').collect();
    if start_and_end.len() == 2 {         // all should be!
        (start_and_end[0].trim().to_string(), start_and_end[1].trim().to_string())
    }
    else {
        ("???".to_string(), "???".to_string())
    }
}


fn resolve_date_string(ds: &str) ->  (Option<i32>, Option<i32>, Option<i32>) {

    let mut year:Option<i32> = None;
    let mut month:Option<i32> = None;
    let mut day:Option<i32> = None;

    // N.B. Parsing (+.ok()) a string to i32 wraps an option around the option
    // already created from the mapping of the capture. Therefore it is 
    // necessaary to use the 'if let' pattern to simplify the first option
    // to a definite &str, before applying the parsing or the month lookup.
    // That allows the function to return the three Option<i32>s.

    if RE_Y.is_match(ds) {    // 4 digit year
        year = ds.parse::<i32>().ok();
    } 
    else if RE_MY.is_match(ds){    // month num / year
       if let Some(s_year) = RE_MY
           .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
           year = s_year.parse::<i32>().ok();
       }
       if let Some(s_month) = RE_MY
           .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
           month = s_month.parse::<i32>().ok();
       }
    }
    else if RE_MWY.is_match(ds){     // month long name year
        if let Some(s_year) = RE_MWY
            .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
            year = s_year.parse::<i32>().ok();
        }
        if let Some(s_month) = RE_MWY
            .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
            month = month_num(&s_month[0..3]);
        }
    }
    else if RE_MDY.is_match(ds){      // month num / day num / year
        if let Some(s_year) = RE_MDY
            .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
            year = s_year.parse::<i32>().ok();
        }
        if let Some(s_month) = RE_MDY
            .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
            month = s_month.parse::<i32>().ok();
        }
        if let Some(s_day) = RE_MDY
            .captures(ds).and_then(|caps| caps.name("d")).map(|m| m.as_str()) {
            day = s_day.parse::<i32>().ok();
        }
    }
    else if RE_MWDY.is_match(ds){       // month long name day num, year
        if let Some(s_year) = RE_MWDY
            .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
            year = s_year.parse::<i32>().ok();
        }
        if let Some(s_month) = RE_MWDY
            .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
            month = month_num(&s_month[0..3]);
        }
        if let Some(s_day) = RE_MWDY
            .captures(ds).and_then(|caps| caps.name("d")).map(|m| m.as_str()) {
            day = s_day.parse::<i32>().ok();
        }
    }
    else if RE_MSY.is_match(ds){    // month short name year
        if let Some(s_year) = RE_MSY
            .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
            year = s_year.parse::<i32>().ok();
        }
        if let Some(s_month) = RE_MSY
            .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
            month = month_num(s_month);
        }
    }
    else if ds == "" {
        // do nothing - keep None values (added to the DB as nulls).
    }
    else {
        year = Some(0); month = Some(0); day = Some(0);   // A someting odd signal
    }
    
    (year, month, day)
}


fn month_num(month: &str) ->  Option<i32> {
    match month {
        "Jan" => Some(1),
        "Feb" => Some(2),
        "Mar" => Some(3),
        "Apr" => Some(4),
        "May" => Some(5),
        "Jun" => Some(6),
        "Jul" => Some(7),
        "Aug" => Some(8),
        "Sep" => Some(9),
        "Oct" => Some(10),
        "Nov" => Some(11),
        "Dec" => Some(12),
        _ => None,
    }
}

    
fn get_date_value(y: Option<i32>, m: Option<i32>, d: Option<i32>) ->  i32 {

    let mut n = 0;
    if let Some(yr) = y {  // would always assume so....
        n = yr * 10000;
        if let Some(mn) = m {  
            n += mn * 100;                
        }
        if let Some(dy) = d {  
            n += dy;              
        }
    }
    n
}

/* 
async fn process_doc_details(_page_text: &str) -> Result<(), AppError> {

    


    
    Ok(())
}


async fn process_public_details(_public_url: &str) -> Result<(), AppError> {

    


    
    Ok(())
}
*/