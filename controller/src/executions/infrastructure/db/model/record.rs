use crate::executions::infrastructure::db::model::relation::Relation;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "attempts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub fingerprint: Vec<u8>,
    pub response: Option<Vec<u8>>,
}

impl ActiveModelBehavior for ActiveModel {}
