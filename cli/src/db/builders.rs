use itertools::Itertools;
use sea_orm::Iterable;
use sea_orm::sea_query::OnConflict;
use overlay_shared::prelude::{WizformColumn, WizformLocationColumn};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum OnConflictType {
    Wizforms,
    WizformLocations
}

pub trait BuildOnConflictExp {
    fn build_on_conflict_exp(&self) -> OnConflict;
}

pub struct WizformsOnConflictBuilder;

impl BuildOnConflictExp for WizformsOnConflictBuilder {
    fn build_on_conflict_exp(&self) -> OnConflict {
        let all_columns = WizformColumn::iter().collect_vec();

        OnConflict::column(WizformColumn::Number)
            .update_columns(all_columns.iter().filter(|c| !matches!(c, WizformColumn::Number)).cloned()).to_owned()
    }
}

pub struct WizformLocationsOnConflictBuilder;

impl BuildOnConflictExp for WizformLocationsOnConflictBuilder {
    fn build_on_conflict_exp(&self) -> OnConflict {
        OnConflict::columns([WizformLocationColumn::WizformId, WizformLocationColumn::LocationId])
            .do_nothing().to_owned()
    }
}

/// Homogeneous wrapper for the different conflict-expression builders so they
/// can be stored together without trait objects.
pub enum OnConflictBuilder {
    Wizforms(WizformsOnConflictBuilder),
    WizformLocations(WizformLocationsOnConflictBuilder),
}

impl BuildOnConflictExp for OnConflictBuilder {
    fn build_on_conflict_exp(&self) -> OnConflict {
        match self {
            Self::Wizforms(builder) => builder.build_on_conflict_exp(),
            Self::WizformLocations(builder) => builder.build_on_conflict_exp(),
        }
    }
}