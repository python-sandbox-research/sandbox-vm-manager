from dataclasses import dataclass
from typing import assert_never

from build.guest.vm.models.architecture import Architecture


@dataclass(frozen=True)
class KernelConfig:
    version: str
    image: str
    base_url: str
    sha256_arm64: str
    sha256_amd64: str

    def checksum(self, arch: Architecture) -> str:
        match arch:
            case Architecture.AARCH64:
                return self.sha256_arm64
            case Architecture.X86_64:
                return self.sha256_amd64
            case _:
                assert_never(arch)
