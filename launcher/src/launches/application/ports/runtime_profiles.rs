use crate::error::Error;
use crate::launches::domain::runtime::{runtime_id::RuntimeId, runtime_profile::RuntimeProfile};

pub trait RuntimeProfiles {
    fn load(
        &self,
        runtime: &RuntimeId,
    ) -> impl Future<Output = Result<Option<RuntimeProfile>, Error>>;
}
