use crate::service::{Service, Transport};
use nostr::{EventBuilder, Kind, Tag};

const SERVICE_KIND: Kind = Kind::Custom(37196);

/// Set the creation time and add the expiration tag before signing.
pub fn from_service(service: &Service) -> EventBuilder {
    EventBuilder::new(SERVICE_KIND, "")
        .tag(identifier(service))
        .tag(service_type(service))
        .tag(port(service))
        .tag_maybe(scheme(service))
        .tag_maybe(path(service))
        .tag(name(service))
}

fn identifier(service: &Service) -> Tag {
    Tag::identifier(format!(
        "{}:{}:{}",
        service.service_type,
        transport_name(&service.transport),
        service.port
    ))
}

fn service_type(service: &Service) -> Tag {
    Tag::custom("s".into(), [&service.service_type])
}

fn port(service: &Service) -> Tag {
    Tag::custom(
        "port".into(),
        [
            service.port.to_string(),
            transport_name(&service.transport).to_owned(),
        ],
    )
}

fn scheme(service: &Service) -> Option<Tag> {
    service
        .scheme
        .as_deref()
        .map(|scheme| Tag::custom("scheme".into(), [scheme]))
}

fn path(service: &Service) -> Option<Tag> {
    service
        .path
        .as_deref()
        .map(|path| Tag::custom("path".into(), [path]))
}

fn name(service: &Service) -> Tag {
    Tag::custom("name".into(), [&service.name])
}

fn transport_name(transport: &Transport) -> &'static str {
    match transport {
        Transport::Tcp => "tcp",
        Transport::Udp => "udp",
    }
}
