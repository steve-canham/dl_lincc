
pub mod setup;
pub mod err;
pub mod data_models;
pub mod helpers;
mod download;
mod sql;

use download::mon_helper::{get_next_download_id, update_dl_event_record};
use crate::sql::create_sd_tables::create_sd_tables;
use crate::sql::create_ad_tables::create_ad_tables;
use err::AppError;
use std::ffi::OsString;

pub async fn run(args: Vec<OsString>) -> Result<(), AppError> {

    let cli = setup::get_command_line_args(args)?;
    let config = setup::get_config_file_args()?;
    let params = setup::combine_args(cli, config)?;
    
    let mon_pool = setup::db_pars::get_mon_db_pool().await?;  // pool for the monitoring db
    let src_pool = setup::db_pars::get_src_db_pool().await?;  // pool for the source specific db
    setup::establish_log(&params)?;
    
    // Download type is constant - reading data by web scraping
    // First recreate the sd schema tables, get Id of this download,
    // then import the data into the sd tables
    // before updating the download record.
    
    if params.importing {
        
        create_sd_tables(&src_pool).await?;
        let dl_id = get_next_download_id("All, scraped from Biolinnc web site", &mon_pool).await?;
        let res = download::scrape_website_data(&params.base_url, &src_pool).await?;
        update_dl_event_record (dl_id, res, &mon_pool).await?;
        
    }

    if params.transforming {
        create_ad_tables(&src_pool).await?;   // recreated each time

    }
    
    Ok(())  
}



