use crate::executions::application::application_error::ApplicationError;
use crate::executions::application::ports::executor::Executor;
use crate::executions::application::ports::journal_store::JournalStore;
use crate::executions::application::ports::journal_transaction::JournalTransaction;
use crate::executions::domain::execution::attempt::Attempt;
use crate::executions::domain::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::failure::failure;
use crate::executions::domain::execution::request::Request;

pub struct ExecutionController<S, E> {
    pub store: S,
    pub executor: E,
}

impl<S: JournalStore, E: Executor> ExecutionController<S, E> {
    pub async fn execute_next(&self) -> Result<Option<uuid::Uuid>, ApplicationError> {
        let mut transaction = self
            .store
            .begin()
            .await
            .map_err(ApplicationError::Journal)?;
        let Some(request) = transaction
            .next_request()
            .await
            .map_err(ApplicationError::Journal)?
        else {
            return Ok(None);
        };
        let attempt_id = request.attempt_id;
        let result = self.execute(&mut transaction, request).await?;
        transaction
            .acknowledge(attempt_id, result.is_some())
            .await
            .map_err(ApplicationError::Journal)?;
        transaction
            .commit()
            .await
            .map_err(ApplicationError::Journal)?;
        Ok(Some(attempt_id))
    }

    pub async fn execute(
        &self,
        transaction: &mut S::Transaction,
        request: Request,
    ) -> Result<Option<ExecutionResult>, ApplicationError> {
        let execution_id = request.execution_id;
        let attempt_id = request.attempt_id;
        let output = match transaction
            .claim(&request)
            .await
            .map_err(ApplicationError::Journal)?
        {
            // if the same attempt ID was used for a different request - reject it
            Attempt::Conflict => return Ok(None),
            // if the attempt has already finished - return the saved result
            Attempt::Finished(response) => return Ok(Some(response)),
            // if the same request was sent again but we have no saved result - don't retry
            // (we can't tell whether the script ran before the interruption)
            Attempt::Interrupted => failure("Previous attempt interrupted; outcome unknown"),
            Attempt::New => match request.validate() {
                Ok(()) => self
                    .executor
                    .execute(request)
                    .await
                    .map_err(ApplicationError::Execution)?,
                Err(reason) => failure(reason),
            },
        };
        let result = ExecutionResult {
            execution_id,
            attempt_id,
            stdout: output.stdout,
            stderr: output.stderr,
            exit_code: output.exit_code,
        };
        transaction
            .finish(&result)
            .await
            .map_err(ApplicationError::Journal)?;
        Ok(Some(result))
    }
}
