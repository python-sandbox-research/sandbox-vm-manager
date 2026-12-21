use vm_controller::error::Error;
use vm_controller::executions::application::use_cases::execution_controller::ExecutionController;
use vm_controller::executions::infrastructure::db::connect::connect_journal;
use vm_controller::executions::infrastructure::executor::poller::run_executor;
use vm_controller::executions::infrastructure::vm::micro_vm_executor::MicroVmExecutor;
use vm_controller::retry::retry;
use vm_controller::settings::database_settings::DatabaseSettings;

pub async fn bootstrap(settings: DatabaseSettings) -> Result<(), Error> {
    let controller = ExecutionController {
        store: connect_journal(&settings.vm_database_url).await?,
        executor: MicroVmExecutor,
    };
    retry(async |stop| run_executor(&controller, stop).await).await
}
