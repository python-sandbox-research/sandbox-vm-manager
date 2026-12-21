use crate::error::Error;
use crate::executions::infrastructure::vm::launcher::launch_response::LaunchResponse;
use crate::executions::infrastructure::vm::launcher::read_launch_response::read_launch_response;
use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, recvmsg};
use std::io::{IoSliceMut, Read};
use std::mem::MaybeUninit;
use std::os::unix::net::UnixStream;

pub fn receive_guest_channel(control: &UnixStream) -> Result<Option<UnixStream>, Error> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut buffer = RecvAncillaryBuffer::new(&mut space);
    let mut data = [0; 128];
    // launcher was already started and he should send us "Ready" message
    let response = recvmsg(
        control,
        &mut [IoSliceMut::new(&mut data)],
        &mut buffer,
        RecvFlags::empty(),
    )?;
    let input = data[..response.bytes].chain(control);
    // check that we really received "Ready" message
    match read_launch_response(input)? {
        LaunchResponse::UnsupportedRuntime => return Ok(None),
        LaunchResponse::Stopped => return Err("VM stopped before startup".into()),
        LaunchResponse::Ready => {}
    }
    // launcher passes the guest socket to the controller via scm right
    // kernel  assigns different fd but pointing to the same socket
    // Example:
    // Launcher             Kernel             Controller
    //
    // fd 5 ──────────► struct file ◄────────── fd 8
    //                      │
    //                      ▼
    //                    socket
    let Some(RecvAncillaryMessage::ScmRights(mut fds)) = buffer.drain().next() else {
        return Err("Missing guest channel".into());
    };
    let fd = fds.next().ok_or("Missing guest descriptor")?;
    let socket = UnixStream::from(fd);
    socket.set_nonblocking(false)?;
    Ok(Some(socket))
}
