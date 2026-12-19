import subprocess
from pathlib import Path

from build.guest.vm.constants import ROOT
from build.guest.vm.docker.run import run
from build.guest.vm.models.artifact import Artifact


def export_artifact(artifact: Artifact, archive: Path) -> None:
    container = run(
        "docker",
        "create",
        "--pull",
        "never",
        "--platform",
        f"linux/{artifact.arch.platform}",
        "--entrypoint",
        "/unused",
        artifact.image_id,
        capture=True,
    ).strip()
    try:
        with archive.open("wb") as stream:
            subprocess.run(
                ["docker", "cp", f"{container}:/artifacts/.", "-"],
                cwd=ROOT,
                stdout=stream,
                check=True,
            )
    finally:
        run("docker", "rm", container, capture=True)
