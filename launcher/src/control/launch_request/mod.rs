mod read_launch_request;

pub use read_launch_request::read_launch_request;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchRequest {
    pub language: String,
    pub version: String,
}

impl LaunchRequest {
    fn valid(&self) -> bool {
        [&self.language, &self.version].into_iter().all(|field| {
            field.len() <= 255
                && field.starts_with(|c: char| c.is_ascii_alphanumeric())
                && field
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
        })
    }
}
