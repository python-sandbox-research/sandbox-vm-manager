from build.guest.vm.config.config import Config
from build.guest.vm.models.architecture import Architecture
from build.guest.vm.models.guest import Guest
from build.guest.vm.models.python_minor import PythonMinor


def configure_guest(config: Config, minor: PythonMinor, arch: Architecture) -> Guest:
    return Guest(
        minor=minor,
        python=config.python_images[minor],
        arch=arch,
        kernel=config.kernel,
        debian_image=config.debian_image,
    )
