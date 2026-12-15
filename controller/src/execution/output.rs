use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl Output {
    pub fn failure(reason: &str) -> Self {
        Self {
            stdout: String::new(),
            stderr: reason.into(),
            exit_code: 126,
        }
    }

    pub fn valid(&self) -> bool {
        [&self.stdout, &self.stderr]
            .into_iter()
            .all(|text| text.len() <= 3 * 65536 && !text.contains('\0'))
    }
}
