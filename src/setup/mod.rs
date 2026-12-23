
pub mod cli_reader;
pub mod config_reader;
pub mod log_helper;
pub mod db_pars;
pub mod setup_structs;

use std::fs;
use std::ffi::OsString;
use directories::ProjectDirs;
use std::sync::OnceLock;
use crate::err::AppError;
use std::path::PathBuf;
use config_reader::Config;
use setup_structs::{CliPars, InitParams};


pub static LOG_RUNNING: OnceLock<bool> = OnceLock::new();


pub fn get_command_line_args(args: Vec<OsString>) -> Result<CliPars, AppError> {
    
    // CLI parameters collected first, in this instance mainly to conform with other systems.
    
    cli_reader::fetch_valid_arguments(args)
}

pub fn get_config_file_args()-> Result<Config, AppError> {
    
    // The config data is then processed to create a Config object, which includes 
    // database connection parameters, and parent folders for logs and source data.

    let config_path = obtain_config_file_path()?;  // The OS dependent location of the config file.

    let config_string = fs::read_to_string(&config_path)
            .map_err(|e| AppError::IoReadErrorWithPath(e, config_path.to_owned()))?;

    config_reader::populate_config_vars(&config_string)
}

pub fn combine_args(cli_pars: CliPars, config: Config) -> Result<InitParams, AppError> {
    
    let base_url = config.data.base_url;

    let log_folder_path = config.folders.log_folder_path;  
    match log_folder_path.try_exists() {
        Ok(true) => {},                      // already exists
        _ => fs::create_dir_all(&log_folder_path)?, 
    };
       
    Ok(InitParams {
        base_url: base_url,
        log_folder_path: log_folder_path,
        importing: cli_pars.importing,
        transforming: cli_pars.transforming,
        coding: cli_pars.coding,
    })
}


fn obtain_config_file_path() -> Result<PathBuf, AppError> {

     if let Some(config) = ProjectDirs::from("eu", "canhamis", "dl_lincc") {
         let config_folder = config.config_dir().to_path_buf();
         let file_name = "config.toml";
         Ok(config_folder.join(file_name))
 
         // Linux:   /home/<user name>/.config/dl_lincc/config.toml
         // Windows: C:\Users\<user name>\AppData\Roaming\canhamis\dl_lincc\config.toml
         // macOS:   /Users/<user name>/Library/Application Support/eu.canhamis.dl_lincc/config.toml

     }   
     else {
         println!("Odd! - Unable to identify an OS-specific location for the configuration file");
         Err(AppError::ConfigurationError(
             "No folder for config file found".to_string(), 
             "Fatal error - unable to proceed".to_string()))
     }
}


pub fn establish_log(params: &InitParams) -> Result<(), AppError> {

    if !log_set_up() {  // can be called more than once in context of integration tests
        log_helper::setup_log(&params.log_folder_path)?;
        LOG_RUNNING.set(true).unwrap(); // should always work
        log_helper::log_startup_params(&params);
    }
    Ok(())
}

pub fn log_set_up() -> bool {       // used to check if log has been established
    match LOG_RUNNING.get() {
        Some(_) => true,
        None => false,
    }
}


// Tests
#[cfg(test)]

mod tests {

    use super::*;
    use std::ffi::OsString;
    #[test]
    fn check_results_with_no_params() {
        let config = r#"
[data]
base_url="https://biolincc.nhlbi.nih.gov/studies/p=1"

[folders]
log_folder_path="/home/steve/Data/MDR logs/biolincc"

[database]
db_host="localhost"
db_user="user_name"
db_password="password"
db_port="5432"
mon_db_name="mon"
src_db_name="biolincc"

        "#;
        let config_string = config.to_string();
        config_reader::populate_config_vars(&config_string).unwrap();

        let args : Vec<&str> = vec!["dummy target"];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();
        let cli_pars = cli_reader::fetch_valid_arguments(test_args).unwrap();
        let config = config_reader::populate_config_vars(&config_string).unwrap();
        let res = combine_args(cli_pars, config).unwrap();
        
        assert_eq!(res.base_url, "https://biolincc.nhlbi.nih.gov/studies/p=1");
        assert_eq!(res.log_folder_path, PathBuf::from("/home/steve/Data/MDR logs/biolincc"));
        assert_eq!(res.importing, true);
        assert_eq!(res.transforming, false);

    }

    #[test]
    fn check_with_all_parameters() {
        let config = r#"
[data]
base_url="https://biolincc.nhlbi.nih.gov/studies/p=1"

[folders]
log_folder_path="/home/steve/Data/MDR logs/biolincc"

[database]
db_host="localhost"
db_user="user_name"
db_password="password"
db_port="5432"
mon_db_name="mon"
src_db_name="biolincc"
        "#;
        let config_string = config.to_string();
        config_reader::populate_config_vars(&config_string).unwrap();

        let args : Vec<&str> = vec!["dummy target", "-i", "-t"];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();
        let cli_pars = cli_reader::fetch_valid_arguments(test_args).unwrap();
        let config = config_reader::populate_config_vars(&config_string).unwrap();
        let res = combine_args(cli_pars, config).unwrap();

        assert_eq!(res.base_url, "https://biolincc.nhlbi.nih.gov/studies/p=1");
        assert_eq!(res.log_folder_path, PathBuf::from("/home/steve/Data/MDR logs/biolincc"));
        assert_eq!(res.importing, true);
        assert_eq!(res.transforming, true);
    }
}