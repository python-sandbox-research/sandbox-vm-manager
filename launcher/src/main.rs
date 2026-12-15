#[cfg(target_os = "linux")]
mod guest_channel;
#[cfg(target_os = "linux")]
mod micro_vm;
#[cfg(target_os = "linux")]
mod prepare;

type Error = Box<dyn std::error::Error + Send + Sync>;

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    use crate::micro_vm::MicroVm;
    use std::os::fd::AsFd;
    use std::os::unix::net::UnixStream;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let socket = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned()?);
    socket.set_nonblocking(true)?;
    let mut control = tokio::net::UnixStream::from_std(socket)?;
    let mut version = [0; 4];
    control.read_exact(&mut version).await?;
    let version = std::str::from_utf8(&version)?;
    if !matches!(version, "3.11" | "3.12" | "3.13" | "3.14" | "3.15") {
        return Err("Unsupported runtime".into());
    }
    let mut vm = MicroVm::start(version).await?;
    let result = vm.serve(&mut control).await;
    vm.stop().await?;
    result?;
    control.write_all(b"1").await?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), Error> {
    Err("vm-launcher requires Linux with KVM".into())
}
