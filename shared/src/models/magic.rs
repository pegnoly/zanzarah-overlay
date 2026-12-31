use sea_orm::{DeriveActiveEnum, EnumIter, FromJsonQueryResult};
use serde::{Deserialize, Serialize};
use strum::FromRepr;

#[derive(Debug, Default, Clone, Copy, DeriveActiveEnum, EnumIter, Serialize, Deserialize, PartialEq, Eq, FromRepr)]
#[sea_orm(rs_type = "i32", db_type = "Integer")]
#[repr(i32)]
pub enum MagicElementType {
    #[default]
    None = 0,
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
    Joker = 13,
    Sand = 14,
    FirstUnknown = 15,
    SecondUnknown = 16,
    Vacuum = 17
}


#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, FromJsonQueryResult, Default)]
pub struct MagicSlotModel {
    pub first_element: MagicElementType,
    pub second_element: MagicElementType,
    pub third_element: MagicElementType
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, FromJsonQueryResult, Default)]
pub struct Magic {
    pub level: i32,
    pub first_active_slot: MagicSlotModel,
    pub first_passive_slot: MagicSlotModel,
    pub second_active_slot: MagicSlotModel,
    pub second_passive_slot: MagicSlotModel,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, FromJsonQueryResult)]
pub struct Magics {
    pub types: Vec<Magic>
}