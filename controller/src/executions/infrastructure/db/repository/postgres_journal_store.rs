use crate::error::Error;
use crate::executions::application::ports::journal_store::JournalStore;
use crate::executions::infrastructure::db::transaction::postgres_journal_transaction::PostgresJournalTransaction;
use sea_orm::{DatabaseConnection, TransactionTrait};

pub struct PostgresJournalStore {
    pub transactions: DatabaseConnection,
    pub reservations: DatabaseConnection,
}

impl JournalStore for PostgresJournalStore {
    type Transaction = PostgresJournalTransaction;

    async fn begin(&self) -> Result<Self::Transaction, Error> {
        Ok(PostgresJournalTransaction {
            transaction: self.transactions.begin().await?,
            reservations: self.reservations.clone(),
            claimed: None,
        })
    }
}
