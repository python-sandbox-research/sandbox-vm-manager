mod bootstrap;

use crate::bootstrap::bootstrap;
use vm_controller::error::Error;
use vm_controller::settings::database_settings::DatabaseSettings;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let settings: DatabaseSettings = envy::from_env()?;
    bootstrap(settings).await
}
