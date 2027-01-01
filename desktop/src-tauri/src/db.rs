use crate::error::DesktopError;
use overlay_shared::prelude::{LocationColumn, LocationEntity, WizformColumn, WizformElementType, WizformEntity, WizformLocationColumn, WizformLocationEntity, WizformModel};
use sea_orm::sea_query::Expr;
use sea_orm::{Condition, DatabaseConnection, EntityTrait, ExprTrait, QueryFilter, QuerySelect};
use crate::utils::WizformLocationEntry;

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
