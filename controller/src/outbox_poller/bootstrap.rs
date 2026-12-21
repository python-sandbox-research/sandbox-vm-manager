use vm_controller::error::Error;
use vm_controller::executions::infrastructure::db::connect::connect;
use vm_controller::executions::infrastructure::messaging::rabbitmq::result_publisher::connect_publisher;
use vm_controller::executions::infrastructure::outbox::poller::OutboxPoller;
use vm_controller::retry::retry;
use vm_controller::settings::messaging_settings::MessagingSettings;

pub async fn bootstrap(settings: MessagingSettings) -> Result<(), Error> {
    settings.validate()?;
    let db = connect(&settings.vm_database_url).await?;
    retry(async |stop| {
        let publisher = connect_publisher(&settings.amqp_url, &settings.vm_result_queue).await?;
        OutboxPoller {
            db: db.clone(),
            publisher,
        }
        .run(stop)
        .await
    })
    .await
}
