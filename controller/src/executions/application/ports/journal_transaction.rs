use crate::error::Error;
use crate::executions::domain::execution::attempt::Attempt;
use crate::executions::domain::execution::execution_result::ExecutionResult;
use crate::executions::domain::execution::request::Request;

pub trait JournalTransaction: Send {
    fn next_request(&mut self) -> impl Future<Output = Result<Option<Request>, Error>> + Send;

    fn acknowledge(
        &mut self,
        attempt_id: uuid::Uuid,
        publish: bool,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn claim(&mut self, request: &Request) -> impl Future<Output = Result<Attempt, Error>> + Send;

    fn finish(
        &mut self,
        result: &ExecutionResult,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn commit(self) -> impl Future<Output = Result<(), Error>> + Send;
}
