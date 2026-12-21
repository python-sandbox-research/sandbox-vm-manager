use crate::error::Error;
use crate::executions::domain::execution::request::Request;
use crate::executions::infrastructure::db::model::{inbox, record};
use crate::executions::infrastructure::dto::execution_requested::encode_request;
use sea_orm::{
    DatabaseConnection, EntityTrait, QuerySelect, Set, TransactionTrait, sea_query::OnConflict,
};
use sha2::{Digest, Sha256};

pub struct InboxRepository {
    pub db: DatabaseConnection,
}

impl InboxRepository {
    pub async fn receive(&self, request: &Request) -> Result<bool, Error> {
        let payload = encode_request(request)?;
        let id = request.attempt_id;
        let tx = self.db.begin().await?;
        let inserted = inbox::Entity::insert(inbox::ActiveModel {
            attempt_id: Set(id),
            payload: Set(payload.clone()),
            ..Default::default()
        })
        .on_conflict(OnConflict::new().do_nothing().to_owned())
        .exec_without_returning(&tx)
        .await?;
        if inserted == 0
            && let Some(pending) = inbox::Entity::find_by_id(id).one(&tx).await?
        {
            return Ok(pending.payload == payload);
        }
        let saved = record::Entity::find_by_id(id)
            .select_only()
            .column(record::Column::Fingerprint)
            .into_tuple::<Vec<u8>>()
            .one(&tx)
            .await?;
        if let Some(fingerprint) = saved
            && fingerprint != Sha256::digest(&payload).as_slice()
        {
            return Ok(false);
        }
        tx.commit().await?;
        Ok(true)
    }
}
