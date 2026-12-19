import re
import subprocess

from build.guest.vm.docker.run import run
from build.guest.vm.models.architecture import Architecture


def ensure_image(reference: str, arch: Architecture, *, pull: bool = False) -> str:
    reference = reference.replace("{arch}", arch.platform)
    inspect = (
        "docker",
        "image",
        "inspect",
        "--platform",
        f"linux/{arch.platform}",
        "--format",
        "{{.Id}}",
        reference,
    )
    try:
        run(*inspect, capture=True)
    except subprocess.CalledProcessError as error:
        if not pull:
            raise ValueError(
                f"Ready image {reference} is unavailable for {arch.platform}. Run make build or make up with registry references configured."
            ) from error
        run("docker", "pull", "--platform", f"linux/{arch.platform}", reference)
        run(*inspect, capture=True)
    image_id = run(
        "docker", "image", "inspect", "--format", "{{.Id}}", reference, capture=True
    ).strip()
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", image_id):
        raise ValueError(f"Invalid image ID returned for {reference}: {image_id!r}")
    return image_id
