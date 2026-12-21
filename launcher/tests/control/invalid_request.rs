use vm_launcher::launches::presentation::control::read_launch_request::read_launch_request;

#[tokio::test]
async fn rejects_incomplete_oversized_and_invalid_requests() {
    let valid = r#"{"language":"python","version":"3.13"}"#;
    for line in [
        valid.to_owned(),
        format!("{}{valid}\n", " ".repeat(1024)),
        "{\"language\":\"python\",\"version\":\"3.13\",\"code\":\"print(42)\"}\n".into(),
        "{\"language\":\"python\"}\n".into(),
        "{\"language\":\"../lua\",\"version\":\"5.4\"}\n".into(),
        "{\"language\":\"lua\",\"version\":\"\"}\n".into(),
        format!(
            "{{\"language\":\"lua\",\"version\":\"{}\"}}\n",
            "a".repeat(256)
        ),
        "invalid JSON\n".into(),
    ] {
        assert!(read_launch_request(&mut line.as_bytes()).await.is_err());
    }
}
