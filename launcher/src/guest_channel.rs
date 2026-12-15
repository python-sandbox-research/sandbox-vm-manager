use crate::Error;
use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage, SendFlags, sendmsg};
use std::io::IoSlice;
use std::mem::MaybeUninit;
use std::os::fd::AsFd;
use tokio::net::UnixStream;

pub fn guest_channel(control: &UnixStream, guest: &UnixStream) -> Result<(), Error> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut buffer = SendAncillaryBuffer::new(&mut space);
    let fds = [guest.as_fd()];
    if !buffer.push(SendAncillaryMessage::ScmRights(&fds)) {
        return Err("Unable to pass guest channel".into());
    }
    sendmsg(
        control,
        &[IoSlice::new(b"1")],
        &mut buffer,
        SendFlags::NOSIGNAL,
    )?;
    Ok(())
}
