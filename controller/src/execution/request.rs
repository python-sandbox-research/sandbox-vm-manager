use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub execution_id: Uuid,
    pub attempt_id: Uuid,
    pub language: String,
    pub version: String,
    pub code: String,
}

impl Request {
    pub fn supported(&self) -> bool {
        self.language == "python"
            && matches!(
                self.version.as_str(),
                "3.11" | "3.12" | "3.13" | "3.14" | "3.15"
            )
            && !self.code.trim().is_empty()
            && self.code.len() <= 65536
            && !self.code.contains('\0')
    }
}
