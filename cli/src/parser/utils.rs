use itertools::Itertools;
use serde::{Deserialize, Serialize};
use overlay_shared::prelude::{Magic, MagicElementType, MagicSlotModel, Magics};
use crate::error::CliError;

pub struct ZanzarahTextItem {
    pub id: String,
    pub content_length: i32,
    pub content: String,
    pub text_type: i32,
    pub mark: String
}

pub trait ToLeHexString {
    fn to_le_hex_string(&self) -> String;
}

impl ToLeHexString for i32 {
    fn to_le_hex_string(&self) -> String {
        let bytes = self.to_le_bytes();
        format!("{:X}", i32::from_be_bytes(bytes))
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ZanzarahScriptItem {
    pub id: i32,
    pub code1: i32,
    pub code2: i32,
    pub string1: String,
    pub string2: String,
    pub string3: String,
    pub string4: String,
    pub string5: String,
    pub string6: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ZanzarahParsedScript {
    #[serde(rename = "Id")]
    pub id: i32,
    #[serde(rename = "Script")]
    pub script: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ZanzarahLocationEntry {
    pub id: i32,
    pub section_id: i32,
    pub name: String,
    pub ordering: i32,
    pub game_number: String
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ZanzarahRosterScript {
    pub id: String,
    pub script: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LocationWizformEntry {
    pub location_id: i32,
    pub wizform_number: i32
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum MagicSlotType {
    NotExist,
    Active,
    Passive
}

pub struct MagicParsed {
    pub level: i32,
    pub slot_type: MagicSlotType,
    pub slot_number: i32,
    pub first_element: MagicElementType,
    pub second_element: MagicElementType,
    pub third_element: MagicElementType
}

impl MagicParsed {
    pub fn construct(_m: i32, n: i32) -> Result<Self, CliError> {
        if n == -1 {
            Ok(MagicParsed {
                level: 0,
                slot_type: MagicSlotType::NotExist,
                slot_number: 0,
                first_element: MagicElementType::None,
                second_element: MagicElementType::None,
                third_element: MagicElementType::None
            })
        }
        else {
            let magics_hex = format!("{:#010x}", n);
            let magics_entities = magics_hex.split("").collect_vec();
            let level = i32::from_str_radix(&format!("{}{}", &magics_entities[5], &magics_entities[6]), 16)?;
            let slot = i32::from_str_radix(&format!("{}", &magics_entities[7]), 16)? + 1;
            let first_element = i32::from_str_radix(&format!("{}", &magics_entities[8]), 16)?;
            let second_element = i32::from_str_radix(&format!("{}", &magics_entities[9]), 16)?;
            let third_element = i32::from_str_radix(&format!("{}", &magics_entities[10]), 16)?;
            Ok(MagicParsed {
                level,
                slot_number: slot,
                slot_type: if slot % 2 == 0 {MagicSlotType::Passive} else {MagicSlotType::Active},
                first_element: MagicElementType::from_repr(first_element)
                    .ok_or(CliError::Processor("Incorrect first element repr".to_string()))?,
                second_element: MagicElementType::from_repr(second_element)
                    .ok_or(CliError::Processor("Incorrect second element repr".to_string()))?,
                third_element: MagicElementType::from_repr(third_element)
                    .ok_or(CliError::Processor("Incorrect third element repr".to_string()))?,
            })
        }
    }
}

pub fn parsed_magics_into_db_model(magics: Vec<MagicParsed>) -> Magics {
    let mut converted_magics = vec![];
    let mut previous = Magic::default();

    for magic in magics.into_iter() {
        let mut converted_magic = previous;
        converted_magic.level = magic.level;
        match (magic.slot_type, magic.slot_number) {
            (MagicSlotType::Active, 1) => {
                converted_magic.first_active_slot = MagicSlotModel {
                    first_element: magic.first_element,
                    second_element: magic.second_element,
                    third_element: magic.third_element
                }
            },
            (MagicSlotType::Active, 3) => {
                converted_magic.second_active_slot = MagicSlotModel {
                    first_element: magic.first_element,
                    second_element: magic.second_element,
                    third_element: magic.third_element
                }
            },
            (MagicSlotType::Passive, 2) => {
                converted_magic.first_passive_slot = MagicSlotModel {
                    first_element: magic.first_element,
                    second_element: magic.second_element,
                    third_element: magic.third_element
                }
            },
            (MagicSlotType::Passive, 4) => {
                converted_magic.second_passive_slot = MagicSlotModel {
                    first_element: magic.first_element,
                    second_element: magic.second_element,
                    third_element: magic.third_element
                }
            },
            _=> {}
        }
        previous = converted_magic.clone();
        converted_magics.push(converted_magic);
    }
    Magics { types: converted_magics }
}