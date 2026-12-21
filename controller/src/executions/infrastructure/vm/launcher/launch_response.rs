use serde::Deserialize;

#[derive(Deserialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LaunchResponse {
    Ready,
    UnsupportedRuntime,
    Stopped,
}
