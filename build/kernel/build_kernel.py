from build.guest.vm.config.config import Config
from build.guest.vm.docker.run import run
from build.guest.vm.models.architecture import Architecture


def build_kernel(config: Config, arch: Architecture, push: bool) -> None:
    arguments = {
        "DEBIAN_IMAGE": config.debian_image,
        "KERNEL_VERSION": config.kernel.version,
        "KERNEL_BASE_URL": config.kernel.base_url,
        "KERNEL_SHA256": config.kernel.checksum(arch),
    }
    command = [
        "docker",
        "buildx",
        "build",
        "--platform",
        f"linux/{arch.platform}",
        "-f",
        "build/kernel/Dockerfile",
        "--tag",
        config.kernel.image.replace("{arch}", arch.platform),
    ]
    for name, value in arguments.items():
        command.extend(("--build-arg", f"{name}={value}"))
    run(*command, "--push" if push else "--load", ".")
