use crate::Error;
use crate::application::use_cases::LaunchOutcome;

pub trait LaunchControl<Guest> {
    fn serve(
        &mut self,
        guest: impl Future<Output = Result<Guest, Error>>,
    ) -> impl Future<Output = Result<(), Error>>;

    fn finish(&mut self, outcome: LaunchOutcome) -> impl Future<Output = Result<(), Error>>;
}
