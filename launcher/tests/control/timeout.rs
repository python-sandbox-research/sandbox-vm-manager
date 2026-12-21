use std::io::ErrorKind;
use tokio::io::{AsyncWriteExt, BufReader, duplex};
use tokio::time::{Duration, timeout};
use vm_launcher::launches::presentation::control::read_launch_request::read_launch_request;

#[tokio::test]
async fn times_out_when_the_controller_leaves_a_request_unfinished() {
    let (mut controller, launcher) = duplex(64);
    controller.write_all(b"{").await.unwrap();
    let mut input = BufReader::new(launcher);
    let result = timeout(Duration::from_secs(4), read_launch_request(&mut input))
        .await
        .unwrap();
    assert!(matches!(result, Err(error) if error.kind() == ErrorKind::TimedOut));
}
