use crate::Error;
use crate::application::ports::JournalStore;
use crate::infrastructure::db::transaction::postgres_journal_transaction::PostgresJournalTransaction;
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
