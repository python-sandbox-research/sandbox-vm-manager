use crate::executions::domain::execution::execution_result::ExecutionResult;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(remote = "ExecutionResult")]
struct ExecutionFinished {
    attempt_id: Uuid,
    execution_id: Uuid,
    exit_code: i32,
    stderr: String,
    stdout: String,
}

pub fn decode_result(bytes: &[u8]) -> serde_json::Result<ExecutionResult> {
    let mut input = serde_json::Deserializer::from_slice(bytes);
    let result = ExecutionFinished::deserialize(&mut input)?;
    input.end()?;
    Ok(result)
}

pub fn encode_result(result: &ExecutionResult) -> serde_json::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    ExecutionFinished::serialize(result, &mut serde_json::Serializer::new(&mut bytes))?;
    Ok(bytes)
}
