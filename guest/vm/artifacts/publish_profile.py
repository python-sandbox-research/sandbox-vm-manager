from guest.vm.docker.run import run
from guest.vm.models.artifact import Artifact
from guest.vm.models.python_minor import PythonMinor


def publish_profile(
    container: str, version: PythonMinor, kernel: Artifact, rootfs: Artifact
) -> None:
    execute = ("docker", "exec", container)
    profiles = f"/vm/profiles/{kernel.arch.value}"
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
