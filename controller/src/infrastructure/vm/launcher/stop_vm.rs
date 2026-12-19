use crate::Error;
use crate::infrastructure::vm::launcher::{LaunchResponse, read_launch_response};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;

pub fn stop_vm(control: UnixStream) -> Result<(), Error> {
    control.shutdown(Shutdown::Write)?;
    if read_launch_response(&control)? != LaunchResponse::Stopped {
        return Err("Incomplete VM execution".into());
    }
    Ok(())
}
