use vm_launcher::launches::domain::runtime::runtime_id::runtime_id;

#[test]
fn both_identifiers_must_be_single_valid_profile_components() {
    let longest = "a".repeat(255);
    let id = runtime_id(longest.clone(), "3.13-rc_1+build".into()).unwrap();
    assert_eq!(id.language(), longest);
    assert_eq!(id.version(), "3.13-rc_1+build");

    for invalid in [
        "",
        ".",
        "..",
        ".python",
        "a/b",
        "3 13",
        "α",
        &"a".repeat(256),
    ] {
        assert!(runtime_id(invalid.into(), "3.13".into()).is_err());
        assert!(runtime_id("python".into(), invalid.into()).is_err());
    }
}
