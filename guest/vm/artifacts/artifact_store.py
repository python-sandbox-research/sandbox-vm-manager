from collections.abc import Iterator
from contextlib import contextmanager

from guest.vm.config.config import Config
from guest.vm.docker.ensure_image import ensure_image
from guest.vm.docker.run import run
from guest.vm.models.architecture import Architecture


@contextmanager
def artifact_store(config: Config, host: Architecture) -> Iterator[str]:
    image_id = ensure_image(config.debian_image, host, pull=True)
    container = run(
        "docker",
        "run",
        "--pull",
        "never",
        "--detach",
        "--rm",
        "--network",
        "none",
        "--platform",
        f"linux/{host.platform}",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges:true",
        "--mount",
        f"type=volume,source={config.vm_data_volume},target=/vm",
        image_id,
        "sleep",
        "infinity",
        capture=True,
    ).strip()
    try:
        yield container
    finally:
        run("docker", "rm", "--force", container, capture=True)
