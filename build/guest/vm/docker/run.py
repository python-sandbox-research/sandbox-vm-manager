import subprocess
from typing import BinaryIO

from build.guest.vm.constants import ROOT


def run(
    *command: str,
    capture: bool = False,
    stdin: BinaryIO | None = None,
    input_text: str | None = None,
) -> str:
    result = subprocess.run(
        command,
        cwd=ROOT,
        stdin=stdin,
        input=input_text,
        text=True,
        check=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.PIPE if capture else None,
    )
    return result.stdout or ""
