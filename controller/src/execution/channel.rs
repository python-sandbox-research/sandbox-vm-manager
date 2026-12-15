use crate::Error;
use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, recvmsg};
use std::io::IoSliceMut;
use std::mem::MaybeUninit;
use std::os::unix::net::UnixStream;

pub fn channel(control: &UnixStream) -> Result<UnixStream, Error> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut buffer = RecvAncillaryBuffer::new(&mut space);
    let mut byte = [0];
    recvmsg(
        control,
        &mut [IoSliceMut::new(&mut byte)],
        &mut buffer,
        RecvFlags::empty(),
    )?;
    for message in buffer.drain() {
        if let RecvAncillaryMessage::ScmRights(mut fds) = message
            && let Some(fd) = fds.next()
        {
            let socket = UnixStream::from(fd);
            socket.set_nonblocking(false)?;
            return Ok(socket);
        }
    }
    Err("Launcher did not provide a guest channel".into())
}
