use crate::Error;
use crate::application::ports::{Executor, JournalStore, JournalTransaction};
use crate::domain::execution::{Attempt, ExecutionResult, Request, failure};

pub struct ExecutionController<S, E> {
    pub store: S,
    pub executor: E,
}

impl<S: JournalStore, E: Executor> ExecutionController<S, E> {
    pub async fn execute(&self, request: Request) -> Result<Option<ExecutionResult>, Error> {
        let execution_id = request.execution_id;
        let attempt_id = request.attempt_id;
        let mut transaction = self.store.begin().await?;
        let output = match transaction.claim(&request).await? {
            // if the same attempt ID was used for a different request - reject it
            Attempt::Conflict => return Ok(None),
            // if the attempt has already finished - return the saved result
            Attempt::Finished(response) => return Ok(Some(response)),
            // if the same request was sent again but we have no saved result - don't retry
            // (we can't tell whether the script ran before the interruption)
            Attempt::Interrupted => failure("Previous attempt interrupted; outcome unknown"),
            Attempt::New => match request.validate() {
                Ok(()) => self.executor.execute(request).await?,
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
        transaction.finish(&result).await?;
        transaction.commit().await?;
        Ok(Some(result))
    }
}
