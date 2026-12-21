use crate::error::Error;
use crate::executions::infrastructure::db::repository::postgres_journal_store::PostgresJournalStore;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;

pub async fn connect(url: &str) -> Result<DatabaseConnection, Error> {
    let mut options = ConnectOptions::new(url);
    options
        .max_connections(1)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(5))
        .sqlx_logging(false);
    Ok(Database::connect(options).await?)
}

pub async fn connect_journal(url: &str) -> Result<PostgresJournalStore, Error> {
    Ok(PostgresJournalStore {
        transactions: connect(url).await?,
        reservations: connect(url).await?,
    })
}
