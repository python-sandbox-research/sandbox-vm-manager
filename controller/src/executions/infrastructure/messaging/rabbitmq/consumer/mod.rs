mod connect;
mod receive;

use crate::error::Error;
use crate::executions::infrastructure::db::repository::inbox_repository::InboxRepository;
use crate::shutdown::Shutdown;
pub use connect::connect_consumer;
use futures_util::TryStreamExt;
use lapin::{Connection, Consumer};
use receive::receive;

pub struct RabbitConsumer {
    _connection: Connection,
    consumer: Consumer,
}

impl RabbitConsumer {
    pub async fn run(mut self, inbox: &InboxRepository, stop: &mut Shutdown) -> Result<(), Error> {
        loop {
            let delivery = tokio::select! {
                biased;
                _ = stop.wait() => return Ok(()),
                next = self.consumer.try_next() => next?.ok_or("Request consumer cancelled")?,
            };
            receive(inbox, delivery).await?;
        }
    }
}
