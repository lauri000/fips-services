use nostr::{Event, RelayUrl};
use nostr_relay_pool::{RelayOptions, RelayPool};
use std::collections::HashSet;
use std::error::Error;
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) async fn publish(urls: &[RelayUrl], events: &[Event]) -> Result<(), Box<dyn Error>> {
    if events.is_empty() {
        return Ok(());
    }

    let pool = RelayPool::new();
    for url in urls {
        pool.add_relay(url, RelayOptions::new().reconnect(false))
            .await?;
    }

    let connections = pool.try_connect(CONNECT_TIMEOUT).await;
    for (url, reason) in connections.failed {
        eprintln!("Could not connect to {url}: {reason}");
    }

    let result = send_events(&pool, &connections.success, events).await;
    pool.disconnect().await;
    result
}

async fn send_events(
    pool: &RelayPool,
    relays: &HashSet<RelayUrl>,
    events: &[Event],
) -> Result<(), Box<dyn Error>> {
    if relays.is_empty() {
        return Err("Could not connect to any advert relay".into());
    }

    let mut undelivered = 0;
    for event in events {
        let result = pool.send_event_to(relays, event).await?;
        for (url, reason) in result.failed {
            eprintln!("Could not publish {} to {url}: {reason}", event.id);
        }
        if result.success.is_empty() {
            undelivered += 1;
        }
    }

    if undelivered > 0 {
        let total = events.len();
        return Err(format!("Failed to publish {undelivered} of {total} adverts").into());
    }

    Ok(())
}
