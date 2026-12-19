mod connect;

pub use connect::connect;

use crate::Error;
use lapin::message::Delivery;
use lapin::options::{BasicPublishOptions, BasicRejectOptions};
use lapin::types::ShortString;
use lapin::{BasicProperties, Channel, Confirmation, Connection, Consumer};
use std::time::Duration;
use tokio::time::timeout;

pub struct Broker {
    _connection: Connection,
    channel: Channel,
    requests: ShortString,
    results: ShortString,
}

impl Broker {
    pub async fn messages(&self) -> Result<Consumer, Error> {
        Ok(self
            .channel
            .basic_consume(
                self.requests.clone(),
                "".into(),
                Default::default(),
                Default::default(),
            )
            .await?)
    }

    pub async fn reject(&self, delivery: Delivery) -> Result<(), Error> {
        delivery
            .reject(BasicRejectOptions { requeue: false })
            .await?;
        Ok(())
    }

    pub async fn reply_and_ack(
        &self,
        delivery: Delivery,
        kind: &str,
        message_id: String,
        payload: &[u8],
    ) -> Result<(), Error> {
        let properties = BasicProperties::default()
            .with_delivery_mode(2)
            .with_content_type("application/json".into())
            .with_type(kind.into())
            .with_message_id(message_id.into());
        let confirmation = timeout(Duration::from_secs(10), async {
            self.channel
                .basic_publish(
                    "".into(),
                    self.results.clone(),
                    BasicPublishOptions {
                        mandatory: true,
                        ..Default::default()
                    },
                    payload,
                    properties,
                )
                .await?
                .await
        })
        .await??;
        if !matches!(confirmation, Confirmation::Ack(None)) {
            return Err("Reply was not confirmed".into());
        }
        delivery.ack(Default::default()).await?;
        Ok(())
    }
}
