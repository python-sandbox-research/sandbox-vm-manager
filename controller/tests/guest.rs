use lapin::options::{BasicAckOptions, BasicGetOptions, BasicPublishOptions, QueueDeleteOptions};
use lapin::{BasicProperties, Connection, ConnectionProperties};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::{sleep, timeout};
use uuid::Uuid;
use vm_controller::execution::controller::ExecutionController;
use vm_controller::{
    Error, execution::journal::Journal, messaging::broker::Broker, settings::Settings,
};

#[tokio::test]
#[ignore = "requires RabbitMQ and the Linux launcher"]
async fn execute_through_rabbitmq_and_replay_a_finished_attempt() -> Result<(), Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("attempts.db");
    rusqlite::Connection::open(&path)?.execute_batch(include_str!("../migrations/attempts.sql"))?;
    let journal = Journal::open(path)?;
    let mut settings: Settings = envy::from_env()?;
    let queue = format!("vm.test.{}", Uuid::new_v4());
    let results = format!("{queue}.results");
    settings.vm_request_queue = queue.clone();
    settings.vm_result_queue = results.clone();
    let connection =
        Connection::connect(&settings.amqp_url, ConnectionProperties::default()).await?;
    let channel = connection.create_channel().await?;
    let broker = Broker::connect(settings).await?;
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
            ("python", "invalid", "print(42)", 126),
            ("uninstalled", "3.13", "print(42)", 126),
            ("uninstalled", "22", "print(42)", 126),
        ] {
            let attempt = Uuid::new_v4();
            let id = Uuid::new_v4();
            let payload = serde_json::to_vec(&json!({
                "execution_id":id, "attempt_id":attempt, "version":version,
                "language":language, "code":code
            }))?;
            let mut first = None;
            for _ in 0..2 {
                channel
                    .basic_publish(
                        "".into(),
                        queue.clone().into(),
                        BasicPublishOptions::default(),
                        &payload,
                        BasicProperties::default()
                            .with_content_type("application/json".into())
                            .with_type("execution.requested.v1".into())
                            .with_message_id(attempt.to_string().into()),
                    )
                    .await?
                    .await?;
                let delivery = timeout(Duration::from_secs(40), async {
                    loop {
                        if let Some(message) = channel
                            .basic_get(results.clone().into(), BasicGetOptions::default())
                            .await?
                        {
                            return Ok::<_, Error>(message);
                        }
                        sleep(Duration::from_millis(100)).await;
                    }
                })
                .await??;
                let output: Value = serde_json::from_slice(&delivery.data)?;
                assert_eq!(output["execution_id"], id.to_string());
                assert_eq!(output["attempt_id"], attempt.to_string());
                assert_eq!(
                    delivery.properties.kind().as_ref().unwrap().as_str(),
                    "execution.finished.v1"
                );
                assert_eq!(output["exit_code"], status, "{output}");
                if status == 0 {
                    assert!(output["stdout"].as_str().unwrap().starts_with("42 "));
                } else if status == 126 {
                    assert_eq!(output["stderr"], "Unsupported runtime");
                }
                if let Some(original) = first {
                    assert_eq!(original, output);
                }
                first = Some(output);
                delivery.ack(BasicAckOptions::default()).await?;
            }
        }
        Ok::<(), Error>(())
    };
    tokio::select! {
        result = broker.run(ExecutionController { journal }) => result?,
        result = test => result?,
    }
    for name in [queue, results] {
        channel
            .queue_delete(name.into(), QueueDeleteOptions::default())
            .await?;
    }
    Ok(())
}
