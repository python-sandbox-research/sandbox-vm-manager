use crate::Error;
use crate::application::ports::JournalTransaction;
use crate::domain::execution::{Attempt, ExecutionResult, Request};
use crate::infrastructure::db::model::record;
use sea_orm::sea_query::{Expr, Query, extension::postgres::PgFunc};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, EntityTrait,
    QueryFilter, Set,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub struct PostgresJournalTransaction {
    pub transaction: DatabaseTransaction,
    pub reservations: DatabaseConnection,
    pub claimed: Option<(Uuid, Uuid)>,
}

impl JournalTransaction for PostgresJournalTransaction {
    async fn claim(&mut self, request: &Request) -> Result<Attempt, Error> {
        if self.claimed.is_some() {
            return Err("Transaction already claimed an attempt".into());
        }
        let id = request.attempt_id;
        let fingerprint = Sha256::digest(serde_json::to_vec(request)?).to_vec();
        let lock = PgFunc::advisory_xact_lock(id.as_u64_pair().1 as i64);
        self.transaction
            .query_one(Query::select().expr(lock))
            .await?;

        if let Some(stored) = record::Entity::find_by_id(id)
            .one(&self.transaction)
            .await?
        {
            if stored.fingerprint != fingerprint {
                return Ok(Attempt::Conflict);
            }
            if let Some(response) = stored.response {
                let result: ExecutionResult = serde_json::from_slice(&response)?;
                if result.attempt_id != id || result.execution_id != request.execution_id {
                    return Err("Stored result belongs to another execution".into());
                }
                return Ok(Attempt::Finished(result));
            }
            self.claimed = Some((id, request.execution_id));
            return Ok(Attempt::Interrupted);
        }

        record::Entity::insert(record::ActiveModel {
            id: Set(id),
            fingerprint: Set(fingerprint),
            response: Set(None),
        })
        .exec_without_returning(&self.reservations)
        .await?;
        self.claimed = Some((id, request.execution_id));
        Ok(Attempt::New)
    }

    async fn finish(&mut self, result: &ExecutionResult) -> Result<(), Error> {
        if self.claimed != Some((result.attempt_id, result.execution_id)) {
            return Err("Result does not match the claimed attempt".into());
        }
        let updated = record::Entity::update_many()
            .filter(record::Column::Id.eq(result.attempt_id))
            .filter(record::Column::Response.is_null())
            .col_expr(
                record::Column::Response,
                Expr::value(serde_json::to_vec(result)?),
            )
            .exec(&self.transaction)
            .await?;
        if updated.rows_affected != 1 {
            return Err("Missing or finished execution attempt".into());
        }
        Ok(())
    }

    async fn commit(self) -> Result<(), Error> {
        self.transaction.commit().await?;
        Ok(())
    }
}
