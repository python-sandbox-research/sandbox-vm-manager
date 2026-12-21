use std::os::{fd::AsFd, unix::net::UnixStream};
use tokio::io::BufReader;
use vm_launcher::error::Error;
use vm_launcher::launches::application::use_cases::launch_micro_vm::LaunchMicroVm;
use vm_launcher::launches::infrastructure::firecracker::firecracker_launcher::FirecrackerLauncher;
use vm_launcher::launches::infrastructure::profiles::file_runtime_profiles::FileRuntimeProfiles;
use vm_launcher::launches::presentation::control::control_socket::ControlSocket;
use vm_launcher::settings::jailer_limits::JailerLimits;

pub async fn bootstrap(limits: JailerLimits) -> Result<(), Error> {
    // systemd passes one accepted control connection on standard input.
    let socket = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned()?);
    socket.set_nonblocking(true)?;
    let mut control = ControlSocket {
        stream: BufReader::new(tokio::net::UnixStream::from_std(socket)?),
    };
    let launch = LaunchMicroVm {
        profiles: FileRuntimeProfiles,
        launcher: FirecrackerLauncher { limits },
    };
    control.run(&launch).await
}
