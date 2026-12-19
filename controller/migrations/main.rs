use sea_orm::{ConnectionTrait, Database};
use vm_controller::Error;
use vm_controller::settings::DatabaseSettings;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let settings: DatabaseSettings = envy::from_env()?;
    let db = Database::connect(settings.vm_database_url).await?;
    db.execute_unprepared(include_str!("attempts.sql")).await?;
    db.close().await?;
    Ok(())
}
