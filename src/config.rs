use nostr::RelayUrl;
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::path::PathBuf;

pub(crate) struct Config {
    pub(crate) fips_key: PathBuf,
    pub(crate) services_file: PathBuf,
    pub(crate) advert_relays: Vec<RelayUrl>,
}

impl Config {
    pub(crate) fn load() -> Result<Self, Box<dyn Error>> {
        let relays = env::var("ADVERT_RELAYS").map_err(|e| format!("ADVERT_RELAYS: {e}"))?;

        Ok(Self {
            fips_key: path_from_env("FIPS_KEY", "/etc/fips/fips.key"),
            services_file: path_from_env("SERVICES_FILE", "services.yaml"),
            advert_relays: parse_relays(&relays)?,
        })
    }
}

fn path_from_env(name: &str, default: &str) -> PathBuf {
    env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default))
}

fn parse_relays(input: &str) -> Result<Vec<RelayUrl>, Box<dyn Error>> {
    let relays = input
        .split(',')
        .flat_map(str::split_whitespace)
        .map(RelayUrl::parse)
        .collect::<Result<BTreeSet<_>, _>>()
        .map_err(|e| format!("Invalid ADVERT_RELAYS: {e}"))?;

    if relays.is_empty() {
        return Err("ADVERT_RELAYS must contain at least one relay URL".into());
    }

    Ok(relays.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mixed_separators_and_removes_duplicates() {
        let relays =
            parse_relays("wss://relay.example.org, ws://127.0.0.1:10547  wss://relay.example.org/")
                .unwrap();

        assert_eq!(relays.len(), 2);
        assert!(relays.contains(&RelayUrl::parse("ws://127.0.0.1:10547").unwrap()));
        assert!(relays.contains(&RelayUrl::parse("wss://relay.example.org").unwrap()));
    }

    #[test]
    fn rejects_empty_or_invalid_relay_lists() {
        assert!(parse_relays(" ,  , ").is_err());
        assert!(parse_relays("ws://127.0.0.1:10547 https://relay.example.org").is_err());
    }
}
