use serde_json::json;
use uuid::Uuid;
use vm_controller::Error;
use vm_controller::domain::execution::{ExecutionResult, Request};

#[test]
fn existing_request_fingerprints_and_saved_results_remain_compatible() -> Result<(), Error> {
    let source = r#"{"execution_id":"00000000-0000-0000-0000-000000000001","attempt_id":"00000000-0000-0000-0000-000000000002","language":"python","version":"3.13","code":"print(42)"}"#;
    let request: Request = serde_json::from_str(source)?;
    assert_eq!(serde_json::to_string(&request)?, source);
    let response = serde_json::to_vec(&json!({
        "execution_id": request.execution_id,
        "attempt_id": request.attempt_id,
        "stdout": "42\n",
        "stderr": "",
        "exit_code": 0,
    }))?;
    let result: ExecutionResult = serde_json::from_slice(&response)?;
    assert_eq!(result.attempt_id, Uuid::from_u128(2));
    assert_eq!(result.execution_id, Uuid::from_u128(1));
    assert_eq!(serde_json::to_vec(&result)?, response);
    Ok(())
}
