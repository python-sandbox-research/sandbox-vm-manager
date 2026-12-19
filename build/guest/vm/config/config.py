from collections.abc import Mapping
from dataclasses import dataclass

from build.guest.vm.config.kernel_config import KernelConfig
from build.guest.vm.config.python_image import PythonImage
from build.guest.vm.models.python_minor import PythonMinor


@dataclass(frozen=True)
class Config:
    debian_image: str
    firecracker_image: str
    firecracker_version: str
    vm_data_volume: str
    jailer_max_fds: int
    jailer_max_file_size_bytes: int
    kernel: KernelConfig
    python_images: Mapping[PythonMinor, PythonImage]
