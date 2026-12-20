use crate::Error;
use crate::application::ports::{LaunchControl, RunningVm, RuntimeProfiles, VmLauncher};
use crate::application::use_cases::LaunchOutcome;
use crate::domain::runtime::LaunchRequest;

pub struct LaunchMicroVm<P, L> {
    pub profiles: P,
    pub launcher: L,
}

impl<P: RuntimeProfiles, L: VmLauncher> LaunchMicroVm<P, L> {
    pub async fn execute<C: LaunchControl<L::Guest>>(
        &self,
        request: &LaunchRequest,
        control: &mut C,
    ) -> Result<LaunchOutcome, Error> {
        // load request profile
        let Some(profile) = self.profiles.load(request).await? else {
            return Ok(LaunchOutcome::UnsupportedRuntime);
        };
        // launc guest instance
        let mut vm = self.launcher.start(&profile).await?;
        let result = control.serve(vm.wait_for_guest()).await;
        vm.stop().await?;
        result?;
        Ok(LaunchOutcome::Stopped)
    }
}
