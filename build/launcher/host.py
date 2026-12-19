import platform
import re

from build.guest.vm.docker.run import run


def host() -> tuple[str, ...]:
    context = run("docker", "context", "show", capture=True).strip()
    if match := re.fullmatch(r"colima(?:-([a-zA-Z0-9_-]+))?", context):
        return ("colima", "ssh", "--profile", match.group(1) or "default", "--", "sudo")
    if context == "default" and platform.system() == "Linux":
        return ("sudo",)
    raise RuntimeError("Launcher requires a local Linux systemd host or Colima")
