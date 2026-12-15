use crate::Error;
use crate::execution::{
    attempt::Attempt, journal::Journal, output::Output, request::Request, run::run,
};

pub struct ExecutionController {
    pub journal: Journal,
}

impl ExecutionController {
    pub async fn execute(&mut self, request: Request) -> Result<Option<Vec<u8>>, Error> {
        let execution_id = request.execution_id;
        let attempt = request.attempt_id;
        let output = match self.journal.claim(&request)? {
            Attempt::Conflict => return Ok(None),
            Attempt::Finished(response) => return Ok(Some(response)),
            Attempt::Interrupted => {
                Output::failure("Previous attempt interrupted; outcome unknown")
            }
            Attempt::New => match tokio::task::spawn_blocking(move || run(&request)).await? {
                Ok(output) => output,
                Err(error) => {
                    eprintln!("Execution {execution_id} failed: {error}");
                    Output::failure("VM execution interrupted")
                }
            },
        };
        let response = serde_json::to_vec(&serde_json::json!({
            "execution_id": execution_id,
            "attempt_id": attempt,
            "stdout": output.stdout,
            "stderr": output.stderr,
            "exit_code": output.exit_code,
        }))?;
        self.journal.finish(attempt, &response)?;
        Ok(Some(response))
    }
}
