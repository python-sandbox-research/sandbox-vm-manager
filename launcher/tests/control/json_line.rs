use tokio::io::BufReader;
use vm_launcher::launches::presentation::control::read_launch_request::read_launch_request;

#[tokio::test]
async fn reads_a_fragmented_json_request() {
    let line = b"{\"language\":\"lua\",\"version\":\"5.4.7\"}\n";
    let mut input = BufReader::with_capacity(2, line.as_slice());
    let decoded = read_launch_request(&mut input).await.unwrap();
    assert_eq!(decoded.language(), "lua");
    assert_eq!(decoded.version(), "5.4.7");
}
