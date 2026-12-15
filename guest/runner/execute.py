import os
import resource
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryFile
from typing import Final

OUTPUT_LIMIT: Final = 64 * 1024
TIMEOUT: Final = 5


def execute(script: Path) -> dict[str, str | int]:
    with TemporaryFile(dir="/run") as out, TemporaryFile(dir="/run") as err:
        for kind, limit in (
            (resource.RLIMIT_CORE, 0),
            (resource.RLIMIT_FSIZE, OUTPUT_LIMIT + 1),
            (resource.RLIMIT_NPROC, 32),
            (resource.RLIMIT_NOFILE, 64),
            (resource.RLIMIT_AS, 128 * 1024 * 1024),
        ):
            resource.setrlimit(kind, (limit, limit))
        with subprocess.Popen(
            [sys.executable, "-I", "-B", "-u", str(script)],
            cwd="/tmp",
            env={
                "PATH": "/usr/local/bin:/usr/bin:/bin",
                "HOME": "/tmp",
                "LANG": "C.UTF-8",
            },
            stdin=subprocess.DEVNULL,
            stdout=out,
            stderr=err,
            user=65534,
            group=65534,
            extra_groups=[],
            start_new_session=True,
        ) as child:
            try:
                exit_code = child.wait(timeout=TIMEOUT)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
                exit_code = 124
                timeout = True
            else:
                timeout = False
        stdout = os.pread(out.fileno(), OUTPUT_LIMIT + 1, 0)
        stderr = os.pread(err.fileno(), OUTPUT_LIMIT + 1, 0)
    if timeout:
        stderr = b"Execution timed out\n"
    elif max(len(stdout), len(stderr)) > OUTPUT_LIMIT:
        stderr = b"Output limit exceeded\n"
        exit_code = 125
    return {
        "stdout": stdout[:OUTPUT_LIMIT]
        .decode("utf-8", "replace")
        .replace("\0", "\ufffd"),
        "stderr": stderr.decode("utf-8", "replace").replace("\0", "\ufffd"),
        "exit_code": exit_code,
    }
