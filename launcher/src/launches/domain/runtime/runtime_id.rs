use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct RuntimeId {
    language: String,
    version: String,
}

#[derive(Debug)]
pub struct InvalidRuntimeIdentifier;

impl fmt::Display for InvalidRuntimeIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid runtime identifier")
    }
}

impl std::error::Error for InvalidRuntimeIdentifier {}

pub fn runtime_id(
    language: String,
    version: String,
) -> Result<RuntimeId, InvalidRuntimeIdentifier> {
    for field in [&language, &version] {
        if field.len() > 255
            || !field.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !field
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
        {
            return Err(InvalidRuntimeIdentifier);
        }
    }
    Ok(RuntimeId { language, version })
}

impl RuntimeId {
    pub fn language(&self) -> &str {
        &self.language
    }
    pub fn version(&self) -> &str {
        &self.version
    }
}
