use crate::executions::domain::execution::request::Request;
use crate::executions::infrastructure::dto::execution_requested::decode_request;
use lapin::message::Delivery;

pub fn decode(delivery: &Delivery) -> Option<Request> {
    let properties = &delivery.properties;
    if delivery.data.len() > 256 * 1024
        || properties.kind().as_ref()?.as_str() != "execution.requested.v1"
        || properties.content_type().as_ref()?.as_str() != "application/json"
    {
        return None;
    }
    let job = decode_request(&delivery.data).ok()?;
    if job.attempt_id.is_nil()
        || job.execution_id.is_nil()
        || properties.message_id().as_ref()?.as_str() != job.attempt_id.to_string()
    {
        return None;
    }
    Some(job)
}
