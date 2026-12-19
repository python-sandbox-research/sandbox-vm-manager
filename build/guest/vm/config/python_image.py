from dataclasses import dataclass


@dataclass(frozen=True)
class PythonImage:
    version: str
    image: str
    rootfs_image: str
