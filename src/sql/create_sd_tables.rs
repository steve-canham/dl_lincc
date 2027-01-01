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
    sd_sid                   varchar    primary key
  , acronym                  varchar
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
  , data_open                varchar
  , irb_app_reqd             boolean
  , data_comm_rest           boolean
  , data_area_rest           boolean
  , has_specimens            boolean
  , spec_open                varchar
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


drop table if exists sd.study_titles;
create table sd.study_titles(
  id                     INT             PRIMARY KEY GENERATED ALWAYS AS IDENTITY (start with 10000001 increment by 1)
, sd_sid                 VARCHAR         NOT NULL
, title_text             VARCHAR         NOT NULL
, lang_code              VARCHAR         NOT NULL default 'en'
, is_public              BOOL            NULL
, is_scientific          BOOL            NULL
, is_acronym             BOOL            NULL
, is_display             BOOL            NULL
, comment                VARCHAR         NULL
);
create index study_titles_sid ON sd.study_titles(sd_sid);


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



DROP TABLE IF EXISTS sd.study_objects;
CREATE TABLE sd.study_objects(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, sd_sid                 VARCHAR         NULL
, object_id              VARCHAR         NULL
, object_id_type         VARCHAR         NULL
, object_type            VARCHAR         NULL
, display_name           VARCHAR         NULL
, notes                  VARCHAR         NULL
, date_created           VARCHAR         NULL
, date_published         VARCHAR         NULL
, date_updated	         VARCHAR         NULL
, publication_year       INT             NULL
, access_url             VARCHAR         NULL
, access_type            VARCHAR         NULL
, url_target_type        VARCHAR         NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
, coded_on               TIMESTAMPTZ     NULL    
);    
CREATE INDEX study_objects_sid ON sd.study_objects(sd_sid);


DROP TABLE IF EXISTS sd.publications;
CREATE TABLE sd.publications(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, pub_id                 VARCHAR         NULL
, pub_id_type            VARCHAR         NULL
, pub_type               VARCHAR         NULL
, display_name           VARCHAR         NULL
, citation               VARCHAR         NULL
, notes                  VARCHAR         NULL
, date_created           VARCHAR         NULL
, date_published         VARCHAR         NULL
, date_updated	         VARCHAR         NULL
, publication_year       INT             NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
);
CREATE INDEX publications_id ON sd.publications(pub_id);
 

DROP TABLE IF EXISTS sd.publication_instances;
CREATE TABLE sd.publication_instances(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, inst_id                VARCHAR         NULL
, inst_id_type           VARCHAR         NULL
, inst_type              VARCHAR         NULL
, pub_id                 VARCHAR         NULL
, lang_code              VARCHAR         NULL
, notes                  VARCHAR         NULL
, access_url             VARCHAR         NULL
, access_type            VARCHAR         NULL
, url_target_type        VARCHAR         NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
);
CREATE INDEX pub_instances_pub_id ON sd.publication_instances(pub_id);


DROP TABLE IF EXISTS sd.study_public_links;
CREATE TABLE sd.study_public_links(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, sd_sid                 VARCHAR         NULL
, pub_id                 VARCHAR         NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
);
CREATE INDEX study_pub_links_sid ON sd.study_public_links(sd_sid);
CREATE INDEX study_pub_links_pubid ON sd.study_public_links(pub_id);


DROP TABLE IF EXISTS sd.samples;
CREATE TABLE sd.samples(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, samp_id                VARCHAR         NULL
, samp_id_type           VARCHAR         NULL
, display_name           VARCHAR         NULL
, material               VARCHAR         NULL
, location_org           VARCHAR         NULL
, details_url            VARCHAR         NULL
, notes                  VARCHAR         NULL
, date_created           VARCHAR         NULL
, date_published         VARCHAR         NULL
, date_updated	         VARCHAR         NULL
, publication_year       INT             NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
);
CREATE INDEX samples_id ON sd.samples(samp_id);


DROP TABLE IF EXISTS sd.study_sample_links;
CREATE TABLE sd.study_sample_links(
  id                     INT             GENERATED ALWAYS AS IDENTITY PRIMARY KEY
, sd_sid                 VARCHAR         NULL
, sample_id              VARCHAR         NULL
, added_on               TIMESTAMPTZ     NOT NULL default now()
);
CREATE INDEX study_sample_links_sid ON sd.study_sample_links(sd_sid);
CREATE INDEX study_sample_links_pubid ON sd.study_sample_links(sample_id);

SET client_min_messages TO NOTICE; "#

}

