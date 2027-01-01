#!/usr/bin/env bash
set -euo pipefail
umask 077
unset NOSTR_SECRET_KEY NOSTR_CLIENT_KEY

dir=target/lab
relay=ws://127.0.0.1:10547

status() {
    fipsctl --socket "$dir/control.sock" show status
}

start() {
    if status >/dev/null 2>&1; then
        echo "The lab node is already running." >&2
        exit 1
    fi
    mkdir -p "$dir"
    cp lab/fips.yaml "$dir/fips.yaml"
    (cd "$dir" && exec fips --config fips.yaml) >"$dir/fips.log" 2>&1 &
    node_pid=$!
    relay_pid=
    trap 'kill "$node_pid" ${relay_pid:+"$relay_pid"} 2>/dev/null || true; wait' EXIT
    trap 'exit 0' INT TERM

    for _ in {1..100}; do
        if status 2>/dev/null | jq -e 'select(.state == "running") | {npub, state, peer_count}'; then
            nak serve --hostname 127.0.0.1 --port 10547 &
            relay_pid=$!
            wait -n
            return
        fi
        kill -0 "$node_pid" 2>/dev/null || break
        sleep 0.1
    done
    cat "$dir/fips.log" >&2
    exit 1
}

# Use nak as a test client for the two adverts in PROTOCOL.md.
demo() {
    local npub author name event now
    npub=$(status | jq -er '.npub')
    author=$(nak decode "$npub")
    [[ $(nak key public < "$dir/fips.key") == "$author" ]] || {
        echo "The lab key does not match the running FIPS node." >&2
        exit 1
    }

    for name in Chat Wiki; do
        # Give the two adverts different created_at values.
        if [[ $name == Wiki ]]; then sleep 1; fi
        now=$(date +%s)
        event=$(NOSTR_SECRET_KEY="$(<"$dir/fips.key")" nak event -k 37196 -c '' --created-at "$now" \
            -t d=https:tcp:443 -t s=https -t 'port=443;tcp' -t scheme=https \
            -t "path=/${name,,}/" -t "name=$name" -t "expiration=$((now + 3600))" \
            "$relay" </dev/null)
        nak req -k 37196 -a "$author" -d https:tcp:443 "$relay" </dev/null |
            jq -se --argjson sent "$event" '. == [$sent]' >/dev/null || {
                echo "Expected only the $name advert at https:tcp:443." >&2
                exit 1
            }
        echo "Verified $name (/${name,,}/) on the relay."
    done
}

watch_adverts() {
    nak req --stream -k 37196 "$relay" </dev/null | jq --unbuffered -r '
        def tag($key): first(.tags[] | select(.[0] == $key) | .[1]) // "-";
        [(.created_at | todate), .pubkey[:8], tag("d"), tag("name"), tag("path")] | @tsv'
}

case "$1" in
    up)      start ;;
    status)  status | jq '{npub, state, peer_count, persistent}' ;;
    demo)    demo ;;
    watch)   watch_adverts ;;
    adverts) nak req -k 37196 "$relay" </dev/null | jq . ;;
    *)       echo "Usage: just lab [up|status|demo|watch|adverts]" >&2; exit 2 ;;
esac
