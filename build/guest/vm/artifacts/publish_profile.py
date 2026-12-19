import re

from build.guest.vm.docker.run import run
from build.guest.vm.models.artifact import Artifact


def publish_profile(
    container: str, language: str, version: str, kernel: Artifact, rootfs: Artifact
) -> None:
    for field in (language, version):
        if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.+-]{0,254}", field):
            raise ValueError("Invalid runtime identifier")
    if kernel.arch != rootfs.arch:
        raise ValueError("Kernel and rootfs architectures must match")
    execute = ("docker", "exec", container)
    profiles = f"/vm/profiles/{kernel.arch.value}/{language}"
    run(*execute, "mkdir", "-p", profiles)
    stage = run(
        *execute, "mktemp", f"{profiles}/.incoming.XXXXXX", capture=True
    ).strip()
    try:
        run(
            "docker",
            "exec",
            "-i",
            container,
            "tee",
            stage,
            input_text=f"{kernel.directory}/vmlinux\n{rootfs.directory}/rootfs.ext4\n",
            capture=True,
        )
        run(*execute, "mv", "-T", stage, f"{profiles}/{version}")
    finally:
        run(*execute, "rm", "-f", stage)
