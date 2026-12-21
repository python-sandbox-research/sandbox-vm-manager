use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;
use vm_controller::error::Error;
use vm_controller::executions::application::ports::journal_store::JournalStore;
use vm_controller::executions::application::ports::journal_transaction::JournalTransaction;
use vm_controller::executions::domain::execution::attempt::Attempt;
use vm_controller::executions::domain::execution::execution_result::ExecutionResult;
use vm_controller::executions::domain::execution::request::Request;
use vm_controller::executions::infrastructure::db::connect::connect_journal;
use vm_controller::settings::database_settings::DatabaseSettings;

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn duplicate_waits_for_the_active_controller_and_reuses_its_result() -> Result<(), Error> {
    let database: DatabaseSettings = envy::from_env()?;
    let first_store = connect_journal(&database.vm_database_url).await?;
    let second_store = connect_journal(&database.vm_database_url).await?;
    let mut first = first_store.begin().await?;
    let mut second = second_store.begin().await?;
    let request = Request {
        attempt_id: Uuid::new_v4(),
        execution_id: Uuid::new_v4(),
        language: "python".into(),
        version: "3.13".into(),
        code: "print(42)".into(),
    };
    let Attempt::New = first.claim(&request).await? else {
        panic!("Expected a new attempt");
    };
    let duplicate = second.claim(&request);
    tokio::pin!(duplicate);
    assert!(
        timeout(Duration::from_millis(250), &mut duplicate)
            .await
            .is_err()
    );
    let mut result = ExecutionResult {
        attempt_id: request.attempt_id,
        execution_id: Uuid::new_v4(),
        exit_code: 0,
        stdout: "42".into(),
        stderr: String::new(),
    };
    assert!(first.finish(&result).await.is_err());
    result.execution_id = request.execution_id;
    first.finish(&result).await?;
    assert!(
        timeout(Duration::from_millis(250), &mut duplicate)
            .await
            .is_err()
    );
    first.commit().await?;
    let Attempt::Finished(response) = timeout(Duration::from_secs(5), duplicate).await?? else {
        panic!("Expected the saved result");
    };
    assert_eq!(response, result);
    Ok(())
}
