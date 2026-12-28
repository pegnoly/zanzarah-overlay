use crate::config::Config;
use crate::error::CliError;
use crate::parser::prelude::ParseProcessor;

mod parser;
mod error;
mod config;

#[tokio::main]
async fn main() -> Result<(), CliError> {
    let exe_dir = std::env::current_exe()?;
    let config_path = exe_dir.parent().unwrap().join("cli-config.json");
    let config: Config = serde_json::from_str(&std::fs::read_to_string(&config_path)?)?;
    let mut processor = ParseProcessor::new(&config.name_plugins, &config.desc_plugins);
    processor.parse_texts(&config.directory)?;
    processor.parse_scripts(&config.directory)?;
    Ok(())
}
