import json
import socket
import sys
from pathlib import Path

from runner.execute import execute


def main() -> None:
    with socket.socket(socket.AF_VSOCK, socket.SOCK_STREAM) as channel:
        channel.settimeout(10)
        channel.connect((socket.VMADDR_CID_HOST, 5000))
        with channel.makefile("rb") as reader:
            request = json.loads(reader.readline(256 * 1024))
        version = f"{sys.version_info.major}.{sys.version_info.minor}"
        if request["language"] != "python" or request["version"] != version:
            raise ValueError("Guest runtime mismatch")
        script = Path("/run/main.py")
        script.write_text(request["code"], encoding="utf-8")
        script.chmod(0o444)

        response = execute(script)
        channel.sendall(json.dumps(response, ensure_ascii=False).encode() + b"\n")
        channel.recv(1)


if __name__ == "__main__":
    main()
