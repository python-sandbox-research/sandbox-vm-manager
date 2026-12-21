use crate::error::Error;
use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::resource::system::ResourceSystem;
use fctools::vmm::resource::{MovedResourceType, Resource, ResourceType};
use std::path::Path;
use tokio::fs;

pub async fn register_artifact(
    system: &mut ResourceSystem<DirectProcessSpawner, TokioRuntime>,
    source: &str,
    name: &str,
) -> Result<Resource, Error> {
    let path = Path::new(source);
    if !path.starts_with("/vm/artifacts")
        || path.file_name() != Some(name.as_ref())
        || fs::canonicalize(path).await? != path
    {
        return Err("Invalid artifact path".into());
    }
    Ok(system.create_resource(path, ResourceType::Moved(MovedResourceType::Copied))?)
}
