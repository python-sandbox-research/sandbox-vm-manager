use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ExecutionResult {
    pub attempt_id: Uuid,
    pub execution_id: Uuid,
    pub exit_code: i32,
    pub stderr: String,
    pub stdout: String,
}
