use crate::executions::domain::execution::request::Request;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(remote = "Request", deny_unknown_fields)]
struct ExecutionRequested {
    execution_id: Uuid,
    attempt_id: Uuid,
    language: String,
    version: String,
    code: String,
}

pub fn decode_request(bytes: &[u8]) -> serde_json::Result<Request> {
    let mut input = serde_json::Deserializer::from_slice(bytes);
    let request = ExecutionRequested::deserialize(&mut input)?;
    input.end()?;
    Ok(request)
}

pub fn encode_request(request: &Request) -> serde_json::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    ExecutionRequested::serialize(request, &mut serde_json::Serializer::new(&mut bytes))?;
    Ok(bytes)
}
