use crate::error::Error;
use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage, SendFlags, sendmsg};
use serde::Serialize;
use std::io::IoSlice;
use std::mem::MaybeUninit;
use std::os::fd::AsFd;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LaunchResponse<'a> {
    Ready {
        #[serde(skip)]
        guest: &'a UnixStream,
    },
    UnsupportedRuntime,
    Stopped,
}

impl LaunchResponse<'_> {
    pub async fn send(&self, control: &mut UnixStream) -> Result<(), Error> {
        let mut line = serde_json::to_vec(self)?;
        line.push(b'\n');
        let mut sent = 0;
        if let Self::Ready { guest } = self {
            let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
            let mut buffer = SendAncillaryBuffer::new(&mut space);
            let fds = [guest.as_fd()];
            if !buffer.push(SendAncillaryMessage::ScmRights(&fds)) {
                return Err("Unable to pass guest channel".into());
            }
            sent = sendmsg(
                &*control,
                &[IoSlice::new(&line)],
                &mut buffer,
                SendFlags::NOSIGNAL,
            )?;
        }
        control.write_all(&line[sent..]).await?;
        Ok(())
    }
}
