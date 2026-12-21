use crate::error::Error;
use crate::executions::application::ports::journal_transaction::JournalTransaction;
use crate::executions::domain::execution::attempt::Attempt;
use crate::executions::domain::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::request::Request;
use crate::executions::infrastructure::db::model::{inbox, record, result_outbox};
use crate::executions::infrastructure::dto::execution_finished::{decode_result, encode_result};
use crate::executions::infrastructure::dto::execution_requested::{decode_request, encode_request};
use sea_orm::sea_query::{
    Expr, LockBehavior, LockType, OnConflict, Query, extension::postgres::PgFunc,
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect, Set,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub struct PostgresJournalTransaction {
    pub transaction: DatabaseTransaction,
    pub reservations: DatabaseConnection,
    pub claimed: Option<(Uuid, Uuid)>,
}

impl JournalTransaction for PostgresJournalTransaction {
    async fn next_request(&mut self) -> Result<Option<Request>, Error> {
        let row = inbox::Entity::find()
            .order_by_asc(inbox::Column::ReceivedAt)
            .order_by_asc(inbox::Column::AttemptId)
            .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
            .one(&self.transaction)
            .await?;
        let Some(row) = row else { return Ok(None) };
        let request = decode_request(&row.payload)?;
        if request.attempt_id != row.attempt_id {
            return Err("Inbox attempt mismatch".into());
        }
        Ok(Some(request))
    }

    async fn acknowledge(&mut self, attempt_id: Uuid, publish: bool) -> Result<(), Error> {
        if publish {
            result_outbox::Entity::insert(result_outbox::ActiveModel {
                attempt_id: Set(attempt_id),
                ..Default::default()
            })
            .on_conflict(OnConflict::new().do_nothing().to_owned())
            .exec_without_returning(&self.transaction)
            .await?;
        }
        let removed = inbox::Entity::delete_by_id(attempt_id)
            .exec(&self.transaction)
            .await?;
        if removed.rows_affected != 1 {
            return Err("Inbox attempt not found".into());
        }
        Ok(())
    }

    async fn claim(&mut self, request: &Request) -> Result<Attempt, Error> {
        if self.claimed.is_some() {
            return Err("Transaction already claimed an attempt".into());
        }
        let id = request.attempt_id;
        let fingerprint = Sha256::digest(encode_request(request)?).to_vec();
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
                let result = decode_result(&response)?;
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
                Expr::value(encode_result(result)?),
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
