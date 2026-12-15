use sha2::{Digest, Sha256};
use uuid::Uuid;
use vm_controller::execution::controller::ExecutionController;
use vm_controller::{
    Error,
    execution::{journal::Journal, request::Request},
};

#[tokio::test]
async fn interrupted_attempt_is_not_replayed_or_reused_for_another_program() -> Result<(), Error> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("attempts.db");
    let db = rusqlite::Connection::open(&path)?;
    db.execute_batch(include_str!("../migrations/attempts.sql"))?;
    let attempt_id = Uuid::new_v4();
    let execution_id = Uuid::new_v4();
    let request = |text: &str| Request {
        attempt_id,
        execution_id,
        language: "python".into(),
        version: "3.13".into(),
        code: text.into(),
    };
    let fingerprint = Sha256::digest(serde_json::to_vec(&request("print(1)"))?);
    db.execute(
        "INSERT INTO attempts (id, fingerprint) VALUES (?1, ?2)",
        rusqlite::params![attempt_id.to_string(), fingerprint.as_slice()],
    )?;
    drop(db);
    let mut controller = ExecutionController {
        journal: Journal::open(&path)?,
    };
    assert!(Journal::open(&path).is_err());
    let result = controller.execute(request("print(1)")).await?.unwrap();
    let output: serde_json::Value = serde_json::from_slice(&result)?;
    assert_eq!(
        output["stderr"],
        "Previous attempt interrupted; outcome unknown"
    );
    assert_ne!(output["exit_code"], 0);
    assert!(controller.execute(request("print(2)")).await?.is_none());
    drop(controller);
    assert_eq!(
        ExecutionController {
            journal: Journal::open(path)?
        }
        .execute(request("print(1)"))
        .await?,
        Some(result)
    );
    Ok(())
}
