use crate::Error;
use crate::domain::execution::{Output, Request};

pub trait Executor: Send + Sync {
    fn execute(&self, request: Request) -> impl Future<Output = Result<Output, Error>> + Send;
}
