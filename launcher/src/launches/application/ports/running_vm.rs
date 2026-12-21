use crate::error::Error;

pub trait RunningVm<Guest> {
    fn wait_for_guest(&mut self) -> impl Future<Output = Result<Guest, Error>>;

    fn stop(self) -> impl Future<Output = Result<(), Error>>;
}
