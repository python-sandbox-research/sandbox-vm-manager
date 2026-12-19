use futures_util::StreamExt;
use lapin::{BasicProperties, Connection};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;
use vm_controller::application::use_cases::ExecutionController;
use vm_controller::settings::DatabaseSettings;
use vm_controller::{
    Error,
    infrastructure::{
        db::open_journal,
        messaging::{broker::connect, consume},
        vm::MicroVmExecutor,
    },
    settings::BrokerSettings,
};

#[tokio::test]
#[ignore = "requires RabbitMQ and the Linux launcher"]
async fn execute_through_rabbitmq_and_replay_a_finished_attempt() -> Result<(), Error> {
    let database: DatabaseSettings = envy::from_env()?;
    let store = open_journal(&database.vm_database_url).await?;
    let mut settings: BrokerSettings = envy::from_env()?;
    let queue = format!("vm.test.{}", Uuid::new_v4());
    let results = format!("{queue}.results");
    settings.vm_request_queue = queue.clone();
    settings.vm_result_queue = results.clone();
    let connection = Connection::connect(&settings.amqp_url, Default::default()).await?;
    let channel = connection.create_channel().await?;
    let broker = connect(settings).await?;
    let mut replies = channel
        .basic_consume(
            results.clone().into(),
            "".into(),
            Default::default(),
            Default::default(),
        )
        .await?;
    let test = async {
        for (language, version, code, status) in [
            (
                "python",
                "3.13",
                "import os,uuid,pathlib\nassert os.geteuid()==65534\nassert os.listdir('/sys/class/net')==['lo']\nassert os.statvfs('/').f_flag & os.ST_RDONLY\npathlib.Path('/tmp/previous').touch(exist_ok=False)\nprint(6*7,uuid.uuid4())",
                0,
            ),
            (
                "python",
                "3.13",
                "import pathlib,sys\nassert not pathlib.Path('/tmp/previous').exists()\nsys.exit(7)",
                7,
            ),
            ("python", "3.15", "import time; time.sleep(20)", 124),
            ("python", "3.11", "print('x'*100000)", 125),
            ("python", "3.13", " ", 126),
            ("python", "3/13", "print(42)", 126),
            ("python", "invalid", "print(42)", 126),
            ("uninstalled", "3.13", "print(42)", 126),
            ("uninstalled", "22", "print(42)", 126),
        ] {
            let attempt = Uuid::new_v4();
            let id = Uuid::new_v4();
            let mut request = json!({
                "execution_id":id, "attempt_id":attempt, "version":version,
                "language":language, "code":code
            });
            let payload = serde_json::to_vec(&request)?;
            request["code"] = json!("print('conflict')");
            let conflict = serde_json::to_vec(&request)?;
            let mut first = None;
            for (body, expect_reply) in [
                (b"invalid".as_slice(), false),
                (payload.as_slice(), true),
                (conflict.as_slice(), false),
                (payload.as_slice(), true),
            ] {
                channel
                    .basic_publish(
                        "".into(),
                        queue.clone().into(),
                        Default::default(),
                        body,
                        BasicProperties::default()
                            .with_content_type("application/json".into())
                            .with_type("execution.requested.v1".into())
                            .with_message_id(attempt.to_string().into()),
                    )
                    .await?
                    .await?;
                if !expect_reply {
                    continue;
                }
                let delivery = timeout(Duration::from_secs(40), replies.next())
                    .await?
                    .ok_or("Result consumer cancelled")??;
                let output: Value = serde_json::from_slice(&delivery.data)?;
                assert_eq!(output["execution_id"], id.to_string());
                assert_eq!(output["attempt_id"], attempt.to_string());
                assert_eq!(
                    delivery.properties.kind().as_ref().unwrap().as_str(),
                    "execution.finished.v1"
                );
                assert_eq!(
                    delivery.properties.message_id().as_ref().unwrap().as_str(),
                    attempt.to_string()
                );
                assert_eq!(output["exit_code"], status, "{output}");
                if status == 0 {
                    assert!(output["stdout"].as_str().unwrap().starts_with("42 "));
                } else if status == 126 {
                    let reason = match (version, code) {
                        (_, " ") => "Invalid source",
                        ("3/13", _) => "Invalid runtime",
                        _ => "Unsupported runtime",
                    };
                    assert_eq!(output["stderr"], reason);
                }
                if let Some(original) = first {
                    assert_eq!(original, output);
                }
                first = Some(output);
                delivery.ack(Default::default()).await?;
            }
        }
        Ok::<(), Error>(())
    };
    tokio::select! {
        result = consume(&broker, ExecutionController { store, executor: MicroVmExecutor }) => result?,
        result = test => result?,
    }
    for name in [queue, results] {
        channel
            .queue_delete(name.into(), Default::default())
            .await?;
    }
    Ok(())
}
