use crate::Error;
use crate::application::ports::LaunchControl;
use crate::application::use_cases::LaunchOutcome;
use crate::infrastructure::control::launch_response::LaunchResponse;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::timeout;

pub struct ControlSocket {
    pub stream: BufReader<UnixStream>,
}

impl LaunchControl<UnixStream> for ControlSocket {
    async fn serve(
        &mut self,
        guest: impl Future<Output = Result<UnixStream, Error>>,
    ) -> Result<(), Error> {
        {
            let guest = tokio::select! {
                result = guest => result?,
                _ = self.stream.fill_buf() => return Err("Launch cancelled".into()),
            };
            // send message to controller that guest vm is ready to communicate
            LaunchResponse::Ready { guest: &guest }
                .send(self.stream.get_mut())
                .await?;
        }

        // wait for message from controller that he ended communication with microvm
        if !timeout(Duration::from_secs(10), self.stream.fill_buf())
            .await??
            .is_empty()
        {
            return Err("Unexpected data after launch request".into());
        }
        Ok(())
    }

    async fn finish(&mut self, outcome: LaunchOutcome) -> Result<(), Error> {
        let response = match outcome {
            LaunchOutcome::UnsupportedRuntime => LaunchResponse::UnsupportedRuntime,
            LaunchOutcome::Stopped => LaunchResponse::Stopped,
        };
        response.send(self.stream.get_mut()).await
    }
}
