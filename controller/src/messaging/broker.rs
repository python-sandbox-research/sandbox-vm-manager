use crate::{
    Error, execution::controller::ExecutionController, messaging::decode::decode,
    settings::Settings,
};
use futures_util::StreamExt;
use lapin::message::Delivery;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, BasicQosOptions, BasicRejectOptions,
    ConfirmSelectOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{BasicProperties, Channel, Confirmation, Connection, ConnectionProperties};
use std::time::Duration;
use tokio::time::timeout;

pub struct Broker {
    _connection: Connection,
    channel: Channel,
    settings: Settings,
}

impl Broker {
    pub async fn connect(settings: Settings) -> Result<Self, Error> {
        if settings.vm_request_queue == settings.vm_result_queue {
            return Err("VM queues must be distinct".into());
        }
        let connection =
            Connection::connect(&settings.amqp_url, ConnectionProperties::default()).await?;
        let channel = connection.create_channel().await?;
        for queue in [&settings.vm_request_queue, &settings.vm_result_queue] {
            let mut arguments = FieldTable::default();
            arguments.insert(
                "x-queue-type".into(),
                AMQPValue::LongString("quorum".into()),
            );
            channel
                .queue_declare(
                    queue.clone().into(),
                    QueueDeclareOptions {
                        durable: true,
                        ..Default::default()
                    },
                    arguments,
                )
                .await?;
        }
        channel
            .confirm_select(ConfirmSelectOptions::default())
            .await?;
        channel.basic_qos(1, BasicQosOptions::default()).await?;
        Ok(Self {
            _connection: connection,
            channel,
            settings,
        })
    }

    pub async fn run(self, mut controller: ExecutionController) -> Result<(), Error> {
        let mut consumer = self
            .channel
            .basic_consume(
                self.settings.vm_request_queue.clone().into(),
                "".into(),
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?;
        while let Some(delivery) = consumer.next().await {
            self.handle(delivery?, &mut controller).await?;
        }
        Err("Request consumer cancelled".into())
    }

    async fn handle(
        &self,
        delivery: Delivery,
        controller: &mut ExecutionController,
    ) -> Result<(), Error> {
        let Some(request) = decode(&delivery) else {
            delivery
                .reject(BasicRejectOptions { requeue: false })
                .await?;
            return Ok(());
        };
        let attempt = request.attempt_id.to_string();
        let Some(response) = controller.execute(request).await? else {
            eprintln!("Conflicting attempt {attempt}");
            delivery
                .reject(BasicRejectOptions { requeue: false })
                .await?;
            return Ok(());
        };
        self.publish(attempt, &response).await?;
        delivery.ack(BasicAckOptions::default()).await?;
        Ok(())
    }

    async fn publish(&self, attempt: String, payload: &[u8]) -> Result<(), Error> {
        let properties = BasicProperties::default()
            .with_delivery_mode(2)
            .with_content_type("application/json".into())
            .with_type("execution.finished.v1".into())
            .with_message_id(attempt.into());
        let confirmation = timeout(Duration::from_secs(10), async {
            self.channel
                .basic_publish(
                    "".into(),
                    self.settings.vm_result_queue.clone().into(),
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
            return Err("Execution result was not confirmed".into());
        }
        Ok(())
    }
}
