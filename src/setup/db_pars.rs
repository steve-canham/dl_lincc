use crate::err::AppError;
use crate::setup::config_reader::DB_PARS;
use std::time::Duration;
use sqlx::postgres::{PgPoolOptions, PgConnectOptions, PgPool};
use sqlx::ConnectOptions;


pub async fn get_db_pool(db_name: String) -> Result<PgPool, AppError> {

    // Use the static DB_PARS object to get the connection string
    // Use the string to set up a connection options object and change
    // the time threshold for warnings. Set up a DB pool option and
    // connect using the connection options object.

    let db_pars = DB_PARS.get()
        .ok_or_else(|| AppError::MissingDBParameters())?;
    let db_conn_string = format!("postgres://{}:{}@{}:{}/{}",
        db_pars.db_user, db_pars.db_password, db_pars.db_host, db_pars.db_port, db_name);
    let mut conn_object: PgConnectOptions = db_conn_string.parse()
        .map_err(|e| AppError::DBPoolError("Problem with parsing conection string".to_string(), e))?;
    conn_object = conn_object.log_slow_statements(log::LevelFilter::Warn, Duration::from_secs(3));

    PgPoolOptions::new()
        .max_connections(5)
        .connect_with(conn_object).await
        .map_err(|e| AppError::DBPoolError(format!("Problem with connecting to database {} and obtaining Pool", db_name), e))
}



pub async fn get_mon_db_pool() -> Result<PgPool, AppError> {  

    let db_pars = DB_PARS.get().ok_or_else(|| AppError::MissingDBParameters())?;
    let mon_db_name = db_pars.mon_db_name.clone();
    get_db_pool(mon_db_name).await
    
}

pub async fn get_src_db_pool() -> Result<PgPool, AppError> {  

    let db_pars = DB_PARS.get().ok_or_else(|| AppError::MissingDBParameters())?;
    let src_db_name = db_pars.src_db_name.clone();
    get_db_pool(src_db_name).await
}
