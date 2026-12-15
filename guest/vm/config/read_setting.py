from collections.abc import Mapping


def read_setting(environment: Mapping[str, str], name: str) -> str:
    value = environment.get(name)
    if not value:
        raise ValueError(f"Missing or empty Compose setting: {name}")
    return value
