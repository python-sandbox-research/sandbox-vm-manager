use vm_controller::settings::database_settings::DatabaseSettings;
use vm_controller::settings::messaging_settings::MessagingSettings;

#[test]
fn only_inbox_and_outbox_need_broker_settings() {
    let database = [(
        "VM_DATABASE_URL".into(),
        "postgres://localhost/vm_manager".into(),
    )];
    let broker = [
        ("AMQP_URL".into(), "amqp://localhost".into()),
        ("VM_REQUEST_QUEUE".into(), "requests".into()),
        ("VM_RESULT_QUEUE".into(), "results".into()),
    ];
    let migration: DatabaseSettings = envy::from_iter(database.clone()).unwrap();
    assert!(envy::from_iter::<_, MessagingSettings>(database.clone()).is_err());
    assert!(envy::from_iter::<_, MessagingSettings>(broker.clone()).is_err());
    let mut messaging: MessagingSettings =
        envy::from_iter(database.into_iter().chain(broker)).unwrap();
    assert_eq!(migration.vm_database_url, messaging.vm_database_url);
    assert_eq!(messaging.vm_request_queue, "requests");
    assert_eq!(messaging.vm_result_queue, "results");
    messaging.validate().unwrap();
    messaging
        .vm_result_queue
        .clone_from(&messaging.vm_request_queue);
    assert!(messaging.validate().is_err());
}
