mod concurrent;
mod delivery;
mod guest;
mod interrupted;

static QUEUES: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
