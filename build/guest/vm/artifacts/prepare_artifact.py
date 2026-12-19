import subprocess
from pathlib import Path, PurePosixPath
from tempfile import TemporaryDirectory
from typing import Literal

from build.guest.vm.artifacts.export_artifact import export_artifact
from build.guest.vm.docker.run import run
from build.guest.vm.models.artifact import Artifact


def prepare_artifact(
    artifact: Artifact, payload: Literal["vmlinux", "rootfs.ext4"], container: str
) -> None:
    execute = ("docker", "exec", container)
    try:
        run(*execute, "test", "-f", str(artifact.directory / ".ready"), capture=True)
        print(f"Cached {payload}: {artifact.image_id}")
        return
    except subprocess.CalledProcessError as error:
        if error.returncode != 1:
            raise

    with TemporaryDirectory(prefix="python-sandbox-artifact-") as temporary:
        archive = Path(temporary) / "artifact.tar"
        export_artifact(artifact, archive)
        stage = PurePosixPath(
            run(*execute, "mktemp", "-d", "/vm/.incoming.XXXXXX", capture=True).strip()
        )
        try:
            with archive.open("rb") as stream:
                run(
                    "docker",
                    "exec",
                    "-i",
                    container,
                    "tar",
                    "--no-same-owner",
                    "-xf",
                    "-",
                    "-C",
                    str(stage),
                    stdin=stream,
                )
            run(
                "docker",
                "exec",
                "--workdir",
                str(stage),
                container,
                "sha256sum",
                "-c",
                "SHA256SUMS",
            )
            run(*execute, "test", "-s", str(stage / payload))
            run(*execute, "touch", str(stage / ".ready"))
            run(*execute, "mkdir", "-p", str(artifact.directory.parent))
            run(*execute, "mv", "-T", str(stage), str(artifact.directory))
        finally:
            run(*execute, "rm", "-rf", str(stage))
