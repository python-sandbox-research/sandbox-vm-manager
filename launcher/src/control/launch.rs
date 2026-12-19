use crate::Error;
use crate::control::LaunchResponse;
use crate::launch_request::read_launch_request;
use crate::micro_vm::start_micro_vm;
use crate::runtime::read_runtime_profile;
use std::time::Duration;
use tokio::io::BufReader;
use tokio::net::UnixStream;
use tokio::time::timeout;

pub async fn launch(socket: UnixStream) -> Result<(), Error> {
    let mut control = BufReader::new(socket);
    let request = timeout(Duration::from_secs(2), read_launch_request(&mut control)).await??;
    let Some(profile) = read_runtime_profile(&request).await? else {
        return LaunchResponse::UnsupportedRuntime
            .send(control.get_mut())
            .await;
    };

    let mut vm = start_micro_vm(&profile).await?;
    let result = vm.serve(&mut control).await;
    vm.stop().await?;
    result?;
    // send message to controller that his guest vm was stopped
    LaunchResponse::Stopped.send(control.get_mut()).await
}
