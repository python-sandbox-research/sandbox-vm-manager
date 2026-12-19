from pathlib import Path

from build.guest.vm.checks.check_firecracker import check_firecracker
from build.guest.vm.config.load_config import load_config
from build.guest.vm.docker.run import run
from build.launcher.volume_path import volume_path


def install(admin: tuple[str, ...]) -> None:
    config = load_config()
    check_firecracker(config)
    data = config.vm_data_volume
    channel = f"{data}-launcher"
    run(*admin, "test", "-c", "/dev/kvm")
    run("docker", "volume", "create", channel)
    run(
        "docker",
        "run",
        "--rm",
        "--network",
        "none",
        "--pull",
        "never",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges:true",
        "--volume",
        f"{data}:/vm",
        config.firecracker_image,
        "install",
        "-m",
        "755",
        "/usr/local/bin/firecracker",
        "/usr/local/bin/jailer",
        "/vm/bin/",
    )
    settings = {
        "@VM_DIR@": volume_path(data),
        "@SOCKET_DIR@": volume_path(channel),
        "@JAILER_MAX_FDS@": str(config.jailer_max_fds),
        "@JAILER_MAX_FILE_SIZE_BYTES@": str(config.jailer_max_file_size_bytes),
    }
    for unit in ("sandbox-vm@.service", "sandbox-vm.socket"):
        text = Path(__file__).with_name(unit).read_text()
        for key, value in settings.items():
            text = text.replace(key, value)
        run(*admin, "tee", f"/run/systemd/system/{unit}", input_text=text, capture=True)
    run(*admin, "systemctl", "daemon-reload")
    run(*admin, "systemctl", "restart", "sandbox-vm.socket")
