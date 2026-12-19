import argparse

from build.guest.vm.cli.parse_architecture import parse_architecture
from build.guest.vm.config.configure_guest import configure_guest
from build.guest.vm.config.load_config import load_config
from build.guest.vm.constants import PYTHON_VERSIONS
from build.guest.vm.docker.run import run
from build.images.cli.options import Options
from build.kernel.build_kernel import build_kernel
from build.rootfs.build_rootfs import build_rootfs


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="python3 -m build.images",
        description="Build independent kernel and rootfs OCI images.",
    )
    parser.add_argument(
        "version", nargs="?", default="all", choices=(*PYTHON_VERSIONS, "all")
    )
    parser.add_argument(
        "architecture", nargs="?", type=parse_architecture, metavar="aarch64|x86_64"
    )
    parser.add_argument(
        "--push",
        action="store_true",
        help="Publish to the configured registry instead of loading locally.",
    )
    options = parser.parse_args(namespace=Options())
    config = load_config()
    arch = options.architecture or parse_architecture(
        run("docker", "info", "--format", "{{.Architecture}}", capture=True).strip()
    )
    build_kernel(config, arch, options.push)
    versions = PYTHON_VERSIONS if options.version == "all" else (options.version,)
    for minor in versions:
        build_rootfs(configure_guest(config, minor, arch), options.push)
