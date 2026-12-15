pub enum Attempt {
    New,
    Interrupted,
    Finished(Vec<u8>),
    Conflict,
}
