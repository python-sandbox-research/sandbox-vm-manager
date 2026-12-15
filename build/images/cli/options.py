import argparse
from typing import Literal

from guest.vm.models.architecture import Architecture
from guest.vm.models.python_minor import PythonMinor


class Options(argparse.Namespace):
    version: PythonMinor | Literal["all"]
    architecture: Architecture | None
    push: bool
