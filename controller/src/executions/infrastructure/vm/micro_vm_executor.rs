use crate::error::Error;
use crate::executions::application::ports::executor::Executor;
use crate::executions::domain::execution::failure::failure;
use crate::executions::domain::execution::output::Output;
use crate::executions::domain::execution::request::Request;
use crate::executions::infrastructure::vm::run::run;

pub struct MicroVmExecutor;

impl Executor for MicroVmExecutor {
    async fn execute(&self, request: Request) -> Result<Output, Error> {
        let execution_id = request.execution_id;
        match tokio::task::spawn_blocking(move || run(&request)).await? {
            Ok(output) => Ok(output),
            Err(error) => {
                eprintln!("Execution {execution_id} failed: {error}");
                Ok(failure("VM execution interrupted"))
            }
        }
    }
}
