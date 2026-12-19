import argparse
from typing import Literal

from build.guest.vm.models.architecture import Architecture
from build.guest.vm.models.python_minor import PythonMinor


class Options(argparse.Namespace):
    version: PythonMinor | Literal["all"]
    architecture: Architecture | None
    push: bool
