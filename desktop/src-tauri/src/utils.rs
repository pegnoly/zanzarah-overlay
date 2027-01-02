use overlay_shared::prelude::WizformElementType;
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WizformPreviewModel {
    pub id: i32,
    pub number: i32,
    pub icon_path: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, FromQueryResult)]
pub struct WizformLocationEntry {
    pub location_id: i32,
    pub section_id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LocationWizformEntry {
    pub number: i32,
    pub name: String,
    pub element: WizformElementType,
    pub icon_path: String,
}