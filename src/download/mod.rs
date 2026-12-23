mod processor;
pub mod mon_helper;
pub mod gen_helper;

use crate::data_models::data_vecs::*;
use crate::data_models::db_models::*;
use crate::helpers::string_extensions::*;
use crate::setup::setup_structs::DownloadResult;
use crate::AppError;
use sqlx::{Pool, Postgres};
use reqwest::Client;
use scraper::{Html, Selector, ElementRef};

use log::info;

pub async fn obtain_summary_data(base_url: &String, pool: &Pool<Postgres>) -> Result<DownloadResult, AppError> {

    let client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .connect_timeout(std::time::Duration::from_secs(5))
            .build()?;

    let response = client.get(base_url)
        .send().await?;

    let response_text = response.text().await?;
    
    let mut summ_recs = StudySumms::new(400);
    let mut file_res = DownloadResult::new();

    let document = Html::parse_document(&response_text);

    let table_selector = Selector::parse("#results-table-wrapper").unwrap();
    let row_selector = Selector::parse("tr").unwrap();
    
    let name_selector = Selector::parse("td._name > a").unwrap();
    let acronym_selector = Selector::parse("td._acronym > a").unwrap();
    let resources_selector = Selector::parse("td._available_resources > div").unwrap();
    let period_selector = Selector::parse("td._period > div").unwrap();
    let accnum_selector = Selector::parse("td._accession_number > div").unwrap();
    let biolincc_url_selector = Selector::parse("td._biolincc_url > a").unwrap();
    let ctrial_selector = Selector::parse("td._clinical_trial_urls > div").unwrap();
    let cohort_selector = Selector::parse("td._cohort_type > div").unwrap();
    let conds_selector = Selector::parse("td._conditions > div").unwrap();
    let drest_selector = Selector::parse("td._data_restrictions_commuse > div").unwrap();
    let srest_selector = Selector::parse("td._specimen_restrictions_commuse > div").unwrap();
    let darea_selector = Selector::parse("td._data_restrictions_area_of_research > div").unwrap();
    let design_selector = Selector::parse("td._design > div").unwrap();
    let extrasd_selector = Selector::parse("td._extra_study_details_headers > div").unwrap();
    let sgenrest_selector = Selector::parse("td._specimen_restrictions_genetic > div").unwrap();
    let sgenallow_selector = Selector::parse("td._specimen_genetic_allowed > div").unwrap();
    let hasspec_selector = Selector::parse("td._has_specimens > div").unwrap();
    let hasdata_selector = Selector::parse("td._has_data > div").unwrap();
    let irbrest_selector = Selector::parse("td._restrictions_irb_approval > div").unwrap();
    let puds_selector = Selector::parse("td._is_public_use_dataset > div").unwrap();
    let mat_selector = Selector::parse("td._mat_types > div").unwrap();
    let srestnongen_selector = Selector::parse("td._specimen_restrictions_nongenetic > div").unwrap();
    let spcons_selector = Selector::parse("td._specific_consent_restrictions > div").unwrap();
    let website_selector = Selector::parse("td._website > div").unwrap();
    let stper_selector = Selector::parse("td._study_period > div").unwrap();
    let study_type_selector = Selector::parse("td._study_type > div").unwrap();
    let bg_selector = Selector::parse("td._background > div").unwrap();
    let pts_selector = Selector::parse("td._participants > div").unwrap();
    let relsts_selector = Selector::parse("td._related_studies > div").unwrap();

    let mut n = 0;
    let mut added = 0;

    let results_tables: Vec<ElementRef> = document.select(&table_selector).collect();
    match results_tables.len() {
        1 => {},  
        _ => { let msg = "No (or multiple) div with id 'results-table-wrapper' found - cannot proceed.";
               return Err(AppError::MissingProgramParameter(msg.to_string()))},
    }
    let results_table = results_tables[0];
    
    for (row_num, row) in results_table.select(&row_selector).enumerate() {
        if row_num > 0 {            // skip over initial header row
            
            let acronyms: Vec<ElementRef> = row.select(&acronym_selector).collect();
            let mut acronym = get_string_from(acronyms);
            let mut add = true;
            if acronym.ends_with("(non-BioLINCC)") {

                // Ignore 6 of these 8 non-biolinnc resources - 
                // They are either not studies or are duplicated by bio-lincc studies.

                if acronym.starts_with("LAM") || acronym.starts_with("REDS IV-RESPONSE") {
                    acronym = acronym.replace("(non-BioLINCC)", "").trim().to_string();
                }
                else {
                    add = false;
                }
            }

            if add {   

                let names: Vec<ElementRef> = row.select(&name_selector).collect();
                let acc_nums: Vec<ElementRef> = row.select(&accnum_selector).collect();
                let urls: Vec<ElementRef> = row.select(&biolincc_url_selector).collect();
                let tids: Vec<ElementRef> = row.select(&ctrial_selector).collect();
                let periods: Vec<ElementRef> = row.select(&stper_selector).collect();
                let study_types: Vec<ElementRef> = row.select(&study_type_selector).collect();
                let cohort_types: Vec<ElementRef> = row.select(&cohort_selector).collect();
                let coll_types: Vec<ElementRef> = row.select(&period_selector).collect();
                let backgrounds: Vec<ElementRef> = row.select(&bg_selector).collect();
                let designs: Vec<ElementRef> = row.select(&design_selector).collect();
                let participants: Vec<ElementRef> = row.select(&pts_selector).collect();
                let conditions: Vec<ElementRef> = row.select(&conds_selector).collect();
                let addit_features: Vec<ElementRef> = row.select(&extrasd_selector).collect();
                let websites: Vec<ElementRef> = row.select(&website_selector).collect();
                let relateds: Vec<ElementRef> = row.select(&relsts_selector).collect();
                let resources: Vec<ElementRef> = row.select(&resources_selector).collect();
                let has_datas: Vec<ElementRef> = row.select(&hasdata_selector).collect();
                let public_uses: Vec<ElementRef> = row.select(&puds_selector).collect();
                let has_specs: Vec<ElementRef> = row.select(&hasspec_selector).collect();
                let materials: Vec<ElementRef> = row.select(&mat_selector).collect();
                let data_comm_rests: Vec<ElementRef> = row.select(&drest_selector).collect();
                let data_area_rests: Vec<ElementRef> = row.select(&darea_selector).collect();
                let irb_app_reqds: Vec<ElementRef> = row.select(&irbrest_selector).collect();
                let spec_comm_rests: Vec<ElementRef> = row.select(&srest_selector).collect();
                let spec_gen_rests: Vec<ElementRef> = row.select(&sgenrest_selector).collect();
                let spec_gen_alloweds: Vec<ElementRef> = row.select(&sgenallow_selector).collect();
                let spec_nongen_rests: Vec<ElementRef> = row.select(&srestnongen_selector).collect();
                let specific_rests: Vec<ElementRef> = row.select(&spcons_selector).collect();

                let study_summary = StudySumm {
                    name: get_string_from(names),
                    acronym: acronym,
                    acc_num: get_string_option_from(acc_nums),
                    biolincc_url: get_string_from(urls),
                    ctrial_ids: get_string_option_from(tids),
                    study_period: get_string_option_from(periods),
                    study_type: get_string_from(study_types),
                    cohort_type: get_string_option_from(cohort_types),
                    collection_type: get_string_from(coll_types),
                    background: get_cleaned_string_option_from(backgrounds),
                    design: get_cleaned_string_option_from(designs),
                    participants: get_cleaned_string_option_from(participants),
                    condition: get_string_option_from(conditions),
                    addit_feature: get_string_option_from(addit_features),
                    website: get_string_option_from(websites),
                    related: get_string_option_from(relateds),
                    resources_available: get_string_from(resources),
                    has_data: get_bool_option(has_datas),  
                    is_public_use: get_bool_option(public_uses), 
                    has_specimens: get_bool_option(has_specs),    
                    material: get_string_option_from(materials),
                    data_comm_rest: get_bool_option(data_comm_rests),
                    data_area_rest: get_bool_option(data_area_rests), 
                    irb_app_reqd: get_bool_option(irb_app_reqds),  
                    spec_comm_rest: get_bool_option(spec_comm_rests), 
                    spec_gen_rest: get_bool_option(spec_gen_rests), 
                    spec_gen_allowed: get_string_option_from(spec_gen_alloweds),  
                    spec_nongen_rest: get_bool_option(spec_nongen_rests), 
                    specific_rest: get_specific_rest_option(specific_rests),  
                };

                summ_recs.add(&study_summary);
                added += 1;
            }

            n = row_num as i32;
        }
    }

    summ_recs.shrink_to_fit();
    summ_recs.store_data(pool).await?;

    file_res.num_checked = n;
    file_res.num_added = added;
    file_res.num_downloaded = added;

    info!("");
    info!("total rows checked: {n}");
    info!("total records downloaded: {added}");
    
    Ok(file_res)

}


// Use only for those fields that can be guaranteed to be present 
// name, acronym, BIOLINCC link etc.

fn get_string_from(nodes: Vec<ElementRef>) -> String {
    nodes[0].inner_html().trim().to_string()
}

// Use for string fields that may not be present (empty td)

fn get_string_option_from(nodes: Vec<ElementRef>) -> Option<String> {
    let td_content = nodes[0].inner_html().trim().to_string();
     match td_content.as_str() {
        "" => None,
        _ => Some(td_content),
     }
}

// Use for long string fields that may need the text cleaning

fn get_cleaned_string_option_from(nodes: Vec<ElementRef>) -> Option<String> {
    get_string_option_from(nodes).clean_multiline()
}

// For boolean fields that use Yes, No, or True, False, or Not Applicable

fn get_bool_option(nodes: Vec<ElementRef>) -> Option<bool> {
    let td_content = nodes[0].inner_html().trim().to_string();
    match td_content.as_str() {
        "" => None,
        "Not Applicable" => None,
        "Yes" => Some(true), 
        "True" => Some(true), 
        _ => Some(false), 
    }
}

// Use only for specific restrictions text field

fn get_specific_rest_option(nodes: Vec<ElementRef>) -> Option<String> {
    let td_content = nodes[0].inner_html().trim().to_string();
    match td_content.as_str() {
       "" => None,
       _ if td_content.starts_with("None") => None,
       _ => Some(td_content),
    }
}



