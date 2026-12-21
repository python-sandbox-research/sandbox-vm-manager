use std::io::{BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn accepts_a_single_request_on_stdin_without_a_controller_or_broker() {
    let (mut client, socket) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vm-launcher"))
        .env_clear()
        .env("JAILER_MAX_FDS", "128")
        .env("JAILER_MAX_FILE_SIZE_BYTES", "1048576")
        .stdin(Stdio::from(OwnedFd::from(socket)))
        .spawn()
        .unwrap();
    writeln!(client, r#"{{"language":"uninstalled","version":"0"}}"#).unwrap();
    let mut response = String::new();
    BufReader::new(client).read_line(&mut response).unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(response, "{\"status\":\"unsupported_runtime\"}\n");
}
