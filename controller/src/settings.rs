use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
    pub amqp_url: String,
    pub vm_request_queue: String,
    pub vm_result_queue: String,
}
