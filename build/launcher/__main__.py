import argparse

from build.guest.vm.docker.run import run
from build.launcher.host import host
from build.launcher.install import install

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("start", "stop"))
    admin = host()
    if parser.parse_args().action == "start":
        install(admin)
    else:
        run(*admin, "systemctl", "stop", "sandbox-vm.socket")
