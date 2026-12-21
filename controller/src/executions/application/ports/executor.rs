use crate::error::Error;
use crate::executions::domain::execution::output::Output;
use crate::executions::domain::execution::request::Request;

pub trait Executor: Send + Sync {
    fn execute(&self, request: Request) -> impl Future<Output = Result<Output, Error>> + Send;
}
