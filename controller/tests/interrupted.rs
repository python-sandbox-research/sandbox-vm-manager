use uuid::Uuid;
use vm_controller::Error;
use vm_controller::application::ports::{JournalStore, JournalTransaction};
use vm_controller::application::use_cases::ExecutionController;
use vm_controller::domain::execution::{Attempt, ExecutionResult, Request};
use vm_controller::infrastructure::db::open_journal;
use vm_controller::infrastructure::vm::MicroVmExecutor;
use vm_controller::settings::DatabaseSettings;

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn interrupted_attempt_is_not_replayed_or_reused_for_another_program() -> Result<(), Error> {
    let database: DatabaseSettings = envy::from_env()?;
    let url = &database.vm_database_url;
    let attempt_id = Uuid::new_v4();
    let execution_id = Uuid::new_v4();
    let request = |text: &str| Request {
        attempt_id,
        execution_id,
        language: "python".into(),
        version: "3.13".into(),
        code: text.into(),
    };
    {
        let store = open_journal(url).await?;
        let mut transaction = store.begin().await?;
        let Attempt::New = transaction.claim(&request("print(1)")).await? else {
            panic!("Expected a new attempt");
        };
        transaction
            .finish(&ExecutionResult {
                attempt_id,
                execution_id,
                exit_code: 0,
                stdout: "uncommitted".into(),
                stderr: String::new(),
            })
            .await?;
    }

    let controller = ExecutionController {
        store: open_journal(url).await?,
        executor: MicroVmExecutor,
    };
    let result = controller.execute(request("print(1)")).await?.unwrap();
    assert_eq!(
        result.stderr,
        "Previous attempt interrupted; outcome unknown"
    );
    assert_ne!(result.exit_code, 0);
    assert!(controller.execute(request("print(2)")).await?.is_none());

    let other = ExecutionController {
        store: open_journal(url).await?,
        executor: MicroVmExecutor,
    };
    assert_eq!(other.execute(request("print(1)")).await?, Some(result));
    Ok(())
}
