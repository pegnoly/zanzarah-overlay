use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::parser::prelude::{DescPluginType, NamePluginType};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub directory: PathBuf,
    pub name_plugins: Vec<NamePluginType>,
    pub desc_plugins: Vec<DescPluginType>,
    pub items: Option<Vec<String>>
}