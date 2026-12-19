from dataclasses import dataclass
from pathlib import PurePosixPath

from build.guest.vm.models.architecture import Architecture


@dataclass(frozen=True)
class Artifact:
    image_id: str
    arch: Architecture

    @property
    def directory(self) -> PurePosixPath:
        return (
            PurePosixPath("/vm/artifacts")
            / self.arch.platform
            / self.image_id.removeprefix("sha256:")
        )
