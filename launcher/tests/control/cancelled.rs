use std::future::pending;
use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::timeout;
use vm_launcher::error::Error;
use vm_launcher::launches::application::ports::launch_control::LaunchControl;
use vm_launcher::launches::presentation::control::control_socket::ControlSocket;

#[tokio::test]
async fn controller_disconnect_cancels_waiting_for_the_guest() -> Result<(), Error> {
    let (launcher, mut controller) = UnixStream::pair()?;
    let mut control = ControlSocket {
        stream: BufReader::new(launcher),
    };
    controller.shutdown().await?;
    let result = timeout(Duration::from_secs(1), control.serve(pending())).await?;
    assert_eq!(result.unwrap_err().to_string(), "Launch cancelled");
    Ok(())
}
