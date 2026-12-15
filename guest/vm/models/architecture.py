from enum import Enum
from typing import Literal, assert_never


class Architecture(Enum):
    AARCH64 = "aarch64"
    X86_64 = "x86_64"

    @property
    def platform(self) -> Literal["arm64", "amd64"]:
        match self:
            case Architecture.AARCH64:
                return "arm64"
            case Architecture.X86_64:
                return "amd64"
            case _:
                assert_never(self)
