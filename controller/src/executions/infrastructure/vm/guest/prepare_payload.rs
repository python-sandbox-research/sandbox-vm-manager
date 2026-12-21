use crate::executions::domain::execution::request::Request;

pub fn prepare_payload(request: &Request) -> Result<String, &'static str> {
    let payload = serde_json::json!({
        "language": request.language,
        "version": request.version,
        "code": request.code,
    })
    .to_string();
    if payload.len() >= 256 * 1024 {
        return Err("Guest request too large");
    }
    Ok(payload)
}
