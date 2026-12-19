use crate::Error;
use crate::domain::execution::{Attempt, ExecutionResult, Request};

pub trait JournalTransaction: Send {
    fn claim(&mut self, request: &Request) -> impl Future<Output = Result<Attempt, Error>> + Send;

    fn finish(
        &mut self,
        result: &ExecutionResult,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn commit(self) -> impl Future<Output = Result<(), Error>> + Send;
}
