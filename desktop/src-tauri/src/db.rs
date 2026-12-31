use sea_orm::{Condition, DatabaseConnection, EntityTrait, ExprTrait, QueryFilter};
use sea_orm::sea_query::Expr;
use overlay_shared::prelude::{WizformColumn, WizformElementType, WizformEntity, WizformModel};
use crate::error::DesktopError;

pub struct DbConnector {
    connection: DatabaseConnection
}

impl DbConnector {
    pub fn new(connection: DatabaseConnection) -> DbConnector {
        Self { connection }
    }

    pub async fn get_wizforms(&self, element: WizformElementType) -> Result<Vec<WizformModel>, DesktopError> {
        let condition = Condition::all()
            .add_option(if element != WizformElementType::None {
                Some(Expr::col(WizformColumn::Element).eq(element))
            } else {
                None
            });

        Ok(WizformEntity::find().filter(condition).all(&self.connection).await?)
    }
}
