use vm_controller::error::Error;
use vm_controller::executions::infrastructure::db::connect::connect;
use vm_controller::executions::infrastructure::db::repository::inbox_repository::InboxRepository;
use vm_controller::executions::infrastructure::messaging::rabbitmq::consumer::connect_consumer;
use vm_controller::retry::retry;
use vm_controller::settings::messaging_settings::MessagingSettings;

pub async fn bootstrap(settings: MessagingSettings) -> Result<(), Error> {
    settings.validate()?;
    let inbox = InboxRepository {
        db: connect(&settings.vm_database_url).await?,
    };
    retry(async |stop| {
        connect_consumer(&settings.amqp_url, &settings.vm_request_queue)
            .await?
            .run(&inbox, stop)
            .await
    })
    .await
}
