use crate::Error;
use crate::application::ports::JournalTransaction;

pub trait JournalStore: Send + Sync {
    type Transaction: JournalTransaction;

    fn begin(&self) -> impl Future<Output = Result<Self::Transaction, Error>> + Send;
}
