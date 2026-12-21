use crate::executions::infrastructure::db::model::result_outbox::{Column, Entity, Model};
use sea_orm::sea_query::{Expr, ExprTrait, Func, LockBehavior, LockType};
use sea_orm::{
    DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
};

pub async fn claim_result(db: &DatabaseConnection) -> Result<Option<Model>, DbErr> {
    let next = Entity::find()
        .select_only()
        .column(Column::AttemptId)
        .filter(Expr::col(Column::AvailableAt).lte(Expr::current_timestamp()))
        .order_by_asc(Column::AvailableAt)
        .order_by_asc(Column::AttemptId)
        .limit(1)
        .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
        .into_query();
    Ok(Entity::update_many()
        .filter(Expr::col(Column::AttemptId).eq(next))
        .col_expr(
            Column::AvailableAt,
            Func::cust("clock_timestamp").add(Expr::val("15 seconds").cast_as("interval")),
        )
        .exec_with_returning(db)
        .await?
        .pop())
}
