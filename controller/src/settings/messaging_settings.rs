use serde::Deserialize;

#[derive(Deserialize)]
pub struct MessagingSettings {
    pub vm_database_url: String,
    pub amqp_url: String,
    pub vm_request_queue: String,
    pub vm_result_queue: String,
}

impl MessagingSettings {
    pub fn validate(&self) -> Result<(), crate::error::Error> {
        if self.vm_request_queue == self.vm_result_queue {
            return Err("VM queues must be distinct".into());
        }
        Ok(())
    }
}
