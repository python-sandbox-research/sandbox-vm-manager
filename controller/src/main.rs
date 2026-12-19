use vm_controller::Error;
use vm_controller::application::use_cases::ExecutionController;
use vm_controller::infrastructure::db::open_journal;
use vm_controller::infrastructure::messaging::{broker::connect, consume};
use vm_controller::infrastructure::vm::MicroVmExecutor;
use vm_controller::settings::DatabaseSettings;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let database: DatabaseSettings = envy::from_env()?;
    let store = open_journal(&database.vm_database_url).await?;
    let broker = connect(envy::from_env()?).await?;
    let controller = ExecutionController {
        store,
        executor: MicroVmExecutor,
    };
    consume(&broker, controller).await
}
