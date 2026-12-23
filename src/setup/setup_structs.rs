use std::path::PathBuf;


#[derive(Debug)]
pub struct CliPars {
    pub importing: bool,
    pub transforming: bool,
    pub coding: bool,
}

pub struct InitParams {
    pub base_url: String,
    pub log_folder_path: PathBuf,
    pub importing: bool,
    pub transforming: bool,
    pub coding: bool,
}

#[derive(Clone)]
pub struct DownloadResult {
    pub num_checked: i32,
    pub num_downloaded: i32,
    pub num_added: i32,
}

impl DownloadResult {
    pub fn new() -> Self {
        DownloadResult {  
        num_checked: 0,
        num_downloaded: 0,
        num_added: 0,
        }
   }

   pub fn add(&self, other: DownloadResult ) -> Self {
        DownloadResult {  
            num_checked: self.num_checked + other.num_checked,
            num_downloaded: self.num_downloaded + other.num_downloaded,
            num_added: self.num_added + other.num_added,
        }
    }
}