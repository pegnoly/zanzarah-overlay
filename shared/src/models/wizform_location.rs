use sea_orm::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "wizform_locations")]
#[derive(restructed::Models)]
#[view(WizformLocationDTO, omit(id), derive(Debug, Clone))]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub wizform_id: i32,
    pub location_id: i32,
}

pub type WizformLocationModel = Model;

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::location::Entity")]
    Location
}

impl Related<super::location::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Location.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}