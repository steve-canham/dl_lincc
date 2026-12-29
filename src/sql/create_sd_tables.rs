use sqlx::{Pool, Postgres};
use crate::AppError;

pub async fn create_sd_tables(pool: &Pool<Postgres>) -> Result<(), AppError> {

    let sql = get_sd_sql();
    sqlx::raw_sql(sql).execute(pool)
        .await.map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    Ok(())
}


fn get_sd_sql() -> &'static str {

r#"SET client_min_messages TO WARNING; 
create schema if not exists sd;

drop table if exists sd.study_summaries;
create table sd.study_summaries (
    acronym                  varchar    primary key
  , name                     varchar
  , accession_number         varchar
  , biolincc_url             varchar
  , ctrial_ids               varchar
  , study_period             varchar
  , study_type               varchar
  , cohort_type              varchar
  , condition                varchar
  , objectives               varchar
  , background               varchar
  , participants             varchar
  , design                   varchar
  , website                  varchar
  , related                  varchar
  , has_data                 boolean
  , irb_app_reqd             boolean
  , data_comm_rest           boolean
  , data_area_rest           boolean
  , has_specimens            boolean
  , material                 varchar
  , spec_comm_rest           boolean
  , spec_gen_allowed         varchar
  , spec_gen_rest            boolean
  , spec_nongen_rest         boolean
  , specific_rest            varchar
);


drop table if exists sd.studies;
create table sd.studies (
    sd_sid                   varchar     primary key
  , name                     varchar
  , biolincc_url             varchar
  , study_type               varchar
  , cohort_type              varchar
  , description              varchar
);


drop table if exists sd.study_dates;
create table sd.study_dates (
    sd_sid                   varchar     primary key
  , orig_string              varchar
  , start_date               varchar
  , end_date                 varchar
  , start_year               int
  , start_month              int
  , start_day                int
  , end_year                 int
  , end_month                int
  , end_day                  int
);


drop table if exists sd.study_features;
create table sd.study_features (
    sd_sid                   varchar     
  , type_id                  int
  , type_name                varchar
  , category_id              int
  , category                 varchar
);
create index study_features_id on sd.study_features(sd_sid);


drop table if exists sd.study_identifiers;
create table sd.study_identifiers (
    sd_sid                   varchar
  , id_value                 varchar
  , id_type_id               int
);
create index study_ids_id on sd.study_identifiers(sd_sid);


drop table if exists sd.study_conditions;
create table sd.study_conditions (
    sd_sid                   varchar
  , condition                varchar
);
create index study_conditions_id on sd.study_conditions(sd_sid);


drop table if exists sd.study_ies;
create table sd.study_ies (
    sd_sid                   varchar
  , ies_statement            varchar
);
create index study_ies_id on sd.study_ies(sd_sid);


drop table if exists sd.study_related_studies;
create table sd.study_related_studies (
    sd_sid                   varchar
  , related_study            varchar
);
create index study_rel_studies_id on sd.study_related_studies(sd_sid);


drop table if exists sd.funding_sources;
create table sd.funding_sources (
    sd_sid                   varchar
  , type                     varchar
  , name                     varchar
  , country                  varchar
);
create index funding_sources_id on sd.funding_sources(sd_sid);

drop table if exists sd.supporting_documents;
create table sd.supporting_documents (
    sd_sid                   varchar
  , type                     varchar
  , citation                 varchar
  , link                     varchar
  , email                    varchar
  , details                  varchar
  , attachment               varchar
);
create index supporting_documents_id on sd.supporting_documents(sd_sid);


drop table if exists sd.study_results;
create table sd.study_results (
    sd_sid                   varchar
  , type                     varchar
  , is_peer_reviewed         varchar
  , doi      	             varchar
  , citations_or_details     varchar
  , attachment               varchar
);
create index study_results_id on sd.study_results(sd_sid);


drop table if exists sd.external_publications;
create table sd.external_publications (
    sd_sid                   varchar
  , source                   varchar
  , doi                      varchar
  , title                    varchar
  , year_of_publication      varchar
);
create index external_publications_id on sd.external_publications(sd_sid);


SET client_min_messages TO NOTICE; 
"#

}
