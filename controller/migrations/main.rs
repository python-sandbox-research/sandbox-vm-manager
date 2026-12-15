use rusqlite::Connection;

fn main() -> rusqlite::Result<()> {
    Connection::open("/state/attempts.db")?.execute_batch(include_str!("attempts.sql"))
}
