use crate::error::DesktopError;
use overlay_shared::prelude::{LocationColumn, LocationEntity, LocationModel, WizformColumn, WizformElementType, WizformEntity, WizformLocationColumn, WizformLocationEntity, WizformModel};
use sea_orm::sea_query::Expr;
use sea_orm::{Condition, DatabaseConnection, EntityTrait, ExprTrait, QueryFilter, QuerySelect};
use crate::utils::WizformLocationEntry;
use std::collections::BTreeSet;

pub struct DbConnector {
    connection: DatabaseConnection,
}

impl DbConnector {
    pub fn new(connection: DatabaseConnection) -> DbConnector {
        Self { connection }
    }

    pub async fn get_wizforms(
        &self,
        element: WizformElementType,
    ) -> Result<Vec<WizformModel>, DesktopError> {
        let condition = Condition::all().add_option(if element != WizformElementType::None {
            Some(Expr::col(WizformColumn::Element).eq(element))
        } else {
            None
        });

        Ok(WizformEntity::find()
            .filter(condition)
            .all(&self.connection)
            .await?)
    }
    pub async fn get_wizform_by_number(
        &self,
        number: i32,
    ) -> Result<Option<WizformModel>, DesktopError> {
        let condition = Condition::all().add(Expr::col(WizformColumn::Number).eq(number));

        Ok(WizformEntity::find()
            .filter(condition)
            .one(&self.connection)
            .await?)
    }

    pub async fn get_section_locations(
        &self,
        section_id: i32,
    ) -> Result<Vec<LocationModel>, DesktopError> {
        Ok(LocationEntity::find()
            .filter(Expr::col(LocationColumn::SectionId).eq(section_id))
            .all(&self.connection)
            .await?)
    }

    pub async fn get_location_wizforms(
        &self,
        location_id: i32,
    ) -> Result<Vec<WizformModel>, DesktopError> {
        let rows = WizformLocationEntity::find()
            .filter(Expr::col(WizformLocationColumn::LocationId).eq(location_id))
            .all(&self.connection)
            .await?;

        let wizform_numbers: BTreeSet<i32> = rows.into_iter().map(|row| row.wizform_id).collect();
        if wizform_numbers.is_empty() {
            return Ok(Vec::new());
        }

        let mut wizforms = WizformEntity::find()
            .filter(Expr::col(WizformColumn::Number).is_in(wizform_numbers))
            .all(&self.connection)
            .await?;
        wizforms.sort_by_key(|wizform| wizform.number);

        Ok(wizforms)
    }

    pub async fn get_wizform_locations(
        &self,
        number: i32,
    ) -> Result<Vec<WizformLocationEntry>, DesktopError> {
        let result = WizformLocationEntity::find()
            .filter(Expr::col(WizformLocationColumn::WizformId).eq(number))
            .select_only()
            .column(WizformLocationColumn::LocationId)
            .column(LocationColumn::SectionId)
            .column(LocationColumn::Name)
            .left_join(LocationEntity)
            .into_model::<WizformLocationEntry>()
            .all(&self.connection)
            .await?;

        Ok(result)
    }
}
