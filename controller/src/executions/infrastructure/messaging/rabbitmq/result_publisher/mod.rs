mod connect;
pub use connect::connect_publisher;

use super::publish_confirmed::publish_confirmed;
use crate::error::Error;
use lapin::{BasicProperties, Channel, Connection};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

pub struct ResultPublisher {
    _connection: Connection,
    channel: Channel,
    queue: String,
}

impl ResultPublisher {
    pub async fn publish(&self, id: Uuid, payload: &[u8]) -> Result<(), Error> {
        let properties = BasicProperties::default()
            .with_delivery_mode(2)
            .with_content_type("application/json".into())
            .with_type("execution.finished.v1".into())
            .with_message_id(id.to_string().into());
        timeout(
            Duration::from_secs(10),
            publish_confirmed(
                &self.channel,
                &self.queue,
                payload,
                properties,
                "Result publication was not confirmed",
            ),
        )
        .await?
    }
}
