import subprocess

from build.guest.vm.constants import FIRECRACKER
from build.guest.vm.docker.run import run
from build.guest.vm.models.artifact import Artifact
from build.guest.vm.models.boot_config import BootConfig
from build.guest.vm.models.guest import Guest
from build.rootfs.fingerprint import fingerprint


def check_guest(guest: Guest, kernel: Artifact, rootfs: Artifact) -> None:
    rebuild = f"python3 -m build.images {guest.minor} {guest.arch.value}, then make up"
    try:
        saved = run(
            *FIRECRACKER, "cat", str(rootfs.directory / "inputs.sha256"), capture=True
        ).strip()
    except subprocess.CalledProcessError as error:
        raise ValueError(
            f"Guest artifacts are missing or outdated. Run: {rebuild}"
        ) from error
    if saved != fingerprint(guest):
        raise ValueError(
            f"Guest sources or build settings have changed. Run: {rebuild}"
        )
    output = run(
        *FIRECRACKER,
        "timeout",
        "--signal=KILL",
        "30s",
        "firecracker",
        "--no-api",
        "--config-file",
        "/dev/stdin",
        capture=True,
        input_text=BootConfig(
            kernel.directory / "vmlinux", rootfs.directory / "rootfs.ext4"
        ).as_json(),
    )
    expected = f"PYTHON_SANDBOX_OK python={guest.python.version} arch={guest.arch.value} result=42"
    if expected not in output.splitlines():
        raise ValueError(f"Guest boot check failed:\n{output}")
    print(expected)
