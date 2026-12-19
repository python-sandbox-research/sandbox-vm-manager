use crate::Error;
use crate::application::ports::JournalStore;
use crate::infrastructure::db::repository::postgres_journal_store::PostgresJournalStore;
use sea_orm::{ConnectOptions, Database};
use std::time::Duration;

pub async fn open_journal(url: &str) -> Result<impl JournalStore, Error> {
    let mut options = ConnectOptions::new(url);
    options
        .max_connections(1)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(5))
        .sqlx_logging(false);
    Ok(PostgresJournalStore {
        transactions: Database::connect(options.clone()).await?,
        reservations: Database::connect(options).await?,
    })
}
