# Local service advert lab

Install Nix with flakes enabled. In each terminal, run this command from the repository root.

```sh
nix develop
```

The shell supplies Rust, `just`, FIPS, `nak`, `jq` and Bash.
The first run can take a few minutes while Nix builds FIPS.

## Run the lab

1. In terminal 1, run `just lab`. Wait for `relay running`.
   This terminal shows all events that the relay receives.
2. In terminal 2, run `just lab demo`.
   The test client (`nak`) signs two [service adverts](../PROTOCOL.md) with the lab node key.
   The test checks the relay after each publication.
3. Run `just lab adverts` to see the full event as JSON. The relay returns only Wiki.
   Chat and Wiki have the same author, kind and `d` value (`https:tcp:443`).
4. Press Ctrl+C in terminal 1 to stop the node and relay.

To see each advert on one line, start `just lab watch` in a third terminal before the demo.
Each line shows the UTC time, the first eight characters of the public key, the `d` tag, the name and the path.

Use `just lab status` to see the FIPS node identity and peer count.

## Connect your publisher

Keep `just lab` running in terminal 1. In terminal 2, publish the services in `services.yaml` and check the relay.

```sh
FIPS_KEY=target/lab/fips.key ADVERT_RELAYS=ws://127.0.0.1:10547 cargo run
just lab adverts
```

By default, the publisher reads `services.yaml` in the working directory.
Set `SERVICES_FILE` to the path of a different manifest to use it instead.

Set `ADVERT_RELAYS` to one or more relay URLs. Separate URLs with spaces or commas.
The publisher sends each advert to all connected relays. At least one relay must accept each advert.

| Input | Lab value |
| --- | --- |
| Nostr relay | `ws://127.0.0.1:10547` |
| FIPS control socket | `target/lab/control.sock` |
| Test key | `target/lab/fips.key` |

FIPS creates a separate test key on the first start. Keep this key in the lab.
The relay starts empty each time. The key stays in `target/lab/` until you run `cargo clean`.

The node has no peers. TUN, DNS and public relay discovery are off.
The demo tests publication only. It does not start web servers for Chat or Wiki.
