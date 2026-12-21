use crate::error::Error;
use crate::executions::application::ports::executor::Executor;
use crate::executions::application::ports::journal_store::JournalStore;
use crate::executions::application::use_cases::execution_controller::ExecutionController;
use crate::shutdown::Shutdown;
use std::time::Duration;

pub async fn run_executor(
    controller: &ExecutionController<impl JournalStore, impl Executor>,
    stop: &mut Shutdown,
) -> Result<(), Error> {
    let mut delay = Duration::ZERO;
    while !stop.during(delay).await {
        delay = match controller.execute_next().await? {
            Some(_) => Duration::ZERO,
            None => Duration::from_millis(200),
        };
    }
    Ok(())
}
