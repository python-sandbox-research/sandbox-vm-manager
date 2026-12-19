import argparse

from build.guest.vm.artifacts.artifact_store import artifact_store
from build.guest.vm.artifacts.prepare_artifact import prepare_artifact
from build.guest.vm.artifacts.publish_profile import publish_profile
from build.guest.vm.artifacts.resolve_artifact import resolve_artifact
from build.guest.vm.checks.check_firecracker import check_firecracker
from build.guest.vm.checks.check_guest import check_guest
from build.guest.vm.cli.options import Options
from build.guest.vm.cli.parse_architecture import parse_architecture
from build.guest.vm.config.configure_guest import configure_guest
from build.guest.vm.config.load_config import load_config
from build.guest.vm.constants import PYTHON_VERSIONS
from build.guest.vm.docker.run import run


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="python3 -m build.guest.vm",
        description="Prepare published OCI artifacts and check Python microVM boot.",
    )
    parser.add_argument("action", choices=("prepare", "check"))
    parser.add_argument(
        "version", nargs="?", default="all", choices=(*PYTHON_VERSIONS, "all")
    )
    parser.add_argument(
        "architecture", nargs="?", type=parse_architecture, metavar="aarch64|x86_64"
    )
    options = parser.parse_args(namespace=Options())

    config = load_config()
    host = parse_architecture(
        run("docker", "info", "--format", "{{.Architecture}}", capture=True).strip()
    )
    arch = options.architecture or host
    if options.action == "check":
        if arch is not host:
            raise ValueError(
                f"Boot requires a {arch.value} KVM host; Docker host is {host.value}"
            )
        check_firecracker(config)
    versions = PYTHON_VERSIONS if options.version == "all" else (options.version,)
    kernel = resolve_artifact(
        config.kernel.image, arch, pull=options.action == "prepare"
    )
    if options.action == "prepare":
        with artifact_store(config, host) as container:
            prepare_artifact(kernel, "vmlinux", container)
            for minor in versions:
                rootfs = resolve_artifact(
                    config.python_images[minor].rootfs_image, arch, pull=True
                )
                prepare_artifact(rootfs, "rootfs.ext4", container)
                publish_profile(container, "python", minor, kernel, rootfs)
        return
    for minor in versions:
        guest = configure_guest(config, minor, arch)
        rootfs = resolve_artifact(guest.python.rootfs_image, arch)
        check_guest(guest, kernel, rootfs)
