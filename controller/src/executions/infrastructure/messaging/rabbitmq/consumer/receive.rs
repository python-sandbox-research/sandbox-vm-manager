use crate::error::Error;
use crate::executions::infrastructure::db::repository::inbox_repository::InboxRepository;
use crate::executions::infrastructure::messaging::rabbitmq::decode::decode;
use lapin::message::Delivery;
use lapin::options::BasicRejectOptions;

pub async fn receive(inbox: &InboxRepository, delivery: Delivery) -> Result<(), Error> {
    if let Some(request) = decode(&delivery)
        && inbox.receive(&request).await?
    {
        delivery.ack(Default::default()).await?;
    } else {
        delivery
            .reject(BasicRejectOptions { requeue: false })
            .await?;
    }
    Ok(())
}
