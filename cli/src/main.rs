use std::collections::HashMap;
use crate::config::Config;
use crate::db::builders::{OnConflictBuilder, OnConflictType, WizformsOnConflictBuilder, WizformLocationsOnConflictBuilder};
use crate::db::DbConnector;
use crate::error::CliError;
use crate::parser::prelude::{ParseProcessor, ZanzarahLocationEntry, ZanzarahParsedScript};

mod parser;
mod error;
mod config;
pub mod db;

#[tokio::main]
async fn main() -> Result<(), CliError> {
    let exe_dir = std::env::current_exe()?;
    let config_path = exe_dir.parent().unwrap().join("cli-config.json");
    let config: Config = serde_json::from_str(&std::fs::read_to_string(&config_path)?)?;
    let scripts: Vec<ZanzarahParsedScript> = serde_json::from_str(&std::fs::read_to_string("D:\\zanzarah-scripts.json")?)?;
    let mut processor = ParseProcessor::new(&config.name_plugins, &config.desc_plugins, scripts);
    processor.parse_texts(&config.directory)?;
    let wizforms = processor.parse_wizforms(&config.directory)?;
    let locations: Vec<ZanzarahLocationEntry> = serde_json::from_str(&std::fs::read_to_string(exe_dir.parent().unwrap().join("locations.json"))?)?;
    let wizform_locations = processor.parse_locations(&config.directory, &locations)?;

    let db_path = exe_dir.parent().unwrap().join("overlay-data\\db.db").to_path_buf();
    let connection = sea_orm::Database::connect(format!("sqlite://{}?mode=rwc", db_path.to_str().unwrap().replace("\\", "/"))).await?;
    let db_connector = DbConnector::new(connection, HashMap::from([
        (
            OnConflictType::Wizforms,
            OnConflictBuilder::Wizforms(WizformsOnConflictBuilder),
        ),
        (
            OnConflictType::WizformLocations,
            OnConflictBuilder::WizformLocations(WizformLocationsOnConflictBuilder),
        ),
    ]));

    db_connector.insert_wizforms_bulk(wizforms).await?;
    db_connector.insert_wizform_locations_bulk(wizform_locations).await?;

    Ok(())
}
