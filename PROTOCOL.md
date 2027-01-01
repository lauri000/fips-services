# FIPS service adverts

A node publishes one Nostr event for each public service.
The node signs each event with its FIPS identity key.
The [FIPS draft](https://github.com/fr34aky/fips/blob/f07bb5af40246de774760e17ac910cf42b2a9d07/docs/design/fips-service-discovery.md#service-records) uses `37196` as a temporary event kind.

| Mandatory tag | Value |
| --- | --- |
| `s` | Service type |
| `port` | Port number and transport protocol (`tcp` or `udp`) |
| `d` | `<type>:<transport>:<port>` |
| `expiration` | Expiration time in Unix seconds |

The optional tags are `scheme`, `path`, `name`, `about`, and `t`.
The `content` field is empty or contains JSON for the service.

## Example event

```json
{
  "id": "d3c7f8912c2c1881d2bac2e66e5d00be771ecea7414b21bb4d5c35ed71d4a997",
  "pubkey": "741e524231533b01ac30e0c18eb9c0684dd2402f61d2139a627199dfd19e00d8",
  "created_at": 1800000000,
  "kind": 37196,
  "tags": [
    ["d", "https:tcp:443"],
    ["s", "https"],
    ["port", "443", "tcp"],
    ["scheme", "https"],
    ["path", "/chat/"],
    ["name", "Chat"],
    ["expiration", "1800003600"]
  ],
  "content": "",
  "sig": "3884bd0a8da78a5deef7034bb6ffd071cf2cebb3bce177c685bd31325015426e105fc0e631fa6ab45c21d98b809ad612acc2f12fe5d8fea12be48c090c03a818"
}
```

## Services on the same port

The `d` tag does not include the path.
For events with the same `pubkey`, `kind`, and `d`, a relay keeps the event with the highest `created_at` value.

The node in the example then publishes an advert for `/wiki/` with the same `d` value (`https:tcp:443`).
The `/wiki/` advert replaces the `/chat/` advert.
