use sea_orm::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "locations")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub section_id: i32,
    pub name: String
}

pub type LocationModel = Model;

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::wizform_location::Entity",
        from = "Column::Id",
        to = "super::wizform_location::Column::LocationId"
    )]
    WizformLocation
}

impl Related<super::wizform_location::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WizformLocation.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}