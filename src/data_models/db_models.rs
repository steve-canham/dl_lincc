
#[derive(sqlx::FromRow)]
pub struct StudySumm {
    pub sd_sid: String,
    pub acronym: String,
    pub name: String,
    pub accession_number: Option<String>,
    
    pub biolincc_url: String,
    pub ctrial_ids: Option<String>,
    pub study_period: Option<String>,
    pub study_type: Option<String>,
    pub cohort_type: Option<String>,
    pub condition: Option<String>,

    pub objectives: Option<String>,
    pub background: Option<String>,

    pub participants: Option<String>,
    pub design: Option<String>,
    
    pub website: Option<String>,
    pub related: Option<String>,
    
    pub has_data: Option<bool>,     // false, true
    pub data_open: Option<String>,
    pub irb_app_reqd: Option<bool>,      // false, true
    pub data_comm_rest: Option<bool>,  // No, Yes, Not Applicable
    pub data_area_rest: Option<bool>,   // No, Yes, Not Applicable

    pub has_specimens: Option<bool>,         // false, true     
    pub spec_open: Option<String>,    
    pub material: Option<String>,
    pub spec_comm_rest: Option<bool>,     // No, Yes, Not Applicable
    pub spec_gen_allowed: Option<String>,   // No, Yes, Yes, For Some specimens, Not Applicable
    pub spec_gen_rest: Option<bool>,     // No, Yes, Not Applicable
    pub spec_nongen_rest: Option<bool>,  // No, Yes, Not Applicable

    pub specific_rest: Option<String>,   // Includes None, None.
}

pub struct Study {
    pub sd_sid: String,
    pub name: String,
    pub biolincc_url: String,
    pub study_type: Option<String>,
    pub cohort_type: Option<String>,
    pub description: String,
}

pub struct StudyTitle {
    pub sd_sid: String,
    pub title_text: String,
    pub is_public: Option<bool>,
    pub is_scientific: Option<bool>,
    pub is_acronym: Option<bool>,
    pub is_display: Option<bool>,
    pub comment: Option<String>,
}

pub struct StudyIdentifier {
    pub sd_sid: String,
    pub id_value: String,
    pub id_type_id: i32,
}

pub struct StudyCondition {
    pub sd_sid: String,
    pub condition: String,
}

pub struct StudyIES {
    pub sd_sid: String,
    pub ies_statement: String,
}

pub struct StudyRelatedStudy {
    pub sd_sid: String,
    pub related_study: String,
}

pub struct StudyFeature {
    pub sd_sid: String,
    pub type_id: i32,
    pub type_name: String,
    pub category_id: i32,
    pub category: String,
}

pub struct StudyDate {
    pub sd_sid: String,
    pub orig_string: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub start_year: Option<i32>,
    pub start_month: Option<i32>,
    pub start_day: Option<i32>,
    pub end_year: Option<i32>,
    pub end_month: Option<i32>,
    pub end_day: Option<i32>,
}

// Dates are reteined as ISO strings, as there is no
// date manipulation - just descriptive uses. In some
// cases they may also be partial

pub struct StudyObject {
    pub sd_sid: String,
    pub object_id: String,
    pub object_id_type: String,
    pub object_type: String,
    pub display_name: String,
    pub notes: Option<String>,
    pub date_created: Option<String>,   
    pub date_published: Option<String>,   
    pub date_updated:Option<String>,   
    pub publication_year: Option<i32>, 
    pub access_url: Option<String>,   
    pub access_type: Option<String>,   
    pub url_target_type: Option<String>,   
}


pub struct Publication {
    pub pub_id: String,
    pub pub_id_type: String,
    pub pub_type: String,
    pub display_name: String,
    pub citation: Option<String>,
    pub notes: Option<String>,
    pub date_created: Option<String>,   
    pub date_published: Option<String>,   
    pub date_updated:Option<String>,   
    pub publication_year: Option<i32>, 
}


pub struct PubInstance {
    pub inst_id: String,
    pub inst_id_type: String,
    pub inst_type: String,
    pub pub_id: String,
    pub lang_code: String,
    pub notes: Option<String>, 
    pub access_url: Option<String>,   
    pub access_type: Option<String>,   
    pub url_target_type: Option<String>,   
}


pub struct Sample {
    pub samp_id: String,
    pub samp_id_type: String,
    pub display_name: String,
    pub material: Option<String>,
    pub location_org: Option<String>,
    pub details_url: Option<String>,
    pub notes: Option<String>, 
    pub date_created: Option<String>,   
    pub date_published: Option<String>,   
    pub date_updated:Option<String>,   
    pub publication_year: Option<i32>, 
}


pub struct StudyPubLink {
    pub sd_sid: String,
    pub pub_id: String,
}

pub struct StudySampleLink {
    pub sd_sid: String,
    pub sample_id: String,
}

