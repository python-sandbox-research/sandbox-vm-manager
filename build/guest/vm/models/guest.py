from dataclasses import dataclass

from build.guest.vm.config.kernel_config import KernelConfig
from build.guest.vm.config.python_image import PythonImage
from build.guest.vm.models.architecture import Architecture
from build.guest.vm.models.python_minor import PythonMinor


@dataclass(frozen=True)
class Guest:
    minor: PythonMinor
    python: PythonImage
    arch: Architecture
    kernel: KernelConfig
    debian_image: str
