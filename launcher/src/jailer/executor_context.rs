use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::VmmExecutorContext;
use fctools::vmm::installation::VmmInstallation;
use fctools::vmm::ownership::VmmOwnershipModel;

pub fn executor_context() -> VmmExecutorContext<'static, DirectProcessSpawner, TokioRuntime> {
    VmmExecutorContext {
        installation: VmmInstallation::new(
            "/vm/bin/firecracker",
            "/vm/bin/jailer",
            "/vm/bin/snapshot-editor",
        ),
        process_spawner: DirectProcessSpawner,
        runtime: TokioRuntime,
        ownership_model: VmmOwnershipModel::Downgraded {
            uid: 30001,
            gid: 30001,
        },
        resources: &[],
    }
}
