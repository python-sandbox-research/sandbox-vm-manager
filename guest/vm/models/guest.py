from dataclasses import dataclass

from guest.vm.config.kernel_config import KernelConfig
from guest.vm.config.python_image import PythonImage
from guest.vm.models.architecture import Architecture
from guest.vm.models.python_minor import PythonMinor


@dataclass(frozen=True)
class Guest:
    minor: PythonMinor
    python: PythonImage
    arch: Architecture
    kernel: KernelConfig
    debian_image: str
