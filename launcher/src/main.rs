#[cfg(target_os = "linux")]
mod bootstrap;

#[cfg(target_os = "linux")]
use bootstrap::bootstrap;
use vm_launcher::error::Error;
#[cfg(target_os = "linux")]
use vm_launcher::settings::jailer_limits::JailerLimits;

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let limits: JailerLimits = envy::prefixed("JAILER_").from_env()?;
    bootstrap(limits).await
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), Error> {
    Err("vm-launcher requires Linux with KVM".into())
}
