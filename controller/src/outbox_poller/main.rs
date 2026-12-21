mod bootstrap;

use crate::bootstrap::bootstrap;
use vm_controller::error::Error;
use vm_controller::settings::messaging_settings::MessagingSettings;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let settings: MessagingSettings = envy::from_env()?;
    bootstrap(settings).await
}
