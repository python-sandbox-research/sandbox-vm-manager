import errno
import math
import platform
import socket
import sqlite3
import ssl
from pathlib import Path


def main() -> None:
    assert math.sqrt(144) == 12
    assert ssl.create_default_context().cert_store_stats()["x509_ca"] > 0
    with sqlite3.connect(":memory:") as database:
        assert database.execute("select 6 * 7").fetchone()[0] == 42
    with socket.socket(socket.AF_VSOCK, socket.SOCK_STREAM):
        pass
    assert Path("/dev/fuse").is_char_device()
    try:
        Path("/rootfs-must-be-read-only").write_text("unexpected")
    except OSError as error:
        assert error.errno == errno.EROFS
    else:
        raise RuntimeError("rootfs is writable")
    print(
        f"PYTHON_SANDBOX_OK python={platform.python_version()} "
        f"arch={platform.machine()} result=42",
        flush=True,
    )


if __name__ == "__main__":
    main()
