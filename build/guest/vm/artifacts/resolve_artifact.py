from build.guest.vm.docker.ensure_image import ensure_image
from build.guest.vm.models.architecture import Architecture
from build.guest.vm.models.artifact import Artifact


def resolve_artifact(
    reference: str, arch: Architecture, *, pull: bool = False
) -> Artifact:
    return Artifact(ensure_image(reference, arch, pull=pull), arch)
