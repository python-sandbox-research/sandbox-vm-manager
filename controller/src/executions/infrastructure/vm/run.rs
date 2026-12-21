use crate::error::Error;
use crate::executions::domain::execution::failure::failure;
use crate::executions::domain::execution::output::Output;
use crate::executions::domain::execution::request::Request;
use crate::executions::infrastructure::vm::guest::decode_output::decode_output;
use crate::executions::infrastructure::vm::guest::execute::execute;
use crate::executions::infrastructure::vm::guest::prepare_payload::prepare_payload;
use crate::executions::infrastructure::vm::launcher::receive_guest_channel::receive_guest_channel;
use crate::executions::infrastructure::vm::launcher::request_launch::request_launch;
use crate::executions::infrastructure::vm::launcher::stop_vm::stop_vm;

pub fn run(request: &Request) -> Result<Output, Error> {
    // validate data
    let payload = match prepare_payload(request) {
        Ok(payload) => payload,
        Err(reason) => return Ok(failure(reason)),
    };

    // requrest launcher to boot microvm via sock
    let control = request_launch(&request.language, &request.version)?;
    // make sure that guest vm is ready
    let Some(channel) = receive_guest_channel(&control)? else {
        return Ok(failure("Unsupported runtime"));
    };

    // send the command to created guest vm and wait for the result
    let frame = execute(channel, &payload)?;
    // destroy guest vm and decode data from sock
    stop_vm(control)?;
    decode_output(&frame)
}
