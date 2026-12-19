use crate::domain::execution::Output;

pub fn failure(reason: &str) -> Output {
    Output {
        stdout: String::new(),
        stderr: reason.into(),
        exit_code: 126,
    }
}
