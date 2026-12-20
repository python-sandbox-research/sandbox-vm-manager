use crate::Error;
use crate::domain::runtime::{LaunchRequest, RuntimeProfile};

pub trait RuntimeProfiles {
    fn load(
        &self,
        request: &LaunchRequest,
    ) -> impl Future<Output = Result<Option<RuntimeProfile>, Error>>;
}
