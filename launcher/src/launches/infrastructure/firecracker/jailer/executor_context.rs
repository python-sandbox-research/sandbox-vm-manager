use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::VmmExecutorContext;
use fctools::vmm::installation::VmmInstallation;
use fctools::vmm::ownership::VmmOwnershipModel;
use fctools::vmm::resource::Resource;

// after setting up the jail, the jailer drops its privileges
// before starting Firecracker
// TODO: allocate a unique host UID and GID for each microVM
pub const OWNERSHIP: VmmOwnershipModel = VmmOwnershipModel::Downgraded {
    uid: 30001,
    gid: 30001,
};

pub fn executor_context(
    resources: &[Resource],
) -> VmmExecutorContext<'_, DirectProcessSpawner, TokioRuntime> {
    // setup the microvm
    VmmExecutorContext {
        installation: VmmInstallation::new(
            // path to fc
            "/vm/bin/firecracker",
            // path to jailer
            "/vm/bin/jailer",
            // path to snapshot editor
            "/vm/bin/snapshot-editor",
        ),
        process_spawner: DirectProcessSpawner,
        runtime: TokioRuntime,
        ownership_model: OWNERSHIP,
        resources,
    }
}
