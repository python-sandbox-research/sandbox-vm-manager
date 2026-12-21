use serde_json::json;
use uuid::Uuid;
use vm_controller::error::Error;
use vm_controller::executions::infrastructure::dto::execution_finished::{
    decode_result, encode_result,
};
use vm_controller::executions::infrastructure::dto::execution_requested::{
    decode_request, encode_request,
};

#[test]
fn existing_request_fingerprints_and_saved_results_remain_compatible() -> Result<(), Error> {
    let source = r#"{"execution_id":"00000000-0000-0000-0000-000000000001","attempt_id":"00000000-0000-0000-0000-000000000002","language":"python","version":"3.13","code":"print(42)"}"#;
    let request = decode_request(source.as_bytes())?;
    assert_eq!(encode_request(&request)?, source.as_bytes());
    let response = serde_json::to_vec(&json!({
        "execution_id": request.execution_id,
        "attempt_id": request.attempt_id,
        "stdout": "42\n",
        "stderr": "",
        "exit_code": 0,
    }))?;
    let result = decode_result(&response)?;
    assert_eq!(result.attempt_id, Uuid::from_u128(2));
    assert_eq!(result.execution_id, Uuid::from_u128(1));
    assert_eq!(encode_result(&result)?, response);
    Ok(())
}

#[test]
fn request_rejects_unknown_fields_and_trailing_data() {
    let mut request = json!({
        "execution_id": Uuid::from_u128(1),
        "attempt_id": Uuid::from_u128(2),
        "language": "python",
        "version": "3.13",
        "code": "print(42)",
    });
    assert!(decode_request(format!("{request} null").as_bytes()).is_err());
    request["extra"] = json!(true);
    assert!(decode_request(request.to_string().as_bytes()).is_err());
}
