from pathlib import Path
from typing import Final

from build.guest.vm.models.python_minor import PythonMinor

ROOT: Final = Path(__file__).resolve().parents[3]
COMPOSE: Final = ("docker", "compose")
FIRECRACKER: Final = (
    *COMPOSE,
    "run",
    "--pull",
    "never",
    "--rm",
    "--no-deps",
    "-T",
    "firecracker",
)
PYTHON_VERSIONS: Final[tuple[PythonMinor, ...]] = (
    "3.11",
    "3.12",
    "3.13",
    "3.14",
    "3.15",
)
