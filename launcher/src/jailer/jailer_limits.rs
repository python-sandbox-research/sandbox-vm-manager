use serde::Deserialize;
use std::num::NonZeroU64;

#[derive(Deserialize)]
pub struct JailerLimits {
    pub max_fds: NonZeroU64,
    pub max_file_size_bytes: NonZeroU64,
}
