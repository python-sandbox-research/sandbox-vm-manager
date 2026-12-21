use crate::executions::infrastructure::db::model::relation::Relation;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "execution_inbox")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub attempt_id: Uuid,
    pub payload: Vec<u8>,
    pub received_at: TimeDateTimeWithTimeZone,
}

impl ActiveModelBehavior for ActiveModel {}
