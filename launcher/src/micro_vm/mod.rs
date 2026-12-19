mod prepare;
mod start_micro_vm;

pub use start_micro_vm::start_micro_vm;

use crate::{Error, control::LaunchResponse};
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::process_handle::ProcessHandle;
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::time::timeout;

pub struct MicroVm {
    process: ProcessHandle<TokioRuntime>,
    listener: UnixListener,
    jail: TempDir,
}

impl MicroVm {
    pub async fn serve(&mut self, control: &mut BufReader<UnixStream>) -> Result<(), Error> {
        {
            // wait until fc give us some feedback
            let guest = tokio::select! {
                result = timeout(Duration::from_secs(15), self.listener.accept()) => result??.0,
                status = self.process.wait() => return Err(format!("VM exited during boot: {}", status?).into()),
                _ = control.fill_buf() => return Err("Launch cancelled".into()),
            };
            // ping untrusted controller that he can listen to his guest vm
            LaunchResponse::Ready { guest: &guest }
                .send(control.get_mut())
                .await?;
        }

        // wait until we get some feedback from controller
        if !timeout(Duration::from_secs(10), control.fill_buf())
            .await??
            .is_empty()
        {
            return Err("Unexpected data after launch request".into());
        }
        Ok(())
    }

    pub async fn stop(mut self) -> Result<(), Error> {
        if self.process.try_wait()?.is_none() {
            self.process.send_sigkill()?;
            self.process.wait().await?;
        }
        self.jail.close()?;
        Ok(())
    }
}
