use crate::domain::execution::ExecutionResult;

pub enum Attempt {
    New,
    Interrupted,
    Finished(ExecutionResult),
    Conflict,
}
