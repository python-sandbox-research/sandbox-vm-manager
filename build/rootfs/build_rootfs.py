from build.guest.vm.docker.run import run
from build.guest.vm.models.guest import Guest
from build.rootfs.fingerprint import fingerprint


def build_rootfs(guest: Guest, push: bool) -> None:
    arguments = {
        "DEBIAN_IMAGE": guest.debian_image,
        "PYTHON_IMAGE": guest.python.image,
        "INPUTS_SHA256": fingerprint(guest),
    }
    command = [
        "docker",
        "buildx",
        "build",
        "--platform",
        f"linux/{guest.arch.platform}",
        "-f",
        "build/rootfs/Dockerfile",
        "--tag",
        guest.python.rootfs_image.replace("{arch}", guest.arch.platform),
    ]
    for name, value in arguments.items():
        command.extend(("--build-arg", f"{name}={value}"))
    run(*command, "--push" if push else "--load", ".")
