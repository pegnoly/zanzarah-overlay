use itertools::Itertools;
use sea_orm::Iterable;
use sea_orm::sea_query::OnConflict;
use overlay_shared::prelude::WizformColumn;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum OnConflictType {
    Wizforms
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