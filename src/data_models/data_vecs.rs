use crate::data_models::db_models::*;
use sqlx::{Pool, Postgres, postgres::PgQueryResult};
use crate::AppError;

pub struct StudySumms {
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
    pub irb_app_reqds: Vec<Option<bool>>,      // false, true
    pub data_comm_rests: Vec<Option<bool>>,  // No, Yes, Not Applicable
    pub data_area_rests: Vec<Option<bool>>,   // No, Yes, Not Applicable
    
    pub has_specimenss: Vec<Option<bool>>,         // false, true          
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
            irb_app_reqds: Vec::with_capacity(vsize),     // false, true
            data_comm_rests: Vec::with_capacity(vsize),// No, Yes, Not Applicable
            data_area_rests: Vec::with_capacity(vsize),// No, Yes, Not Applicable
            
            has_specimenss: Vec::with_capacity(vsize),        // false, true          
            materials: Vec::with_capacity(vsize),
            spec_comm_rests: Vec::with_capacity(vsize),    // No, Yes, Not Applicable
            spec_gen_alloweds: Vec::with_capacity(vsize), // No, Yes, Yes, For Some specimens, Not Applicable
            spec_gen_rests: Vec::with_capacity(vsize),   // No, Yes, Not Applicable
            spec_nongen_rests: Vec::with_capacity(vsize), // No, Yes, Not Applicable

            specific_rests: Vec::with_capacity(vsize),
        }
    }

    pub fn add(&mut self, r: &StudySumm) {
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
        self.irb_app_reqds.push(r.irb_app_reqd.clone());
        self.data_comm_rests.push(r.data_comm_rest.clone()); 
        self.data_area_rests.push(r.data_area_rest.clone());
        
        self.has_specimenss.push(r.has_specimens);       // false, true          
        self.materials.push(r.material.clone());
        self.spec_comm_rests.push(r.spec_comm_rest.clone());
        self.spec_gen_alloweds.push(r.spec_gen_allowed.clone());
        self.spec_gen_rests.push(r.spec_gen_rest.clone());
        self.spec_nongen_rests.push(r.spec_nongen_rest.clone());
        
        self.specific_rests.push(r.specific_rest.clone());
    }

    pub fn shrink_to_fit(&mut self) -> () {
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
        self.irb_app_reqds.shrink_to_fit();
        self.data_comm_rests.shrink_to_fit();
        self.data_area_rests.shrink_to_fit();
        
        self.has_specimenss.shrink_to_fit();   
        self.materials.shrink_to_fit();
        self.spec_comm_rests.shrink_to_fit();
        self.spec_gen_alloweds.shrink_to_fit();
        self.spec_gen_rests.shrink_to_fit();
        self.spec_nongen_rests.shrink_to_fit();
        
        self.specific_rests.shrink_to_fit();
    }
  
    pub async fn store_data(&self, pool : &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

        let sql = r#"INSERT INTO sd.study_summaries(acronym, name, accession_number, biolincc_url, ctrial_ids, study_period, study_type, 
                        cohort_type, condition, objectives, background, participants, design, website, related, 
                        has_data, irb_app_reqd, data_comm_rest, data_area_rest, has_specimens, material, spec_comm_rest, 
                        spec_gen_allowed, spec_gen_rest, spec_nongen_rest, specific_rest) 
                        SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[],
                        $8::text[], $9::text[], $10::text[], $11::text[], $12::text[], $13::text[], $14::text[], $15::text[],
                        $16::bool[], $17::bool[], $18::bool[], $19::bool[], $20::bool[], $21::text[], $22::bool[], 
                        $23::text[], $24::bool[], $25::bool[], $26::text[])"#;

        sqlx::query(sql)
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
        .bind(&self.irb_app_reqds)
        .bind(&self.data_comm_rests)
        .bind(&self.data_area_rests)
        
        .bind(&self.has_specimenss)    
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
