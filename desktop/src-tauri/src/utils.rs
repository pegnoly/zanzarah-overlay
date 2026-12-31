use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WizformPreviewModel {
    pub id: i32,
    pub number: i32,
    pub icon_path: String,
    pub name: String,
}
