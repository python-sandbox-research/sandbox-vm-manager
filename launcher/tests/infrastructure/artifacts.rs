#![cfg(target_os = "linux")]

use vm_launcher::launches::application::ports::vm_launcher::VmLauncher;
use vm_launcher::launches::domain::runtime::runtime_profile::RuntimeProfile;
use vm_launcher::launches::infrastructure::firecracker::firecracker_launcher::FirecrackerLauncher;
use vm_launcher::settings::jailer_limits::JailerLimits;

#[tokio::test]
async fn rejects_unexpected_artifact_paths_before_starting_firecracker() {
    let launcher = FirecrackerLauncher {
        limits: JailerLimits {
            max_fds: 128.try_into().unwrap(),
            max_file_size_bytes: 1048576.try_into().unwrap(),
        },
    };
    for kernel in ["/tmp/vmlinux", "/vm/artifacts/runtime/rootfs.ext4"] {
        let profile = RuntimeProfile {
            kernel: kernel.into(),
            rootfs: "/vm/artifacts/runtime/rootfs.ext4".into(),
        };
        let error = launcher
            .start(&profile)
            .await
            .err()
            .expect("Invalid kernel accepted");
        assert_eq!(error.to_string(), "Invalid artifact path");
    }
}
