use crate::error::Error;

pub trait LaunchControl<Guest> {
    fn serve(
        &mut self,
        guest: impl Future<Output = Result<Guest, Error>>,
    ) -> impl Future<Output = Result<(), Error>>;
}
