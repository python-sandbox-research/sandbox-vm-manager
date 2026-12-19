import hashlib
import json

from build.guest.vm.constants import ROOT
from build.guest.vm.models.guest import Guest

GUEST_SOURCES = (
    "build/rootfs/Dockerfile",
    "build/guest/init/main.py",
    "build/guest/check/main.py",
    "build/guest/runner/main.py",
    "build/guest/runner/execute.py",
)


def fingerprint(guest: Guest) -> str:
    inputs = {
        "architecture": guest.arch.value,
        "python_version": guest.python.version,
        "sources": {
            name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
            for name in GUEST_SOURCES
        },
    }
    return hashlib.sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()
