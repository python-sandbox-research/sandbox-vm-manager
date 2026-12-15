#!/usr/local/bin/python3 -I
import os
import subprocess
import sys
from pathlib import Path
from typing import Final

BUSYBOX: Final = "/bin/busybox"


def main() -> None:
    try:
        for filesystem, target in (("proc", "/proc"), ("sysfs", "/sys")):
            subprocess.run(
                [BUSYBOX, "mount", "-t", filesystem, filesystem, target], check=True
            )

        mounts = Path("/proc/mounts").read_text().splitlines()
        if not any(line.split()[1:3] == ["/dev", "devtmpfs"] for line in mounts):
            subprocess.run(
                [BUSYBOX, "mount", "-t", "devtmpfs", "devtmpfs", "/dev"], check=True
            )

        for target, options in (
            ("/tmp", "size=32m,mode=1777"),
            ("/run", "size=4m,mode=0755"),
        ):
            subprocess.run(
                [BUSYBOX, "mount", "-t", "tmpfs", "-o", options, "tmpfs", target],
                check=True,
            )
        run_job = "sandbox.run=1" in Path("/proc/cmdline").read_text().split()
        program = ["-m", "runner.main"] if run_job else ["/opt/sandbox/check/main.py"]
        subprocess.run([sys.executable, "-I", *program], check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        print("PYTHON_SANDBOX_FAILED", flush=True)
        print(error, file=sys.stderr, flush=True)
    finally:
        os.execv(BUSYBOX, [BUSYBOX, "reboot", "-f"])


if __name__ == "__main__":
    main()
