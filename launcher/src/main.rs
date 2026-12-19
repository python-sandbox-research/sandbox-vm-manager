#[cfg(target_os = "linux")]
use std::os::{fd::AsFd, unix::net::UnixStream};
use vm_launcher::Error;
#[cfg(target_os = "linux")]
use vm_launcher::launch;

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let socket = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned()?);
    socket.set_nonblocking(true)?;
    launch(tokio::net::UnixStream::from_std(socket)?).await
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), Error> {
    Err("vm-launcher requires Linux with KVM".into())
}
