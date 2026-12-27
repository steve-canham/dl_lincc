use crate::data_models::db_models::*;
use crate::data_models::data_vecs::*;
use crate::AppError;
use sqlx::{Pool, Postgres};
use std::sync::LazyLock;
use regex::Regex;

// regex expressions

static RE_NCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"NCT[0-9]{8}").unwrap());

pub async fn process_summaries(pool: &Pool<Postgres>) -> Result<(), AppError> {

    let sql = "select * from sd.study_summaries";
    let summs:Vec<StudySumm> = sqlx::query_as(sql).fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    
    // vectors to hold data
    let vec_size = 400;
    let mut studies = Studies::new(vec_size);
    let mut idents = StudyIdentifiers::new(vec_size);
    let mut conds =  StudyConditions::new(vec_size);
    let mut ies =  StudyIESStatements::new(vec_size);
    let mut dates =  StudyDates::new(vec_size);
    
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

        let st = Study {sd_sid:sd_sid.clone(), name: s.name, biolincc_url: s.biolincc_url,
            study_type: s.study_type, cohort_type: s.cohort_type, description: description};
        studies.add(&st);
        
        // let url = s.biolincc_url;
    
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


            let date_data = StudyDate{sd_sid: sd_sid.clone(), orig_string: Some(d), 
                                      start_year: None, start_month: None, start_day: None, 
                                      end_year: None, end_month: None, end_day: None};
            dates.add(&date_data);
        }
            
    }
  

    studies.shrink_to_fit();
    idents.shrink_to_fit();
    conds.shrink_to_fit();
    ies.shrink_to_fit();
    dates.shrink_to_fit();

    studies.store_data(pool).await?;
    idents.store_data(pool).await?;
    conds.store_data(pool).await?;
    ies.store_data(pool).await?;
    dates.store_data(pool).await?;
    
   
    // use study period for start and end year, months, if ended or not.
    // August 2019 – May 2022
    // 2011 – 2017 are most common formats
    // also 01/2007 - 03/2009
    // 1991 -
    // 1972-
    // 6/24/2016-1/8/2018
    // 1/1/2020 – 3/30/2022
    // June 2007 - July 2010 (BASALT) | May 2008 - May 2010 (TALC)
    // August 2000 – September 2009 (Randomized Controlled Trial)\nAugust 2008 – December 2011 (Follow-Up Study I)\n January 2012 – December 2016 (Follow-Up Study II)
    // January 2011 – June 2014 (Protocol 1); January 2013 – March 2014 (Protocol 2)
    // December 2010 – June 2014 (CRHI); January 2012 – September 2015 (SimCard)
    // December 2010 - May 2014 (Protocol 1)\nJune 2010 - August 2010 (Protocol 2: Phase 1)\nAugust 2010 - December 2010 (Protocol 2: Phase 2)\nMarch 2011 - October 2011 (Protocol 2: Phase 3)\nMay 2011 - January 2014 (Protocol 3)\nMay 2011 - February 2014 (Protocol 4)
    //October 2010 – May 2014 (CARRS Surveillance); October 2010 – June 2014 (CARRS Translational Trial); 2014 – 2017 (Solan Surveillance Study)
    //September 2010 – February 2014 (Protocol 1); May 2012 – April 2014 (Protocol 2); April 2013 – January 2014 (Protocol 3)
    //January 2011 – March 2014 (Protocol 1); January 2012 – March 2014 (Protocol 2)
    // 
    // 
    // use website for data object, type website
      
    // use related to identify study-study links (nature of link?)
           
    // use design, addit features for features
        
    // use resources_available, 'Specimens and Study Datasets', 'Study Datasets', 'Specimens'
    // and...
    // use has data, is public use, for data objects of type data
    // use data restriction fields for notes on any restrictions
    // use has data, has specimens, material for data objects of type specimen
    // use specimen restiction fields for notes on any restrictions
    // use specific restrictions for either or both

    Ok(())
}