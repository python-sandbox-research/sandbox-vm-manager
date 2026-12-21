use crate::error::Error;
use crate::executions::application::ports::journal_transaction::JournalTransaction;

pub trait JournalStore: Send + Sync {
    type Transaction: JournalTransaction;

    fn begin(&self) -> impl Future<Output = Result<Self::Transaction, Error>> + Send;
}
