mod control;
#[cfg(target_os = "linux")]
mod jailer;
#[cfg(target_os = "linux")]
mod micro_vm;
#[cfg(target_os = "linux")]
mod runtime;

#[cfg(target_os = "linux")]
pub use control::launch;
pub use control::launch_request;

pub type Error = Box<dyn std::error::Error>;
