mod processor;
mod get_summary;
mod get_details;
pub mod mon_helper;
pub mod gen_helper;

use crate::setup::setup_structs::DownloadResult;
use crate::AppError;
use sqlx::{Pool, Postgres};

pub async fn scrape_website_data(base_url: &String, pool: &Pool<Postgres>) -> Result<DownloadResult, AppError> {

    let file_res = get_summary::obtain_summary_data(base_url, pool).await?;
    
    get_details::process_summaries(pool).await?;
    

    // get documents
    
    
    // get papers
    

    Ok(file_res)
}
