use crate::Error;
use crate::application::ports::{Executor, JournalStore};
use crate::application::use_cases::ExecutionController;
use crate::infrastructure::messaging::broker::Broker;
use crate::infrastructure::messaging::decode::decode;
use futures_util::TryStreamExt;

pub async fn consume(
    broker: &Broker,
    controller: ExecutionController<impl JournalStore, impl Executor>,
) -> Result<(), Error> {
    let mut messages = broker.messages().await?;
    while let Some(delivery) = messages.try_next().await? {
        let Some(request) = decode(&delivery) else {
            broker.reject(delivery).await?;
            continue;
        };
        let attempt = request.attempt_id.to_string();
        let Some(result) = controller.execute(request).await? else {
            eprintln!("Conflicting attempt {attempt}");
            broker.reject(delivery).await?;
            continue;
        };
        let response = serde_json::to_vec(&result)?;
        broker
            .reply_and_ack(delivery, "execution.finished.v1", attempt, &response)
            .await?;
    }
    Err("Request consumer cancelled".into())
}
