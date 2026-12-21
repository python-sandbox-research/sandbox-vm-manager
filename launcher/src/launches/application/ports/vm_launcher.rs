use crate::error::Error;
use crate::launches::application::ports::running_vm::RunningVm;
use crate::launches::domain::runtime::runtime_profile::RuntimeProfile;

pub trait VmLauncher {
    type Guest;
    type Vm: RunningVm<Self::Guest>;

    fn start(&self, profile: &RuntimeProfile) -> impl Future<Output = Result<Self::Vm, Error>>;
}
