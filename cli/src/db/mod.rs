pub mod builders;

use std::collections::HashMap;
use itertools::Itertools;
use sea_orm::{DatabaseConnection, EntityTrait, Iterable, Set};
use sea_orm::sea_query::OnConflict;
use overlay_shared::prelude::{WizformActiveModel, WizformDTO, WizformEntity, WizformLocationActiveModel, WizformLocationDTO, WizformLocationEntity};
use crate::db::builders::{BuildOnConflictExp, OnConflictType};
use crate::error::CliError;

pub struct DbConnector {
    connection: DatabaseConnection,

    on_conflicts_cashed: HashMap<OnConflictType, OnConflict>
}

impl DbConnector {
    pub fn new<B>(connection: DatabaseConnection, on_conflict_builders: HashMap<OnConflictType, B>) -> Self
    where
        B: BuildOnConflictExp,
    {
        let on_conflicts_cashed = HashMap::from_iter(on_conflict_builders.into_iter().map(|(t, b)| {
            (t, b.build_on_conflict_exp())
        }));
        DbConnector { connection, on_conflicts_cashed }
    }

    pub async fn insert_wizforms_bulk(&self, wizforms: Vec<WizformDTO>) -> Result<(), CliError> {
        let on_conflict = self.on_conflicts_cashed.get(&OnConflictType::Wizforms).unwrap();

        let models = wizforms.iter().map(|w| {
            WizformActiveModel {
                element: Set(w.element),
                magics: Set(w.magics.clone()),
                number: Set(w.number),
                hp: Set(w.hp),
                speed: Set(w.speed),
                defense: Set(w.defense),
                attack: Set(w.attack),
                evolution_form: Set(w.evolution_form),
                evolution_name: Set(w.evolution_name.clone()),
                previous_form: Set(w.previous_form),
                previous_form_name: Set(w.previous_form_name.clone()),
                evolution_level: Set(w.evolution_level),
                exp_modifier: Set(w.exp_modifier),
                enabled: Set(w.enabled),
                description: Set(w.description.clone()),
                name: Set(w.name.clone()),
                ..Default::default()
            }
        }).collect_vec();

        WizformEntity::insert_many(models).on_conflict(on_conflict.to_owned()).exec(&self.connection).await?;
        Ok(())
    }

    pub async fn insert_wizform_locations_bulk(&self, wizform_locations: Vec<WizformLocationDTO>) -> Result<(), CliError> {
        let on_conflict = self.on_conflicts_cashed.get(&OnConflictType::WizformLocations).unwrap();

        let models = wizform_locations.iter().map(|l| {
            WizformLocationActiveModel {
                wizform_id: Set(l.wizform_id),
                location_id: Set(l.location_id),
                ..Default::default()
            }
        }).collect_vec();

        WizformLocationEntity::insert_many(models).on_conflict(on_conflict.to_owned()).exec(&self.connection).await?;
        Ok(())
    }
}