use crate::error::Error;
use crate::launches::application::dto::launch_outcome::LaunchOutcome;
use crate::launches::application::ports::launch_control::LaunchControl;
use crate::launches::application::ports::runtime_profiles::RuntimeProfiles;
use crate::launches::application::ports::vm_launcher::VmLauncher;
use crate::launches::application::use_cases::launch_micro_vm::LaunchMicroVm;
use crate::launches::presentation::control::launch_response::LaunchResponse;
use crate::launches::presentation::control::read_launch_request::read_launch_request;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::timeout;

pub struct ControlSocket {
    pub stream: BufReader<UnixStream>,
}

impl ControlSocket {
    pub async fn run<P: RuntimeProfiles, L: VmLauncher<Guest = UnixStream>>(
        &mut self,
        launch: &LaunchMicroVm<P, L>,
    ) -> Result<(), Error> {
        let runtime = read_launch_request(&mut self.stream).await?;
        let response = match launch.execute(&runtime, self).await? {
            LaunchOutcome::UnsupportedRuntime => LaunchResponse::UnsupportedRuntime,
            LaunchOutcome::Stopped => LaunchResponse::Stopped,
        };
        response.send(self.stream.get_mut()).await
    }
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
        // The controller closes its write half after finishing the guest exchange.
        if !timeout(Duration::from_secs(10), self.stream.fill_buf())
            .await??
            .is_empty()
        {
            return Err("Unexpected data after launch request".into());
        }
        Ok(())
    }
}
