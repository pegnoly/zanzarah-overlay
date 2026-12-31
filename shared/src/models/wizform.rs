use sea_orm::prelude::*;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use strum::FromRepr;
use crate::models::magic::Magics;

#[derive(Debug, Default, Clone, Copy, EnumIter, DeriveActiveEnum, PartialEq, Eq, Serialize_repr, Deserialize_repr, FromRepr)]
#[sea_orm(rs_type = "i32", db_type = "Integer")]
#[repr(i32)]
pub enum WizformElementType {
    None = -1,
    NeutralOne = 0,
    #[default]
    Nature = 1,
    Air = 2,
    Water = 3,
    Light = 4,
    Energy = 5,
    Psi = 6,
    Stone = 7,
    Ice = 8,
    Fire = 9,
    Dark = 10,
    Chaos = 11,
    Metall = 12,
    NeutralTwo = 13,
    Custom1 = 14,
    Custom2 = 15,
    Custom3 = 16,
    Custom4 = 17,
    Custom5 = 18,
}

#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "wizforms")]
#[derive(restructed::Models)]
#[view(WizformDTO, omit(id), derive(Debug, Clone))]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub element: WizformElementType,
    pub magics: Magics,
    pub number: i32,
    pub hp: i32,
    pub speed: i32, // previously "agility"
    pub defense: i32, // jump_ability
    pub attack: i32, // precision
    pub evolution_form: i32,
    pub evolution_name: Option<String>,
    pub previous_form: Option<i32>,
    pub previous_form_name: Option<String>,
    pub evolution_level: i32,
    pub exp_modifier: i32,
    pub enabled: bool,
    pub description: String,
    pub name: String
}

pub type WizformModel = Model;

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}