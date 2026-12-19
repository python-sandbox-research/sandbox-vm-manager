use crate::Error;
use crate::domain::execution::{Output, Request, failure};
use crate::infrastructure::vm::{guest, launcher};

pub fn run(request: &Request) -> Result<Output, Error> {
    // validate data
    let payload = match guest::prepare_payload(request) {
        Ok(payload) => payload,
        Err(reason) => return Ok(failure(reason)),
    };

    // requrest launcher to boot microvm via sock
    let control = launcher::request_launch(&request.language, &request.version)?;
    // make sure that guest vm is ready
    let Some(channel) = launcher::receive_guest_channel(&control)? else {
        return Ok(failure("Unsupported runtime"));
    };

    // send the command to created guest vm and wait for the result
    let frame = guest::execute(channel, &payload)?;
    // destroy guest vm and decode data from sock
    launcher::stop_vm(control)?;
    guest::decode_output(&frame)
}
