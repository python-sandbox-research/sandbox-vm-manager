use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::VmmExecutorContext;
use fctools::vmm::installation::VmmInstallation;
use fctools::vmm::ownership::VmmOwnershipModel;
use fctools::vmm::resource::Resource;

// TODO: allocate a unique host UID and GID for each microVM
pub const OWNERSHIP: VmmOwnershipModel = VmmOwnershipModel::Downgraded {
    uid: 30001,
    gid: 30001,
};

pub fn executor_context(
    resources: &[Resource],
) -> VmmExecutorContext<'_, DirectProcessSpawner, TokioRuntime> {
    VmmExecutorContext {
        installation: VmmInstallation::new(
            "/vm/bin/firecracker",
            "/vm/bin/jailer",
            "/vm/bin/snapshot-editor",
        ),
        process_spawner: DirectProcessSpawner,
        runtime: TokioRuntime,
        ownership_model: OWNERSHIP,
        resources,
    }
}
