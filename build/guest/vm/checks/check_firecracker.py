import subprocess

from build.guest.vm.config.config import Config
from build.guest.vm.constants import FIRECRACKER
from build.guest.vm.docker.run import run


def check_firecracker(config: Config) -> None:
    image = config.firecracker_image
    try:
        run("docker", "image", "inspect", image, capture=True)
    except subprocess.CalledProcessError as error:
        raise ValueError(
            f"Image {image} is unavailable. Run make build or docker compose pull firecracker."
        ) from error
    output = run(*FIRECRACKER, "firecracker", "--version", capture=True)
    expected = f"Firecracker v{config.firecracker_version}"
    if expected not in output.splitlines():
        raise ValueError(f"Expected {expected} in {image}:\n{output}")
