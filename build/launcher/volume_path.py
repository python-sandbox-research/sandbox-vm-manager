import re

from build.guest.vm.docker.run import run


def volume_path(name: str) -> str:
    path = run(
        "docker", "volume", "inspect", "--format", "{{.Mountpoint}}", name, capture=True
    ).strip()
    if not re.fullmatch(
        r"/[a-zA-Z0-9_./-]+/volumes/[a-zA-Z0-9_.-]+/_data", path
    ) or ".." in path.split("/"):
        raise ValueError(f"Expected a local Docker volume for {name}")
    return path
