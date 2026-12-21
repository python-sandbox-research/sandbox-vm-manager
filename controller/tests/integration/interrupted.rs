use uuid::Uuid;
use vm_controller::error::Error;
use vm_controller::executions::application::ports::journal_store::JournalStore;
use vm_controller::executions::application::ports::journal_transaction::JournalTransaction;
use vm_controller::executions::application::use_cases::execution_controller::ExecutionController;
use vm_controller::executions::domain::execution::attempt::Attempt;
use vm_controller::executions::domain::execution::execution_result::ExecutionResult;
use vm_controller::executions::domain::execution::request::Request;
use vm_controller::executions::infrastructure::db::connect::connect_journal;
use vm_controller::executions::infrastructure::vm::micro_vm_executor::MicroVmExecutor;
use vm_controller::settings::database_settings::DatabaseSettings;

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
        let store = connect_journal(url).await?;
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
        store: connect_journal(url).await?,
        executor: MicroVmExecutor,
    };
    let mut tx = controller.store.begin().await?;
    let result = controller
        .execute(&mut tx, request("print(1)"))
        .await?
        .unwrap();
    tx.commit().await?;
    assert_eq!(
        result.stderr,
        "Previous attempt interrupted; outcome unknown"
    );
    assert_ne!(result.exit_code, 0);
    let mut tx = controller.store.begin().await?;
    assert!(
        controller
            .execute(&mut tx, request("print(2)"))
            .await?
            .is_none()
    );
    tx.commit().await?;

    let other = ExecutionController {
        store: connect_journal(url).await?,
        executor: MicroVmExecutor,
    };
    let mut tx = other.store.begin().await?;
    assert_eq!(
        other.execute(&mut tx, request("print(1)")).await?,
        Some(result)
    );
    Ok(())
}
