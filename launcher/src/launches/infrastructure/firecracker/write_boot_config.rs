use crate::error::Error;
use fctools::vmm::resource::Resource;
use std::path::Path;
use tokio::fs;

pub async fn write_boot_config(root: &Path, [kernel, rootfs]: &[Resource; 2]) -> Result<(), Error> {
    let kernel = kernel.get_virtual_path().ok_or("Kernel not initialized")?;
    let rootfs = rootfs.get_virtual_path().ok_or("Rootfs not initialized")?;
    let config = serde_json::json!({
        "boot-source": {
            "kernel_image_path": kernel,
            "boot_args": "reboot=k panic=1 pci=off root=/dev/vda ro init=/sbin/init quiet sandbox.run=1"
        },
        "drives": [{
            "drive_id": "rootfs",
            "path_on_host": rootfs,
            "is_root_device": true,
            "is_read_only": true
        }],
        "machine-config": {"vcpu_count": 1, "mem_size_mib": 256},
        "vsock": {"guest_cid": 3, "uds_path": "/guest.sock"}
    });
    fs::write(root.join("boot.json"), serde_json::to_vec(&config)?).await?;
    Ok(())
}
