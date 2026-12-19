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
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.valid_source() {
            return Err("Invalid source");
        }
        if !self.valid_runtime() {
            return Err("Invalid runtime");
        }

        Ok(())
    }

    fn valid_runtime(&self) -> bool {
        [&self.language, &self.version].into_iter().all(|field| {
            field.len() <= 255
                && field.starts_with(|c: char| c.is_ascii_alphanumeric())
                && field
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
        })
    }

    fn valid_source(&self) -> bool {
        !self.code.trim().is_empty() && self.code.len() <= 65536 && !self.code.contains('\0')
    }
}
