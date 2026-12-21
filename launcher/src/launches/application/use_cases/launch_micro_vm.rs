use crate::launches::application::application_error::ApplicationError;
use crate::launches::application::dto::launch_outcome::LaunchOutcome;
use crate::launches::application::ports::launch_control::LaunchControl;
use crate::launches::application::ports::running_vm::RunningVm;
use crate::launches::application::ports::runtime_profiles::RuntimeProfiles;
use crate::launches::application::ports::vm_launcher::VmLauncher;
use crate::launches::domain::runtime::runtime_id::RuntimeId;

pub struct LaunchMicroVm<P, L> {
    pub profiles: P,
    pub launcher: L,
}

impl<P: RuntimeProfiles, L: VmLauncher> LaunchMicroVm<P, L> {
    pub async fn execute(
        &self,
        runtime: &RuntimeId,
        control: &mut impl LaunchControl<L::Guest>,
    ) -> Result<LaunchOutcome, ApplicationError> {
        // load request profile
        let Some(profile) = self
            .profiles
            .load(runtime)
            .await
            .map_err(ApplicationError::Profile)?
        else {
            return Ok(LaunchOutcome::UnsupportedRuntime);
        };
        // launc guest instance
        let mut vm = self
            .launcher
            .start(&profile)
            .await
            .map_err(ApplicationError::Start)?;
        let result = control.serve(vm.wait_for_guest()).await;
        // A cancelled or failed session still owns a VM until stop completes.
        if let Err(error) = vm.stop().await {
            return Err(ApplicationError::Stop {
                error,
                serve_error: result.err(),
            });
        }
        result.map_err(ApplicationError::Serve)?;
        Ok(LaunchOutcome::Stopped)
    }
}
