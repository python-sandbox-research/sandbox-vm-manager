use crate::Error;
use crate::jailer::{executor_context, jailed_executor};
use crate::micro_vm::{MicroVm, prepare::prepare};
use crate::runtime::RuntimeProfile;
use fctools::vmm::executor::VmmExecutor;
use tokio::net::UnixListener;

pub async fn start_micro_vm(profile: &RuntimeProfile) -> Result<MicroVm, Error> {
    let jail = tempfile::Builder::new()
        .prefix("sandbox-")
        .tempdir_in("/var/tmp")?;
    let context = executor_context();
    let executor = jailed_executor(jail.path())?;

    executor.prepare(context.clone()).await?;
    let root = executor.resolve_effective_path(&context.installation, "/".into());
    prepare(&root, profile).await?;
    let listener = UnixListener::bind(root.join("guest.sock_5000"))?;
    let process = executor.invoke(context, Some("/boot.json".into())).await?;

    Ok(MicroVm {
        process,
        listener,
        jail,
    })
}
