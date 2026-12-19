from collections.abc import Mapping

from build.guest.vm.config.read_setting import read_setting


def read_limit(environment: Mapping[str, str], name: str) -> int:
    value = read_setting(environment, name)
    limit = int(value) if value.isascii() and value.isdecimal() else 0
    if not 0 < limit < 2**64:
        raise ValueError(f"{name} must be a positive 64-bit unsigned integer")
    return limit
