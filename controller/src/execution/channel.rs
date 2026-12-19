use crate::Error;
use crate::execution::launch_response::LaunchResponse;
use crate::execution::read_launch_response::read_launch_response;
use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, recvmsg};
use std::io::{IoSliceMut, Read};
use std::mem::MaybeUninit;
use std::os::unix::net::UnixStream;

pub fn channel(control: &UnixStream) -> Result<Option<UnixStream>, Error> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut buffer = RecvAncillaryBuffer::new(&mut space);
    let mut data = [0; 128];
    let response = recvmsg(
        control,
        &mut [IoSliceMut::new(&mut data)],
        &mut buffer,
        RecvFlags::empty(),
    )?;
    let input = data[..response.bytes].chain(control);
    match read_launch_response(input)? {
        LaunchResponse::UnsupportedRuntime => return Ok(None),
        LaunchResponse::Stopped => return Err("VM stopped before startup".into()),
        LaunchResponse::Ready => {}
    }
    for message in buffer.drain() {
        if let RecvAncillaryMessage::ScmRights(mut fds) = message
            && let Some(fd) = fds.next()
        {
            let socket = UnixStream::from(fd);
            socket.set_nonblocking(false)?;
            return Ok(Some(socket));
        }
    }
    Err("Launcher did not provide a guest channel".into())
}
