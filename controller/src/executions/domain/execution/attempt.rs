use crate::executions::domain::execution::execution_result::ExecutionResult;

pub enum Attempt {
    New,
    Interrupted,
    Finished(ExecutionResult),
    Conflict,
}
