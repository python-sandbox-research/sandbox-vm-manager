import json
from dataclasses import dataclass
from pathlib import PurePosixPath


@dataclass(frozen=True)
class BootConfig:
    kernel: PurePosixPath
    rootfs: PurePosixPath
    vcpu_count: int = 1
    mem_size_mib: int = 256

    def as_json(self) -> str:
        return json.dumps(
            {
                "boot-source": {
                    "kernel_image_path": str(self.kernel),
                    "boot_args": "console=ttyS0 reboot=k panic=1 pci=off root=/dev/vda ro init=/sbin/init loglevel=3",
                },
                "drives": [
                    {
                        "drive_id": "rootfs",
                        "path_on_host": str(self.rootfs),
                        "is_root_device": True,
                        "is_read_only": True,
                    }
                ],
                "machine-config": {
                    "vcpu_count": self.vcpu_count,
                    "mem_size_mib": self.mem_size_mib,
                },
            }
        )
