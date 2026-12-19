from build.guest.vm.models.architecture import Architecture


def parse_architecture(value: str) -> Architecture:
    aliases = {"arm64": "aarch64", "amd64": "x86_64"}
    return Architecture(aliases.get(value, value))
