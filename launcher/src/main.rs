#[cfg(target_os = "linux")]
use std::os::{fd::AsFd, unix::net::UnixStream};
#[cfg(target_os = "linux")]
use tokio::io::BufReader;
use vm_launcher::Error;
#[cfg(target_os = "linux")]
use vm_launcher::{
    application::{ports::LaunchControl, use_cases::LaunchMicroVm},
    infrastructure::{
        FileRuntimeProfiles,
        control::{ControlSocket, read_launch_request},
        firecracker::FirecrackerLauncher,
    },
};

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let socket = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned()?);
    socket.set_nonblocking(true)?;
    let mut stream = BufReader::new(tokio::net::UnixStream::from_std(socket)?);
    let launch = LaunchMicroVm {
        profiles: FileRuntimeProfiles,
        launcher: FirecrackerLauncher {
            limits: envy::prefixed("JAILER_").from_env()?,
        },
    };
    let request = read_launch_request(&mut stream).await?;
    let mut control = ControlSocket { stream };
    let outcome = launch.execute(&request, &mut control).await?;
    control.finish(outcome).await
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), Error> {
    Err("vm-launcher requires Linux with KVM".into())
}
