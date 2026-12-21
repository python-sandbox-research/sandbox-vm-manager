use lapin::Connection;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, sea_query::Expr};
use uuid::Uuid;
use vm_controller::error::Error;
use vm_controller::executions::application::ports::journal_store::JournalStore;
use vm_controller::executions::application::ports::journal_transaction::JournalTransaction;
use vm_controller::executions::application::use_cases::execution_controller::ExecutionController;
use vm_controller::executions::domain::execution::request::Request;
use vm_controller::executions::infrastructure::db::connect::{connect, connect_journal};
use vm_controller::executions::infrastructure::db::model::{inbox, record, result_outbox};
use vm_controller::executions::infrastructure::db::repository::inbox_repository::InboxRepository;
use vm_controller::executions::infrastructure::dto::execution_finished::decode_result;
use vm_controller::executions::infrastructure::messaging::rabbitmq::result_publisher::connect_publisher;
use vm_controller::executions::infrastructure::outbox::poller::OutboxPoller;
use vm_controller::executions::infrastructure::vm::micro_vm_executor::MicroVmExecutor;
use vm_controller::settings::messaging_settings::MessagingSettings;

#[tokio::test]
#[ignore = "requires PostgreSQL and RabbitMQ"]
async fn rollback_preserves_inbox_and_unconfirmed_publication_preserves_outbox() -> Result<(), Error>
{
    let _guard = super::QUEUES.lock().await;
    let settings: MessagingSettings = envy::from_env()?;
    let db = connect(&settings.vm_database_url).await?;
    let inbox = InboxRepository { db: db.clone() };
    let controller = ExecutionController {
        store: connect_journal(&settings.vm_database_url).await?,
        executor: MicroVmExecutor,
    };
    let id = Uuid::new_v4();
    let mut request = Request {
        attempt_id: id,
        execution_id: Uuid::new_v4(),
        language: "python".into(),
        version: "3.13".into(),
        code: " ".into(),
    };
    assert!(inbox.receive(&request).await?);
    assert!(inbox.receive(&request).await?);
    request.code = "print(1)".into();
    assert!(!inbox.receive(&request).await?);
    {
        let mut tx = controller.store.begin().await?;
        let pending = tx.next_request().await?.unwrap();
        assert_eq!(pending.attempt_id, id);
        let other = connect_journal(&settings.vm_database_url).await?;
        assert!(other.begin().await?.next_request().await?.is_none());
        let result = controller.execute(&mut tx, pending).await?.unwrap();
        assert_eq!(result.stderr, "Invalid source");
        tx.acknowledge(id, true).await?;
    }
    assert!(inbox::Entity::find_by_id(id).one(&db).await?.is_some());
    assert!(
        record::Entity::find_by_id(id)
            .one(&db)
            .await?
            .unwrap()
            .response
            .is_none()
    );
    assert!(
        result_outbox::Entity::find_by_id(id)
            .one(&db)
            .await?
            .is_none()
    );
    assert_eq!(controller.execute_next().await?, Some(id));
    assert!(inbox::Entity::find_by_id(id).one(&db).await?.is_none());
    assert!(!inbox.receive(&request).await?);
    let response = record::Entity::find_by_id(id)
        .one(&db)
        .await?
        .unwrap()
        .response
        .unwrap();
    assert_eq!(
        decode_result(&response)?.stderr,
        "Previous attempt interrupted; outcome unknown"
    );

    let queue = format!("vm.test.{id}.results");
    let connection = Connection::connect(&settings.amqp_url, Default::default()).await?;
    let channel = connection.create_channel().await?;
    let mut poller = OutboxPoller {
        db: db.clone(),
        publisher: connect_publisher(&settings.amqp_url, &queue).await?,
    };
    channel
        .queue_delete(queue.clone().into(), Default::default())
        .await?;
    assert!(poller.publish_next().await.is_err());
    assert!(
        result_outbox::Entity::find_by_id(id)
            .one(&db)
            .await?
            .is_some()
    );
    assert_eq!(poller.publish_next().await?, None);
    result_outbox::Entity::update_many()
        .filter(result_outbox::Column::AttemptId.eq(id))
        .col_expr(
            result_outbox::Column::AvailableAt,
            Expr::current_timestamp(),
        )
        .exec(&db)
        .await?;
    poller.publisher = connect_publisher(&settings.amqp_url, &queue).await?;
    assert_eq!(poller.publish_next().await?, Some(id));
    assert!(
        result_outbox::Entity::find_by_id(id)
            .one(&db)
            .await?
            .is_none()
    );
    let delivery = channel
        .basic_get(queue.clone().into(), Default::default())
        .await?
        .unwrap();
    assert_eq!(delivery.data, response);
    delivery.ack(Default::default()).await?;
    channel
        .queue_delete(queue.into(), Default::default())
        .await?;
    Ok(())
}
