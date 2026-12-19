use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;
use vm_controller::Error;
use vm_controller::application::ports::{JournalStore, JournalTransaction};
use vm_controller::domain::execution::{Attempt, ExecutionResult, Request};
use vm_controller::infrastructure::db::open_journal;
use vm_controller::settings::DatabaseSettings;

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn duplicate_waits_for_the_active_controller_and_reuses_its_result() -> Result<(), Error> {
    let database: DatabaseSettings = envy::from_env()?;
    let first_store = open_journal(&database.vm_database_url).await?;
    let second_store = open_journal(&database.vm_database_url).await?;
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
