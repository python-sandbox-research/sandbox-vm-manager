use vm_controller::executions::infrastructure::vm::guest::decode_output::decode_output;

#[test]
fn guest_output_requires_a_complete_frame_with_known_fields_and_valid_text() {
    let frame = r#"{"stdout":"42","stderr":"","exit_code":0}"#;
    let output = decode_output(format!("{frame}\n").as_bytes()).unwrap();
    assert_eq!(output.stdout, "42");
    assert!(decode_output(frame.as_bytes()).is_err());
    assert!(
        decode_output(b"{\"stdout\":\"42\",\"stderr\":\"\",\"exit_code\":0,\"extra\":0}\n")
            .is_err()
    );
    assert!(decode_output(b"{\"stdout\":\"\\u0000\",\"stderr\":\"\",\"exit_code\":0}\n").is_err());
}
