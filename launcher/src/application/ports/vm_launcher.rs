use crate::Error;
use crate::application::ports::RunningVm;
use crate::domain::runtime::RuntimeProfile;

pub trait VmLauncher {
    type Guest;
    type Vm: RunningVm<Self::Guest>;

    fn start(&self, profile: &RuntimeProfile) -> impl Future<Output = Result<Self::Vm, Error>>;
}
