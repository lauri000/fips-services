mod config;
mod keys;
mod manifest;
mod publisher;

use config::Config;
use fips_services_protocol::event;
use manifest::ServiceManifest;
use nostr::{Tag, Timestamp};
use std::error::Error;

const LIFETIME_SECS: u64 = 3600;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::load()?;
    let manifest = ServiceManifest::load(&config.services_file)?;
    let keys = keys::load(&config.fips_key)?;
    let created_at = Timestamp::now();
    let expires_at = created_at + LIFETIME_SECS;

    let events = manifest
        .services
        .iter()
        .map(|service| {
            event::from_service(service)
                .custom_created_at(created_at)
                .tag(Tag::expiration(expires_at))
                .sign_with_keys(&keys)
        })
        .collect::<Result<Vec<_>, _>>()?;

    publisher::publish(&config.advert_relays, &events).await?;
    Ok(())
}
