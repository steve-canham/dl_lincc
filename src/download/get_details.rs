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
static RE_MSDY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<m>Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec).? (?<d>[0-9]{1,2}), (?<y>(19|20)[0-9]{2})$").unwrap());


// Stud page selectors

struct StudyPageSelectors {
    study_box: Selector,
    box_row: Selector,
    dd_entry: Selector,
    pp_entry: Selector,
    entry_hdr: Selector,
    pp_span: Selector,
    a_link: Selector,
    side_data: Selector,
}

static SEL: LazyLock<StudyPageSelectors> = LazyLock::new(|| {
    let s = |css: &str| Selector::parse(css).expect("valid selector");
    StudyPageSelectors {
        study_box: s("div.study-box"),
        box_row: s("div.row"),
        dd_entry: s("div.col-lg-4 > p"),
        pp_entry: s("div.col-md-12 > p"),
        entry_hdr: s("b"),
        pp_span: s("span.text-break"),
        a_link: s("a"),
        side_data: s("h2.detail-aside-heading"),
}});


// Struct used locally for primary publishing information

struct PriPub {
    content: String,
    link: String
}

pub async fn process_summaries(client: &Client, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let  mut n = 0;
    
    let sql = "select * from sd.study_summaries";
    let summs:Vec<StudySumm> = sqlx::query_as(sql).fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    
    // Vectors to hold data
    
    let vec_size = 400;
    let mut studies = Studies::new(vec_size);
    let mut idents = StudyIdentifiers::new(vec_size);
    let mut titles = StudyTitles::new(vec_size);
    let mut conds =  StudyConditions::new(vec_size);
    let mut ies =  StudyIESStatements::new(vec_size);
    let mut dates =  StudyDates::new(vec_size);
    let mut feats =  StudyFeatures::new(vec_size);
    let mut rels =  StudyRelatedStudies::new(vec_size);
    let mut objects =  StudyObjects::new(vec_size);
    let mut samples =  Samples::new(vec_size);
    let mut sslinks = StudySampleLinks::new(vec_size);
    
    for s in summs {
    
        let sd_sid = s.sd_sid;

        // Basic Study record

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
        
        let st = Study {sd_sid:sd_sid.clone(), name: s.name.clone(), biolincc_url: s.biolincc_url,
            study_type: s.study_type, cohort_type: s.cohort_type, description: description};
        studies.add(&st);

        // Identifiers
           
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

        // Titles - assumed both name and acronym are present

        let st = StudyTitle {sd_sid: sd_sid.clone(), title_text: s.name, is_public: Some(true), is_scientific: Some(false), 
                            is_acronym: Some(false), is_display: Some(true), comment: Some("From the NHBLI Biolincc site".to_string())};
        titles.add(&st);
        let st = StudyTitle {sd_sid: sd_sid.clone(), title_text: s.acronym, is_public: Some(false), is_scientific: Some(false), 
                            is_acronym: Some(true), is_display: Some(false), comment: None};
        titles.add(&st);

        // Conditions
                
        if let Some(condition) = s.condition {
            let terms: Vec<&str> = condition.split(';').collect();
            for t in terms {
                conds.add(&StudyCondition {sd_sid: sd_sid.clone(), condition: t.trim().to_string()});
            }
        }

        // IES like statement in participants field
        
        if let Some(partic_text) = s.participants {
            ies.add(&StudyIES {sd_sid: sd_sid.clone(), ies_statement: partic_text})
        }

        // Study start and end dates, usually partial
        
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
      
        // design features, as extracted
        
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
                    if let Some(mat) = &s.material {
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

        let so = StudyObject{
                        sd_sid: sd_sid.clone(), 
                        object_id: format!("{sd_sid}/Biolincc summary"),
                        object_id_type: "Constructed - sd_sid/object_type".to_string(),
                        object_type: "Biolincc summary".to_string(),
                        display_name: "NHLBI Biolincc summary".to_string(),
                        notes: None,
                        date_created: None,   
                        date_published: None,   
                        date_updated: None,   
                        publication_year: None, 
                        access_url: Some(page_url.clone()),
                        access_type: Some("Public".to_string()),   
                        url_target_type: Some("Web page".to_string())   
        };
        objects.add(&so);

        // Create record for website if one listed (Construct Id)
        // essentially just the URL and type

        if let Some(s) = s.website.clone(){
            let so = StudyObject{
                        sd_sid: sd_sid.clone(), 
                        object_id: format!("{sd_sid}/Study website"),
                        object_id_type: "Constructed - sd_sid/object_type".to_string(),
                        object_type: "Study website".to_string(),
                        display_name: "Study website".to_string(),
                        notes: Some("As listed on Biolinnc - may no longer be available".to_string()),
                        date_created: None,   
                        date_published: None,   
                        date_updated: None,   
                        publication_year: None, 
                        access_url: Some(s),
                        access_type: Some("Public".to_string()),   
                        url_target_type: Some("Web page".to_string())   
        };
            objects.add(&so);
        }
        
                    
        // scrape study specific page for information on dataset dates, 
        // primary publications, and additional documents
        
        let mut date_ds_last_edited: Option<String> = None;
        let page_text = scrape_page_text_delayed(client, &page_url, 1200, 150).await?;
        let study_document = Html::parse_document(&page_text);

        // First examine details box at top of page
        let mut pri_pubs: Vec<PriPub> = Vec::new();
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
                        let date_last_edited = inner_text.replace("Dataset(s) Last Updated", "").trim().to_string();
                        let (year, month, day) = resolve_date_string(&date_last_edited);
                        date_ds_last_edited = date_components_to_iso(year, month, day);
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
                        //info!("No primary publication data");
                    }
                    else {
                        // process out the <a> elements
                        let links: Vec<ElementRef> = entries[0].select(&SEL.a_link).collect(); 
                        for pp_link in links {
                            let content = pp_link.inner_html().trim().to_string();
                            let href = pp_link.value().attr("href").unwrap_or_default().to_string();
                               pri_pubs.push(PriPub{content: content, link: href})
                        }
                    }
                }
                else {
                    info!("*** Can't find primary publication data!!!");
                }
            }

            let mut pub_num = 0;
            let mut pub_ref = String::from("");
            let side_elements: Vec<ElementRef> = study_document.select(&SEL.side_data).collect();
            for se in side_elements {
                let header = se.inner_html().trim().to_string();
                if header.starts_with("<a href") {       // check for an immediate inner <a> tag
                    let pub_links: Vec<ElementRef> = se.select(&SEL.a_link).collect();
                    if pub_links.len() > 0 {      // should only be one!
                        let link_text = pub_links[0].inner_html();
                        if link_text.starts_with("Study Publications") 
                        {      
                            // derive number of pubs listed
                            // 
                            info!("Study Publications");
                            let left_br_slices: Vec<&str> = link_text.split('(').collect();
                            let num_as_string = left_br_slices[left_br_slices.len() - 1].replace(')', "").trim().to_string();
                            let pub_num_option = num_as_string.parse::<i32>().ok();
                            if let Some(n) = pub_num_option { 
                                pub_num = n;       
                                pub_ref = pub_links[0].value().attr("href").unwrap_or_default().to_string();   // raw study name ref
                            }
                        }
                    }
                }
                
                if header == "Study Documents" {
                       info!("Study Documents");
                       // get next sibling -ul
                       let ul = se.next_siblings()
                           .filter_map(ElementRef::wrap)
                           .next().unwrap();
                       let docs: Vec<ElementRef> = ul.select(&SEL.a_link).collect();
                       info!("Num docs: {}", docs.len());
                       for doc in docs {
                           let doc_name = doc.inner_html();
                           let doc_ref = doc.value().attr("href").unwrap_or_default().to_string();
                           let so = StudyObject{
                                       sd_sid: sd_sid.clone(), 
                                       object_id: format!("{sd_sid}/{doc_name}"),
                                       object_id_type: "Constructed - sd_sid/object_type".to_string(),
                                       object_type: doc_name.clone(),
                                       display_name: doc_name,
                                       notes: None,
                                       date_created: None,   
                                       date_published: None,   
                                       date_updated: None,   
                                       publication_year: None, 
                                       access_url: Some(doc_ref),
                                       access_type: Some("Public".to_string()),   
                                       url_target_type: Some("Download".to_string())   
                           };
                           objects.add(&so);
                       }
                    
                }
            }

            if pub_num > 0 {        // add the paginatioon 100 at a time
                
                info!("{pub_num}\n{pub_ref}");
                let publications_url = format!("https://biolincc.nhlbi.nih.gov{pub_ref}&d=citation&d=journal&d=pmc&d=pubmed_id&d=publication_date&d=title&page_size=100");
                process_publication_details(client, &publications_url, pri_pubs).await?;
            }

        }

        // If has datasets - Set up Object record
        // Construct any restrictions statement from booleans and specific restriction field

        if s.has_data == Some(true) {
            
            let notes = get_dataset_comments(s.irb_app_reqd, s.data_comm_rest, s.data_area_rest, s.specific_rest.clone());

            let mut date_published: Option<String> = None;
            let mut year_published: Option<i32> = None;
            if let Some(d) = &s.data_open {
                let (year, month, day) = resolve_date_string(d);
                date_published = date_components_to_iso(year, month, day);
                year_published = year;
            }
                       
            let so = StudyObject{
                        sd_sid: sd_sid.clone(), 
                        object_id: format!("{sd_sid}/IPD"),
                        object_id_type: "Constructed - sd_sid/object_type".to_string(),
                        object_type: "IPD".to_string(),
                        display_name: "IPD Datasets".to_string(),
                        notes: notes,
                        date_created: None,   
                        date_published: date_published,   
                        date_updated: date_ds_last_edited,   
                        publication_year: year_published, 
                        access_url: Some(page_url.clone()),
                        access_type: Some("Restricted".to_string()),   
                        url_target_type: Some("Access procedure (entry point)".to_string())   
            };
            objects.add(&so);
        }
        
        // If has samples - Set up Samples record
        // Construct any restrictions statement from booleans and specific restriction field
        
        if s.has_specimens == Some(true) {

            let sample_id = format!("NHLBI-{sd_sid}");
            let notes = get_sample_comments(s.spec_comm_rest, s.spec_nongen_rest, s.spec_gen_allowed.clone(), 
                               s.spec_gen_rest, s.specific_rest);
            
            let mut date_published: Option<String> = None;
            let mut year_published: Option<i32> = None;
            if let Some(d) = &s.data_open {
                let (year, month, day) = resolve_date_string(d);
                date_published = date_components_to_iso(year, month, day);
                year_published = year;
            }
            
            let smp = Sample{
                    samp_id: sample_id.clone(),
                    samp_id_type: "Constructed - holding org-sd_sid".to_string(),
                    display_name: "Samples".to_string(),
                    material: s.material,
                    location_org: Some("NHLBI".to_string()),
                    details_url: Some(page_url.clone()),
                    notes: notes,
                    date_created: None,   
                    date_published: date_published,   
                    date_updated: None,   
                    publication_year: year_published, 
            };
            samples.add(&smp);

            let sslink = StudySampleLink{sd_sid: sd_sid.clone(), sample_id: sample_id };
            sslinks.add(&sslink);
        }
        
        // get url of publications page, construct for use
        
        // Find and store list of study documents
        
        // process_doc_details(&page_text).await?;

        // Get list of publications
        // First get url of publi8cations page, construct for use

        n += 1;
        if n > 5 {break;}
 
    }

    studies.shrink_to_fit();
    idents.shrink_to_fit();
    titles.shrink_to_fit();
    conds.shrink_to_fit();
    ies.shrink_to_fit();
    dates.shrink_to_fit();
    feats.shrink_to_fit();
    rels.shrink_to_fit();
    objects.shrink_to_fit();
    samples.shrink_to_fit();
    sslinks.shrink_to_fit();
        
    studies.store_data(pool).await?;
    idents.store_data(pool).await?;
    titles.store_data(pool).await?;
    conds.store_data(pool).await?;
    ies.store_data(pool).await?;
    dates.store_data(pool).await?;
    feats.store_data(pool).await?;
    rels.store_data(pool).await?;
    objects.store_data(pool).await?;
    samples.store_data(pool).await?;
    sslinks.store_data(pool).await?;
    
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
    else if RE_MSDY.is_match(ds){       // month long name day num, year
        if let Some(s_year) = RE_MSDY
            .captures(ds).and_then(|caps| caps.name("y")).map(|m| m.as_str()) {
            year = s_year.parse::<i32>().ok();
        }
        if let Some(s_month) = RE_MSDY
            .captures(ds).and_then(|caps| caps.name("m")).map(|m| m.as_str()) {
            month = month_num(&s_month[0..3]);
        }
        if let Some(s_day) = RE_MSDY
            .captures(ds).and_then(|caps| caps.name("d")).map(|m| m.as_str()) {
            day = s_day.parse::<i32>().ok();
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


fn date_components_to_iso(year: Option<i32>, month: Option<i32>, day: Option<i32>) ->  Option<String> {

    let mut date_string = String::from("");
    if let Some(y) = year {
        date_string = format!("{y}");
        if let Some(m) = month {
            date_string = format!("{date_string}-{m}");
            if let Some(d) = day {
                date_string = format!("{date_string}-{d}");
            }
        }
    }
   
    if date_string == "".to_string() {None} else {Some(date_string)}
}


fn get_dataset_comments (irb_app_reqd: Option<bool>, data_comm_rest: Option<bool>, data_area_rest: Option<bool>, 
    specific_rest: Option<String>) -> Option<String> {

    let mut irb_notes = "".to_string();
    if irb_app_reqd == Some(true) {
        irb_notes = "IRB approval is explicitly required for secondary use of data. ".to_string();
    }

    let mut ds_notes = "".to_string();
    if data_comm_rest == Some(true) {
        if ds_notes == "".to_string() {
            ds_notes = "Restrictions are reported as being in place for data re-use by commercial companies".to_string();
        }
    }
    if data_area_rest == Some(true) {
        if ds_notes == "".to_string() {
            ds_notes = "Restrictions are reported on data use depending on the area of research. ".to_string();
        }
        else {
            ds_notes = format!("{ds_notes}, and depending on the area of research. ");
        }
    }
    else {
        if ds_notes != "".to_string() {
            ds_notes = format!("{ds_notes}. ");
        }
    }

    let mut spec_notes = "".to_string();
    if let Some(sp) = specific_rest {
         if sp.to_lowercase().contains("data") && !sp.to_lowercase().contains("data is unrestricted") {
             spec_notes = format!("Specifically: {sp}")
         }
    }
    
    let all_notes = format!("{irb_notes} {ds_notes} {spec_notes}").trim().to_string();
    if all_notes == "".to_string() {None} else {Some(all_notes)}
}


fn get_sample_comments (spec_comm_rest: Option<bool>, spec_nongen_rest: Option<bool>, 
                         spec_gen_allowed: Option<String>, spec_gen_rest: Option<bool>, specific_rest: Option<String>) -> Option<String> {

    let mut smp_notes = "".to_string();
    if spec_comm_rest == Some(true) {
        smp_notes = "Restrictions are reported as being in place for sample re-use by commercial companies".to_string()
    }
    if spec_nongen_rest == Some(true) {
        if smp_notes == "".to_string() {
            smp_notes = "Restrictions are reported on specimen use depending on the area of research. ".to_string();
        }
        else {
            smp_notes = format!("{smp_notes}, and depending on the area of research. ");
        }
    }
    else {
        if smp_notes != "".to_string() {
            smp_notes = format!("{smp_notes}. ");
        }
    }

    
    let mut gen_notes = "".to_string();
    if let Some(ga) = spec_gen_allowed  {
        match ga.as_str() {
            "Yes" => {gen_notes = "Genetic research with samples reported as allowed".to_string()},
            "Yes, For Some Specimens" => {gen_notes = "Genetic research using specimens is reported as allowed for some specimens only".to_string()},
            "No" => {gen_notes = "Genetic research with specimens is explicitly stated as not allowed".to_string()},
            _ => {},
        }
    }
    if spec_gen_rest == Some(true) {
        if gen_notes == "".to_string() {
            gen_notes = "Restrictions are reported on genetic research using specimens. ".to_string();
        }
        else {
            gen_notes = format!("{gen_notes}, with some restrictions on genetic research also being reported. ");
        }
    }
    else {
        if gen_notes != "".to_string() {
            gen_notes = format!("{gen_notes}. ");
        }
    }

    let mut spec_notes = "".to_string();
    if let Some(sp) = specific_rest {
         if sp.to_lowercase().contains("specimen") {
             spec_notes = format!("Specifically: {sp}")
         }
    }

    let all_notes = format!("{smp_notes} {gen_notes} {spec_notes}").trim().to_string();
    if all_notes == "".to_string() {None} else {Some(all_notes)}
}

 
async fn process_doc_details(_page_text: &str) -> Result<(), AppError> {

    


    
    Ok(())
}


async fn process_publication_details(client: &Client, public_url: &String, _pri_pubs: Vec<PriPub>) -> Result<(), AppError> {

    let page_text = scrape_page_text_delayed(client, public_url, 1200, 150).await?;
    let _study_document = Html::parse_document(&page_text);
       
    
    info!("page length: {}", page_text.len());


    
    Ok(())
}
