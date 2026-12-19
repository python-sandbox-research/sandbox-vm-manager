use crate::Error;
use crate::infrastructure::messaging::broker::Broker;
use crate::settings::BrokerSettings;
use lapin::Connection;
use lapin::options::QueueDeclareOptions;
use lapin::types::{AMQPValue, FieldTable, ShortString};

pub async fn connect(settings: BrokerSettings) -> Result<Broker, Error> {
    if settings.vm_request_queue == settings.vm_result_queue {
        return Err("VM queues must be distinct".into());
    }
    let connection = Connection::connect(&settings.amqp_url, Default::default()).await?;
    let channel = connection.create_channel().await?;

    let mut arguments = FieldTable::default();
    arguments.insert(
        "x-queue-type".into(),
        AMQPValue::LongString("quorum".into()),
    );
    let options = QueueDeclareOptions {
        durable: true,
        ..Default::default()
    };
    let requests: ShortString = settings.vm_request_queue.into();
    let results = settings.vm_result_queue.into();
    for queue in [&requests, &results] {
        channel
            .queue_declare(queue.clone(), options, arguments.clone())
            .await?;
    }
    channel.confirm_select(Default::default()).await?;
    channel.basic_qos(1, Default::default()).await?;
    Ok(Broker {
        _connection: connection,
        channel,
        requests,
        results,
    })
}
