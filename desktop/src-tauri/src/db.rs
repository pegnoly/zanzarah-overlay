use crate::error::DesktopError;
use overlay_shared::prelude::{WizformColumn, WizformElementType, WizformEntity, WizformModel};
use sea_orm::sea_query::Expr;
use sea_orm::{Condition, DatabaseConnection, EntityTrait, ExprTrait, QueryFilter};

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

    /// Looks up a single wizform by its in-game number.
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
}
