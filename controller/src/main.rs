use vm_controller::execution::controller::ExecutionController;
use vm_controller::{Error, execution::journal::Journal, messaging::broker::Broker};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let journal = Journal::open("/state/attempts.db")?;
    Broker::connect(envy::from_env()?)
        .await?
        .run(ExecutionController { journal })
        .await
}
