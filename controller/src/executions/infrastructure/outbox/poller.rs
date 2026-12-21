use crate::error::Error;
use crate::executions::infrastructure::db::model::{record, result_outbox};
use crate::executions::infrastructure::db::repository::claim_result::claim_result;
use crate::executions::infrastructure::messaging::rabbitmq::result_publisher::ResultPublisher;
use crate::shutdown::Shutdown;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use std::time::Duration;
use uuid::Uuid;

pub struct OutboxPoller {
    pub db: DatabaseConnection,
    pub publisher: ResultPublisher,
}

impl OutboxPoller {
    pub async fn publish_next(&self) -> Result<Option<Uuid>, Error> {
        let Some(message) = claim_result(&self.db).await? else {
            return Ok(None);
        };
        let id = message.attempt_id;
        let response = record::Entity::find_by_id(id)
            .one(&self.db)
            .await?
            .and_then(|row| row.response)
            .ok_or("Missing journal result")?;
        self.publisher.publish(id, &response).await?;
        result_outbox::Entity::delete_by_id(id)
            .filter(result_outbox::Column::AvailableAt.eq(message.available_at))
            .exec(&self.db)
            .await?;
        Ok(Some(id))
    }

    pub async fn run(&self, stop: &mut Shutdown) -> Result<(), Error> {
        let mut delay = Duration::ZERO;
        while !stop.during(delay).await {
            delay = match self.publish_next().await? {
                Some(_) => Duration::ZERO,
                None => Duration::from_millis(200),
            };
        }
        Ok(())
    }
}
