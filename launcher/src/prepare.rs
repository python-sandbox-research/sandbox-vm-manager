use crate::Error;
use std::path::Path;
use tokio::fs;

pub async fn prepare(root: &Path, version: &str) -> Result<(), Error> {
    let path = format!("/vm/profiles/{}/{version}", std::env::consts::ARCH);
    let profile = fs::read_to_string(path).await?;
    let mut paths = profile.lines();
    for file in ["vmlinux", "rootfs.ext4"] {
        let path = Path::new(paths.next().ok_or("Incomplete VM profile")?);
        if !path.starts_with("/vm/artifacts")
            || path.file_name() != Some(file.as_ref())
            || fs::canonicalize(path).await? != path
        {
            return Err("Invalid artifact path".into());
        }
        fs::copy(path, root.join(file)).await?;
    }
    let config = serde_json::json!({
        "boot-source": {
            "kernel_image_path": "/vmlinux",
            "boot_args": "reboot=k panic=1 pci=off root=/dev/vda ro init=/sbin/init quiet sandbox.run=1"
        },
        "drives": [{
            "drive_id": "rootfs",
            "path_on_host": "/rootfs.ext4",
            "is_root_device": true,
            "is_read_only": true
        }],
        "machine-config": {"vcpu_count": 1, "mem_size_mib": 256},
        "vsock": {"guest_cid": 3, "uds_path": "/guest.sock"}
    });
    fs::write(root.join("boot.json"), serde_json::to_vec(&config)?).await?;
    Ok(())
}
