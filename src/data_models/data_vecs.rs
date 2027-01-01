use crate::data_models::db_models::*;
use sqlx::{Pool, Postgres, postgres::PgQueryResult};
use crate::AppError;

//////////////////////////////////////////////////////////////////////////////////////
//  StudySumms
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudySumms {
    pub sd_sids: Vec<String>,
    pub acronyms: Vec<String>,
    pub names: Vec<String>,
    pub acc_nums: Vec<Option<String>>,
    
    pub biolincc_urls: Vec<String>,
    pub ctrial_idss: Vec<Option<String>>,
    pub study_periods: Vec<Option<String>>,
    pub study_types: Vec<Option<String>>,
    pub cohort_types: Vec<Option<String>>,
    pub conditions: Vec<Option<String>>,

    pub objectivess: Vec<Option<String>>,
    pub backgrounds: Vec<Option<String>>,
    pub participantss: Vec<Option<String>>,
    pub designs: Vec<Option<String>>,
    
    pub websites: Vec<Option<String>>,
    pub relateds: Vec<Option<String>>,
       
    pub has_datas: Vec<Option<bool>>,     // false, true
    pub data_opens: Vec<Option<String>>,
    pub irb_app_reqds: Vec<Option<bool>>,      // false, true
    pub data_comm_rests: Vec<Option<bool>>,  // No, Yes, Not Applicable
    pub data_area_rests: Vec<Option<bool>>,   // No, Yes, Not Applicable
    
    pub has_specimenss: Vec<Option<bool>>,         // false, true    
    pub spec_opens: Vec<Option<String>>,
    pub materials: Vec<Option<String>>,
    pub spec_comm_rests: Vec<Option<bool>>,     // No, Yes, Not Applicable
    pub spec_gen_alloweds: Vec<Option<String>>,   // No, Yes, Yes, For Some specimens, Not Applicable
    pub spec_gen_rests: Vec<Option<bool>>,     // No, Yes, Not Applicable
    pub spec_nongen_rests: Vec<Option<bool>>, // No, Yes, Not Applicable

    pub specific_rests: Vec<Option<String>>,   // Includes None, None.
}


impl StudySumms{

    pub fn new(vsize: usize) -> Self {
        StudySumms { 
            sd_sids: Vec::with_capacity(vsize),
            acronyms: Vec::with_capacity(vsize),
            names: Vec::with_capacity(vsize),
            acc_nums: Vec::with_capacity(vsize),
            
            biolincc_urls: Vec::with_capacity(vsize),
            ctrial_idss: Vec::with_capacity(vsize),
            study_periods: Vec::with_capacity(vsize),
            study_types: Vec::with_capacity(vsize),
            cohort_types: Vec::with_capacity(vsize),
            conditions: Vec::with_capacity(vsize),

            objectivess: Vec::with_capacity(vsize),
            backgrounds: Vec::with_capacity(vsize),
            participantss: Vec::with_capacity(vsize),
            designs: Vec::with_capacity(vsize),
                                   
            websites: Vec::with_capacity(vsize),
            relateds: Vec::with_capacity(vsize),
            
            has_datas: Vec::with_capacity(vsize),     // false, true
            data_opens: Vec::with_capacity(vsize),   
            irb_app_reqds: Vec::with_capacity(vsize),     // false, true
            data_comm_rests: Vec::with_capacity(vsize),// No, Yes, Not Applicable
            data_area_rests: Vec::with_capacity(vsize),// No, Yes, Not Applicable
            
            has_specimenss: Vec::with_capacity(vsize),        // false, true       
            spec_opens: Vec::with_capacity(vsize),
            materials: Vec::with_capacity(vsize),
            spec_comm_rests: Vec::with_capacity(vsize),    // No, Yes, Not Applicable
            spec_gen_alloweds: Vec::with_capacity(vsize), // No, Yes, Yes, For Some specimens, Not Applicable
            spec_gen_rests: Vec::with_capacity(vsize),   // No, Yes, Not Applicable
            spec_nongen_rests: Vec::with_capacity(vsize), // No, Yes, Not Applicable

            specific_rests: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudySumm) {
        self.sd_sids.push(r.sd_sid.clone());         
        self.acronyms.push(r.acronym.clone());
        self.names.push(r.name.clone());
        self.acc_nums.push(r.accession_number.clone());
        
        self.biolincc_urls.push(r.biolincc_url.clone());
        self.ctrial_idss.push(r.ctrial_ids.clone());
        self.study_periods.push(r.study_period.clone());
        self.study_types.push(r.study_type.clone());
        self.cohort_types.push(r.cohort_type.clone());
        self.conditions.push(r.condition.clone());

        self.objectivess.push(r.objectives.clone());
        self.backgrounds.push(r.background.clone());
        self.participantss.push(r.participants.clone());
        self.designs.push(r.design.clone());
                
        self.websites.push(r.website.clone());
        self.relateds.push(r.related.clone());
        
        self.has_datas.push(r.has_data);     // false, true
        self.data_opens.push(r.data_open.clone());
        self.irb_app_reqds.push(r.irb_app_reqd.clone());
        self.data_comm_rests.push(r.data_comm_rest.clone()); 
        self.data_area_rests.push(r.data_area_rest.clone());
        
        self.has_specimenss.push(r.has_specimens);       // false, true       
        self.spec_opens.push(r.spec_open.clone());     
        self.materials.push(r.material.clone());
        self.spec_comm_rests.push(r.spec_comm_rest.clone());
        self.spec_gen_alloweds.push(r.spec_gen_allowed.clone());
        self.spec_gen_rests.push(r.spec_gen_rest.clone());
        self.spec_nongen_rests.push(r.spec_nongen_rest.clone());
        
        self.specific_rests.push(r.specific_rest.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.acronyms.shrink_to_fit();
        self.names.shrink_to_fit();
        self.acc_nums.shrink_to_fit();
        
        self.biolincc_urls.shrink_to_fit();
        self.ctrial_idss.shrink_to_fit();
        self.study_periods.shrink_to_fit();
        self.study_types.shrink_to_fit();
        self.cohort_types.shrink_to_fit();
        self.conditions.shrink_to_fit();

        self.objectivess.shrink_to_fit();
        self.backgrounds.shrink_to_fit();
        self.participantss.shrink_to_fit();
        self.designs.shrink_to_fit();
                
        self.websites.shrink_to_fit();
        self.relateds.shrink_to_fit();
        
        self.has_datas.shrink_to_fit();  
        self.data_opens.shrink_to_fit();  
        self.irb_app_reqds.shrink_to_fit();
        self.data_comm_rests.shrink_to_fit();
        self.data_area_rests.shrink_to_fit();
        
        self.has_specimenss.shrink_to_fit();   
        self.spec_opens.shrink_to_fit();   
        self.materials.shrink_to_fit();
        self.spec_comm_rests.shrink_to_fit();
        self.spec_gen_alloweds.shrink_to_fit();
        self.spec_gen_rests.shrink_to_fit();
        self.spec_nongen_rests.shrink_to_fit();
        
        self.specific_rests.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_summaries(sd_sid, acronym, name, accession_number, biolincc_url, ctrial_ids, study_period, study_type, 
                        cohort_type, condition, objectives, background, participants, design, website, related, 
                        has_data, data_open, irb_app_reqd, data_comm_rest, data_area_rest, has_specimens, spec_open, material, spec_comm_rest, 
                        spec_gen_allowed, spec_gen_rest, spec_nongen_rest, specific_rest) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[],
                        $9::text[], $10::text[], $11::text[], $12::text[], $13::text[], $14::text[], $15::text[], $16::text[],
                        $17::bool[], $18::text[], $19::bool[], $20::bool[], $21::bool[], $22::bool[], $23::text[], $24::text[], $25::bool[], 
                        $26::text[], $27::bool[], $28::bool[], $29::text[])"#;

        sqlx::query(sql)
        .bind(&self.sd_sids)    
        .bind(&self.acronyms)
        .bind(&self.names)
        .bind(&self.acc_nums)
        
        .bind(&self.biolincc_urls)
        .bind(&self.ctrial_idss)
        .bind(&self.study_periods)
        .bind(&self.study_types)
        .bind(&self.cohort_types)
        .bind(&self.conditions)

        .bind(&self.objectivess)
        .bind(&self.backgrounds)
        .bind(&self.participantss)
        .bind(&self.designs)
        
        .bind(&self.websites)
        .bind(&self.relateds)
        
        .bind(&self.has_datas)
        .bind(&self.data_opens)
        .bind(&self.irb_app_reqds)
        .bind(&self.data_comm_rests)
        .bind(&self.data_area_rests)
        
        .bind(&self.has_specimenss)    
        .bind(&self.spec_opens)
        .bind(&self.materials)
        .bind(&self.spec_comm_rests)
        .bind(&self.spec_gen_alloweds)
        .bind(&self.spec_gen_rests)
        .bind(&self.spec_nongen_rests)
        
        .bind(&self.specific_rests)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  Studies
////////////////////////////////////////////////////////////////////////////////////// 

pub struct Studies {
    pub sd_sids: Vec<String>,
    pub names: Vec<String>,
    pub biolincc_urls: Vec<String>,
    pub study_types: Vec<Option<String>>,
    pub cohort_types: Vec<Option<String>>,
    pub descriptions: Vec<String>,
}

impl Studies{

    pub fn new(vsize: usize) -> Self {
        Studies { 
            sd_sids: Vec::with_capacity(vsize),
            names: Vec::with_capacity(vsize),
            biolincc_urls: Vec::with_capacity(vsize),
            study_types: Vec::with_capacity(vsize),
            cohort_types: Vec::with_capacity(vsize),
            descriptions: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &Study) {
        self.sd_sids.push(r.sd_sid.clone());
        self.names.push(r.name.clone());
        self.biolincc_urls.push(r.biolincc_url.clone());
        self.study_types.push(r.study_type.clone());
        self.cohort_types.push(r.cohort_type.clone());
        self.descriptions.push(r.description.clone());

    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.names.shrink_to_fit();
        self.biolincc_urls.shrink_to_fit();
        self.study_types.shrink_to_fit();
        self.cohort_types.shrink_to_fit();
        self.descriptions.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.studies(sd_sid, name, biolincc_url, study_type,
                        cohort_type, description) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[],
                        $4::text[], $5::text[], $6::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.names)
        .bind(&self.biolincc_urls)
        .bind(&self.study_types)
        .bind(&self.cohort_types)
        .bind(&self.descriptions)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyIdentifiers
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyIdentifiers {
    pub sd_sids: Vec<String>,
    pub id_type_ids: Vec<i32>,
    pub id_values: Vec<String>,
}

impl StudyIdentifiers{

    pub fn new(vsize: usize) -> Self {
        StudyIdentifiers { 
            sd_sids: Vec::with_capacity(vsize),
            id_values: Vec::with_capacity(vsize),
            id_type_ids: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyIdentifier) {
        self.sd_sids.push(r.sd_sid.clone());
        self.id_values.push(r.id_value.clone());
        self.id_type_ids.push(r.id_type_id);
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.id_values.shrink_to_fit();
        self.id_type_ids.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_identifiers(sd_sid, id_value, id_type_id) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::int[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.id_values)
        .bind(&self.id_type_ids)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyTitles
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyTitles {
    pub sd_sids: Vec<String>,
        pub title_texts: Vec<String>,
    pub is_publics: Vec<Option<bool>>,
    pub is_scientifics: Vec<Option<bool>>,
    pub is_acronyms: Vec<Option<bool>>,
    pub is_displays: Vec<Option<bool>>,
    pub comments: Vec<Option<String>>,
}

impl StudyTitles{

    pub fn new(vsize: usize) -> Self {
        StudyTitles { 
            sd_sids: Vec::with_capacity(vsize),
            title_texts: Vec::with_capacity(vsize),
            is_publics: Vec::with_capacity(vsize),
            is_scientifics: Vec::with_capacity(vsize),
            is_acronyms: Vec::with_capacity(vsize),
            is_displays: Vec::with_capacity(vsize),
            comments: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyTitle) {
        self.sd_sids.push(r.sd_sid.clone());
        self.title_texts.push(r.title_text.clone());
        self.is_publics.push(r.is_public);
        self.is_scientifics.push(r.is_scientific);
        self.is_acronyms.push(r.is_acronym);
        self.is_displays.push(r.is_display);
        self.comments.push(r.comment.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.title_texts.shrink_to_fit();
        self.is_publics.shrink_to_fit();
        self.is_scientifics.shrink_to_fit();
        self.is_acronyms.shrink_to_fit();
        self.is_displays.shrink_to_fit();
        self.comments.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_titles(sd_sid, title_text, is_public, 
                        is_scientific, is_acronym, is_display, comment) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::bool[], $4::bool[],
                        $5::bool[], $6::bool[], $7::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.title_texts)
        .bind(&self.is_publics)
        .bind(&self.is_scientifics)
        .bind(&self.is_acronyms)
        .bind(&self.is_displays)
        .bind(&self.comments)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }

}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyConditions
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyConditions {
    pub sd_sids: Vec<String>,
    pub conditions: Vec<String>,
}

impl StudyConditions{

    pub fn new(vsize: usize) -> Self {
        StudyConditions { 
            sd_sids: Vec::with_capacity(vsize),
            conditions: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyCondition) {
        self.sd_sids.push(r.sd_sid.clone());
        self.conditions.push(r.condition.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.conditions.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_conditions(sd_sid, condition) 
                        SELECT * FROM UNNEST($1::text[], $2::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.conditions)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyIESStatements
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyIESStatements {
    pub sd_sids: Vec<String>,
    pub ies_statements: Vec<String>,
}

impl StudyIESStatements{

    pub fn new(vsize: usize) -> Self {
        StudyIESStatements { 
            sd_sids: Vec::with_capacity(vsize),
            ies_statements: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyIES) {
        self.sd_sids.push(r.sd_sid.clone());
        self.ies_statements.push(r.ies_statement.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.ies_statements.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_ies(sd_sid, ies_statement) 
                        SELECT * FROM UNNEST($1::text[], $2::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.ies_statements)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyRelatedStudies
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyRelatedStudies {
    pub sd_sids: Vec<String>,
    pub related_studies: Vec<String>,
}

impl StudyRelatedStudies{

    pub fn new(vsize: usize) -> Self {
        StudyRelatedStudies { 
            sd_sids: Vec::with_capacity(vsize),
            related_studies: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyRelatedStudy) {
        self.sd_sids.push(r.sd_sid.clone());
        self.related_studies.push(r.related_study.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.related_studies.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_related_studies(sd_sid, related_study) 
                        SELECT * FROM UNNEST($1::text[], $2::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.related_studies)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyFeatures
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyFeatures {
    pub sd_sids: Vec<String>,
    pub type_ids: Vec<i32>,
    pub type_names: Vec<String>,
    pub category_ids:  Vec<i32>,
    pub categories: Vec<String>,
}

impl StudyFeatures{

    pub fn new(vsize: usize) -> Self {
        StudyFeatures { 
            sd_sids: Vec::with_capacity(vsize),
            type_ids: Vec::with_capacity(vsize),
            type_names: Vec::with_capacity(vsize),
            category_ids: Vec::with_capacity(vsize),
            categories: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyFeature) {
        self.sd_sids.push(r.sd_sid.clone());
        self.type_ids.push(r.type_id);
        self.type_names.push(r.type_name.clone());
        self.category_ids.push(r.category_id);
        self.categories.push(r.category.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.type_ids.shrink_to_fit();
        self.type_names.shrink_to_fit();
        self.category_ids.shrink_to_fit();
        self.categories.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_features(sd_sid, type_id, type_name, 
                        category_id, category) 
                        SELECT * FROM UNNEST($1::text[], $2::int[], $3::text[], 
                        $4::int[], $5::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.type_ids)
        .bind(&self.type_names)
        .bind(&self.category_ids)
        .bind(&self.categories)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyDates
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyDates {
    pub sd_sids: Vec<String>,
    pub orig_strings: Vec<Option<String>>,
    pub start_dates: Vec<Option<String>>,
    pub end_dates: Vec<Option<String>>,
    pub start_years: Vec<Option<i32>>,
    pub start_months: Vec<Option<i32>>,
    pub start_days: Vec<Option<i32>>,
    pub end_years: Vec<Option<i32>>,
    pub end_months: Vec<Option<i32>>,
    pub end_days: Vec<Option<i32>>,
}

impl StudyDates{

    pub fn new(vsize: usize) -> Self {
        StudyDates { 
            sd_sids: Vec::with_capacity(vsize),
            orig_strings: Vec::with_capacity(vsize),
            start_dates: Vec::with_capacity(vsize),
            end_dates: Vec::with_capacity(vsize),
            start_years: Vec::with_capacity(vsize),
            start_months: Vec::with_capacity(vsize),
            start_days: Vec::with_capacity(vsize),
            end_years: Vec::with_capacity(vsize),
            end_months: Vec::with_capacity(vsize),
            end_days: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyDate) {
        self.sd_sids.push(r.sd_sid.clone());
        self.orig_strings.push(r.orig_string.clone());
        self.start_dates.push(r.start_date.clone());
        self.end_dates.push(r.end_date.clone());
        self.start_years.push(r.start_year);
        self.start_months.push(r.start_month);
        self.start_days.push(r.start_day);
        self.end_years.push(r.end_year);
        self.end_months.push(r.end_month);
        self.end_days.push(r.end_day);
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.orig_strings.shrink_to_fit();
        self.start_dates.shrink_to_fit();
        self.end_dates.shrink_to_fit();
        self.start_years.shrink_to_fit();
        self.start_months.shrink_to_fit();
        self.start_days.shrink_to_fit();
        self.end_years.shrink_to_fit();
        self.end_months.shrink_to_fit();
        self.end_days.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_dates(sd_sid, orig_string, start_date, end_date, 
                        start_year, start_month, start_day,
                        end_year, end_month, end_day) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[],
                        $5::int[], $6::int[], $7::int[], $8::int[], $9::int[], $10::int[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.orig_strings)
        .bind(&self.start_dates)
        .bind(&self.end_dates)
        .bind(&self.start_years)
        .bind(&self.start_months)
        .bind(&self.start_days)
        .bind(&self.end_years)
        .bind(&self.end_months)
        .bind(&self.end_days)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudyObjects
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyObjects {
    pub sd_sids: Vec<String>,
    pub object_ids: Vec<String>,
    pub object_id_types: Vec<String>,
    pub object_types: Vec<String>,
    pub display_names: Vec<String>,
    pub notess: Vec<Option<String>>,
    pub date_createds: Vec<Option<String>>,   
    pub date_publisheds: Vec<Option<String>>,    
    pub date_updateds:Vec<Option<String>>,
    pub publication_years: Vec<Option<i32>>,
    pub access_urls: Vec<Option<String>>,
    pub access_types: Vec<Option<String>>,  
    pub url_target_types: Vec<Option<String>>,   
}

impl StudyObjects{

    pub fn new(vsize: usize) -> Self {
        StudyObjects { 
            sd_sids: Vec::with_capacity(vsize),
            object_ids: Vec::with_capacity(vsize),
            object_id_types: Vec::with_capacity(vsize),
            object_types: Vec::with_capacity(vsize),
            display_names: Vec::with_capacity(vsize),
            notess: Vec::with_capacity(vsize),
            date_createds: Vec::with_capacity(vsize),
            date_publisheds: Vec::with_capacity(vsize),
            date_updateds: Vec::with_capacity(vsize),
            publication_years: Vec::with_capacity(vsize),
            access_urls: Vec::with_capacity(vsize),
            access_types: Vec::with_capacity(vsize),
            url_target_types: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyObject) {
        self.sd_sids.push(r.sd_sid.clone());
        self.object_ids.push(r.object_id.clone());
        self.object_id_types.push(r.object_id_type.clone());
        self.object_types.push(r.object_type.clone());
        self.display_names.push(r.display_name.clone());
        self.notess.push(r.notes.clone());
        self.date_createds.push(r.date_created.clone());
        self.date_publisheds.push(r.date_published.clone());
        self.date_updateds.push(r.date_updated.clone());
        self.publication_years.push(r.publication_year);
        self.access_urls.push(r.access_url.clone());
        self.access_types.push(r.access_type.clone());
        self.url_target_types.push(r.url_target_type.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.object_ids.shrink_to_fit();
        self.object_id_types.shrink_to_fit();
        self.object_types.shrink_to_fit();
        self.display_names.shrink_to_fit();
        self.notess.shrink_to_fit();
        self.date_createds.shrink_to_fit();
        self.date_publisheds.shrink_to_fit();
        self.date_updateds.shrink_to_fit();
        self.publication_years.shrink_to_fit();
        self.access_urls.shrink_to_fit();
        self.access_types.shrink_to_fit();
        self.url_target_types.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_objects(sd_sid, object_id, object_id_type, object_type, 
                        display_name, notes, date_created, date_published, date_updated, 
                        publication_year, access_url, access_type, url_target_type) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[],
                        $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], $10::int[],
                        $11::text[], $12::text[], $13::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.object_ids)
        .bind(&self.object_id_types)
        .bind(&self.object_types)
        .bind(&self.display_names)
        .bind(&self.notess)
        .bind(&self.date_createds)
        .bind(&self.date_publisheds)
        .bind(&self.date_updateds)
        .bind(&self.publication_years)
        .bind(&self.access_urls)
        .bind(&self.access_types)
        .bind(&self.url_target_types)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}


//////////////////////////////////////////////////////////////////////////////////////
//  Publications
////////////////////////////////////////////////////////////////////////////////////// 

pub struct Publications {
    pub pub_ids: Vec<String>,
    pub pub_id_types: Vec<String>,
    pub pub_types: Vec<String>,
    pub display_names: Vec<String>,
    pub citations: Vec<Option<String>>,
    pub notess: Vec<Option<String>>,
    pub date_createds: Vec<Option<String>>,   
    pub date_publisheds: Vec<Option<String>>, 
    pub date_updateds: Vec<Option<String>>, 
    pub publication_years: Vec<Option<i32>>,
}

impl Publications{

    pub fn new(vsize: usize) -> Self {
        Publications { 
            pub_ids: Vec::with_capacity(vsize),
            pub_id_types: Vec::with_capacity(vsize),
            pub_types: Vec::with_capacity(vsize),
            display_names: Vec::with_capacity(vsize),
            citations: Vec::with_capacity(vsize),
            notess: Vec::with_capacity(vsize),
            date_createds: Vec::with_capacity(vsize),
            date_publisheds: Vec::with_capacity(vsize),
            date_updateds: Vec::with_capacity(vsize),
            publication_years: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &Publication) {
        self.pub_ids.push(r.pub_id.clone());
        self.pub_id_types.push(r.pub_id_type.clone());
        self.pub_types.push(r.pub_type.clone());
        self.display_names.push(r.pub_type.clone());
        self.citations.push(r.citation.clone());
        self.notess.push(r.notes.clone());
        self.date_createds.push(r.date_created.clone());
        self.date_publisheds.push(r.date_published.clone());
        self.date_updateds.push(r.date_updated.clone());
        self.publication_years.push(r.publication_year);
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.pub_ids.shrink_to_fit();
        self.pub_id_types.shrink_to_fit();
        self.pub_types.shrink_to_fit();
        self.display_names.shrink_to_fit();
        self.citations.shrink_to_fit();
        self.notess.shrink_to_fit();
        self.date_createds.shrink_to_fit();
        self.date_publisheds.shrink_to_fit();
        self.date_updateds.shrink_to_fit();
        self.publication_years.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.publications(pub_id, pub_id_type, pub_type, display_name, 
                        citation, notes, date_created, date_published, date_updated, publication_year) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[],
                        $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], $10::int[])"#;
        sqlx::query(sql)
        .bind(&self.pub_ids)
        .bind(&self.pub_id_types)
        .bind(&self.pub_types)
        .bind(&self.display_names)
        .bind(&self.citations)
        .bind(&self.notess)
        .bind(&self.date_createds)
        .bind(&self.date_publisheds)
        .bind(&self.date_updateds)
        .bind(&self.publication_years)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  PubInstances
////////////////////////////////////////////////////////////////////////////////////// 

pub struct PubInstances {
    pub inst_ids: Vec<String>,
    pub inst_id_types: Vec<String>,
    pub inst_types: Vec<String>,
    pub pub_ids: Vec<String>,
    pub lang_codes: Vec<String>,
    pub notess: Vec<Option<String>>,
    pub access_urls: Vec<Option<String>>,  
    pub access_types: Vec<Option<String>>, 
    pub url_target_types: Vec<Option<String>>,   
}

impl PubInstances{

    pub fn new(vsize: usize) -> Self {
        PubInstances { 
            inst_ids: Vec::with_capacity(vsize),
            inst_id_types: Vec::with_capacity(vsize),
            inst_types: Vec::with_capacity(vsize),
            pub_ids: Vec::with_capacity(vsize),
            lang_codes: Vec::with_capacity(vsize),
            notess: Vec::with_capacity(vsize),
            access_urls: Vec::with_capacity(vsize),
            access_types: Vec::with_capacity(vsize),
            url_target_types: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &PubInstance) {
        self.inst_ids.push(r.inst_id.clone());
        self.inst_id_types.push(r.inst_id_type.clone());
        self.inst_types.push(r.inst_type.clone());
        self.pub_ids.push(r.pub_id.clone());
        self.lang_codes.push(r.lang_code.clone());
        self.notess.push(r.notes.clone());
        self.access_urls.push(r.access_url.clone());
        self.access_types.push(r.access_type.clone());
        self.url_target_types.push(r.url_target_type.clone());
    }


    pub fn shrink_to_fit(&mut self) -> () {
        self.inst_ids.shrink_to_fit();
        self.inst_id_types.shrink_to_fit();
        self.inst_types.shrink_to_fit();
        self.pub_ids.shrink_to_fit();
        self.lang_codes.shrink_to_fit();
        self.notess.shrink_to_fit();
        self.access_urls.shrink_to_fit();
        self.access_types.shrink_to_fit();
        self.url_target_types.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.publication_instances(inst_id, inst_id_type, inst_type, pub_id, 
                        lang_code, notes, access_url,access_type, url_target_type) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[],
                        $5::text[], $6::text[], $7::text[], $8::text[], $9::text[])"#;
        sqlx::query(sql)
        .bind(&self.inst_ids)
        .bind(&self.inst_id_types)
        .bind(&self.inst_types)
        .bind(&self.pub_ids)
        .bind(&self.lang_codes)
        .bind(&self.notess)
        .bind(&self.access_urls)
        .bind(&self.access_types)
        .bind(&self.url_target_types)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}


//////////////////////////////////////////////////////////////////////////////////////
//  Samples
////////////////////////////////////////////////////////////////////////////////////// 

pub struct Samples {
    pub samp_ids: Vec<String>,
    pub samp_id_types: Vec<String>,
    pub display_names: Vec<String>,
    pub materials: Vec<Option<String>>,
    pub location_orgs: Vec<Option<String>>,
    pub details_urls: Vec<Option<String>>, 
    pub notess: Vec<Option<String>>,
    pub date_createds: Vec<Option<String>>, 
    pub date_publisheds: Vec<Option<String>>, 
    pub date_updateds:Vec<Option<String>>, 
    pub publication_years: Vec<Option<i32>>,
}


impl Samples{
    pub fn new(vsize: usize) -> Self {
        Samples { 
            samp_ids: Vec::with_capacity(vsize),
            samp_id_types: Vec::with_capacity(vsize),
            display_names: Vec::with_capacity(vsize),
            materials: Vec::with_capacity(vsize),
            location_orgs: Vec::with_capacity(vsize),
            details_urls: Vec::with_capacity(vsize),
            notess: Vec::with_capacity(vsize),
            date_createds: Vec::with_capacity(vsize),
            date_publisheds: Vec::with_capacity(vsize),
            date_updateds: Vec::with_capacity(vsize),
            publication_years: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &Sample) {
        self.samp_ids.push(r.samp_id.clone());
        self.samp_id_types.push(r.samp_id_type.clone());
        self.display_names.push(r.display_name.clone());
        self.materials.push(r.material.clone());
        self.location_orgs.push(r.location_org.clone());
        self.details_urls.push(r.details_url.clone());
        self.notess.push(r.notes.clone());
        self.date_createds.push(r.date_created.clone());
        self.date_publisheds.push(r.date_published.clone());
        self.date_updateds.push(r.date_updated.clone());
        self.publication_years.push(r.publication_year);
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.samp_ids.shrink_to_fit();
        self.samp_id_types.shrink_to_fit();
        self.display_names.shrink_to_fit();
        self.materials.shrink_to_fit();
        self.location_orgs.shrink_to_fit();
        self.details_urls.shrink_to_fit();
        self.notess.shrink_to_fit();
        self.date_createds.shrink_to_fit();
        self.date_publisheds.shrink_to_fit();
        self.date_updateds.shrink_to_fit();
        self.publication_years.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.samples(samp_id, samp_id_type, display_name, material, 
                        location_org, details_url, notes,
                        date_created, date_published, date_updated, publication_year) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[],
                        $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], 
                        $10::text[], $11::int[])"#;
        sqlx::query(sql)
        .bind(&self.samp_ids)
        .bind(&self.samp_id_types)
        .bind(&self.display_names)
        .bind(&self.materials)
        .bind(&self.location_orgs)
        .bind(&self.details_urls)
        .bind(&self.notess)
        .bind(&self.date_createds)
        .bind(&self.date_publisheds)
        .bind(&self.date_updateds)
        .bind(&self.publication_years)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}


//////////////////////////////////////////////////////////////////////////////////////
//  StudyPubLinks
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudyPubLinks {
    pub sd_sids: Vec<String>,
    pub pub_ids: Vec<String>,
}

impl StudyPubLinks{

    pub fn new(vsize: usize) -> Self {
        StudyPubLinks { 
            sd_sids: Vec::with_capacity(vsize),
            pub_ids: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudyPubLink) {
        self.sd_sids.push(r.sd_sid.clone());
        self.pub_ids.push(r.pub_id.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.pub_ids.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_public_links(sd_sid, pub_id) 
                        SELECT * FROM UNNEST($1::text[], $2::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.pub_ids)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}

//////////////////////////////////////////////////////////////////////////////////////
//  StudySampleLinks
////////////////////////////////////////////////////////////////////////////////////// 

pub struct StudySampleLinks {
    pub sd_sids: Vec<String>,
    pub sample_ids: Vec<String>,
}

impl StudySampleLinks{

    pub fn new(vsize: usize) -> Self {
        StudySampleLinks { 
            sd_sids: Vec::with_capacity(vsize),
            sample_ids: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudySampleLink) {
        self.sd_sids.push(r.sd_sid.clone());
        self.sample_ids.push(r.sample_id.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
        self.sd_sids.shrink_to_fit();
        self.sample_ids.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_sample_links(sd_sid, sample_id) 
                        SELECT * FROM UNNEST($1::text[], $2::text[])"#;
        sqlx::query(sql)
        .bind(&self.sd_sids)
        .bind(&self.sample_ids)
        .execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))
    }
}
