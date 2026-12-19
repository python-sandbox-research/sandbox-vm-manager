pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod settings;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
