from build.guest.vm.config.config import Config
from build.guest.vm.config.kernel_config import KernelConfig
from build.guest.vm.config.python_image import PythonImage
from build.guest.vm.config.read_limit import read_limit
from build.guest.vm.config.read_setting import read_setting
from build.guest.vm.constants import COMPOSE, PYTHON_VERSIONS
from build.guest.vm.docker.run import run


def load_config() -> Config:
    output = run(*COMPOSE, "config", "--environment", capture=True)
    environment = dict(
        line.split("=", 1) for line in output.splitlines() if "=" in line
    )
    return Config(
        debian_image=read_setting(environment, "DEBIAN_IMAGE"),
        firecracker_image=read_setting(environment, "FIRECRACKER_IMAGE"),
        firecracker_version=read_setting(environment, "FIRECRACKER_VERSION"),
        vm_data_volume=read_setting(environment, "VM_DATA_VOLUME"),
        jailer_max_fds=read_limit(environment, "JAILER_MAX_FDS"),
        jailer_max_file_size_bytes=read_limit(
            environment, "JAILER_MAX_FILE_SIZE_BYTES"
        ),
        kernel=KernelConfig(
            version=read_setting(environment, "KERNEL_VERSION"),
            image=read_setting(environment, "KERNEL_IMAGE"),
            base_url=read_setting(environment, "KERNEL_BASE_URL"),
            sha256_arm64=read_setting(environment, "KERNEL_SHA256_ARM64"),
            sha256_amd64=read_setting(environment, "KERNEL_SHA256_AMD64"),
        ),
        python_images={
            minor: PythonImage(
                version=read_setting(
                    environment, f"PYTHON_{minor.replace('.', '')}_VERSION"
                ),
                image=read_setting(
                    environment, f"PYTHON_{minor.replace('.', '')}_IMAGE"
                ),
                rootfs_image=read_setting(
                    environment, f"PYTHON_{minor.replace('.', '')}_ROOTFS_IMAGE"
                ),
            )
            for minor in PYTHON_VERSIONS
        },
    )
