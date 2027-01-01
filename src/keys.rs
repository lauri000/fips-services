use nostr::Keys;
use std::error::Error;
use std::fs;
use std::path::Path;

pub(crate) fn load(path: &Path) -> Result<Keys, Box<dyn Error>> {
    let secret = fs::read_to_string(path)?;

    Ok(Keys::parse(secret.trim())?)
}
