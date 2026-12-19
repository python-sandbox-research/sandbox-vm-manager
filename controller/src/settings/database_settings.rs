use serde::Deserialize;

#[derive(Deserialize)]
pub struct DatabaseSettings {
    pub vm_database_url: String,
}
