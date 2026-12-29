mod get_summary;
mod get_details;
pub mod mon_helper;
mod gen_helper;

use crate::setup::setup_structs::DownloadResult;
use gen_helper::{establish_client, scrape_page_text};
use get_details::process_summaries;
use crate::AppError;
use sqlx::{Pool, Postgres};


pub async fn scrape_website_data(base_url: &String, pool: &Pool<Postgres>) -> Result<DownloadResult, AppError> {

    let client = establish_client().await?;

    let summary_response_text = scrape_page_text(&client, base_url).await?;
    
    let summary_data = get_summary::obtain_summary_data(&summary_response_text, pool).await?;

    process_summaries(&client, pool).await?;

    Ok(summary_data)
}
