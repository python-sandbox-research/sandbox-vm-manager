use serde::Deserialize;

#[derive(Deserialize)]
pub struct BrokerSettings {
    pub amqp_url: String,
    pub vm_request_queue: String,
    pub vm_result_queue: String,
}
