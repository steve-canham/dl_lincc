use clap::{command, Arg, ArgMatches};
use crate::err::AppError;
use std::ffi::OsString;
use super::setup_structs::CliPars;

pub fn fetch_valid_arguments(args: Vec<OsString>) -> Result<CliPars, AppError>
{ 
    let parse_result = parse_args(args.to_vec())?;

    let mut i_flag = parse_result.get_flag("i_flag");
    let mut t_flag = parse_result.get_flag("t_flag");
    let mut c_flag = parse_result.get_flag("c_flag");
    let a_flag = parse_result.get_flag("a_flag");

    // if a flag set, set the others to true

    if a_flag {
        i_flag = true;
        t_flag = true;
        c_flag = true;
    }
    
    // If no flags do the import as the default.

    if !i_flag && !t_flag && !c_flag {
        i_flag = true;
    }

    Ok(CliPars {
        importing: i_flag,
        transforming: t_flag,
        coding: c_flag,
    }) 
}


fn parse_args(args: Vec<OsString>) -> Result<ArgMatches, clap::Error> {

    command!()
        .about("Downloads and imports data from the Biolincc website")
        .arg(
            Arg::new("i_flag")
           .short('i')
           .long("import")
           .required(false)
           .help("A flag signifying data to be downloaded into the sd tables")
           .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("t_flag")
           .short('t')
           .long("transform")
           .required(false)
           .help("A flag signifying sd data to be transformed to mdr schema and put into ad tables")
           .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("c_flag")
           .short('c')
           .long("code")
           .required(false)
           .help("A flag signifying transformed ad data to be coded against context data")
           .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("a_flag")
           .short('a')
           .long("all")
           .required(false)
           .help("A flag signifying do import, transform and code (i, t and c) in succession")
           .action(clap::ArgAction::SetTrue)
        )
    .try_get_matches_from(args)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_cli_no_explicit_params() {
        let target = "dummy target";
        let args: Vec<&str> = vec![target];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();

        let res = fetch_valid_arguments(test_args).unwrap();

        assert_eq!(res.importing, true);
        assert_eq!(res.transforming, false);
        assert_eq!(res.coding, false);
    }  

    #[test]
    fn check_cli_with_t_flag() {
        let target = "dummy target";
        let args : Vec<&str> = vec![target, "-t"];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();

        let res = fetch_valid_arguments(test_args).unwrap();

        assert_eq!(res.importing, false);
        assert_eq!(res.transforming, true);
        assert_eq!(res.coding, false);
    }

    #[test]
    fn check_cli_with_two_flags() {
        let target = "dummy target";
        let args : Vec<&str> = vec![target, "-i", "-t"];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();

        let res = fetch_valid_arguments(test_args).unwrap();

        assert_eq!(res.importing, true);
        assert_eq!(res.transforming, true);
        assert_eq!(res.coding, false);
    }

    #[test]
    fn check_cli_with_a_flag() {
        let target = "dummy target";
        let args : Vec<&str> = vec![target, "-a"];
        let test_args = args.iter().map(|x| x.to_string().into()).collect::<Vec<OsString>>();

        let res = fetch_valid_arguments(test_args).unwrap();

        assert_eq!(res.importing, true);
        assert_eq!(res.transforming, true);
        assert_eq!(res.coding, true);
    }
   
}

