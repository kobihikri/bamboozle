---
name: ureq
description: How this repository fetches a vendor's catalogue over HTTPS with the ureq crate — the pinned version and features, the timeout and size limit every fetch carries, and the one module allowed to call it. Use before touching crates/bamboozle-catalogue/src/site*.rs or the ureq dependency.
---
# ureq — fetching a vendor's catalogue, and nothing else

`ureq` is a blocking HTTP client. The catalogue reads one JSON index and a handful of small
preset files from a vendor's public site: no sign-in, no cookies, nothing sent but the request.

**Pinned:** `ureq` 3.6.1, `default-features = false`, `features = ["rustls"]`. Its manifest
states `rust-version = "1.85"`. The maintainers "do not consider MSRV changes to be breaking for
the purposes of semver", so a minor update is read before it is taken.

## Rules

1. **Every fetch carries a total time limit.** `timeout_global` "Defaults to `None`", and of the
   timeouts "All limits default to `None` except `await_100`". A silent server would hold the
   command for ever, so the agent is built with `timeout_global(Some(..))`: "Max total duration
   for the entire operation."
2. **Every body is read under an explicit size limit.** The body is read with
   `body_mut().with_config().limit(bytes).read_to_vec()`. `with_config()` "starts with a limit
   of `u64::MAX` (unlimited)", so it is never used without `.limit(..)`; `as_reader` and
   `into_reader` are not used at all: "Reader is not limited by default."
3. **A 4xx or 5xx answer is a refusal, not a body.** `http_status_as_error` "Defaults to
   `true`", so such an answer arrives as `Err(Error::StatusCode(..))`. That default is kept, and
   the refusal names the path that was asked for.
4. **HTTPS only for an HTTPS address.** `https_only` is "Whether to limit requests (including
   redirects) to https only" and "Defaults to `false`"; it is turned on whenever the catalogue's
   address is an `https` one, so a redirect cannot move a fetch to plain HTTP.
5. **The 3.x API only.** 3.0 was a "Ground up rewrite based on the http crate API" that removed
   the "pub-field config structs in favor of builders". A snippet that does not build an agent
   from `Agent::config_builder()` is a 2.x snippet.
6. **No default features.** The defaults are `rustls` and `gzip`. The index is small and is
   fetched uncompressed; `json`, `cookies` and the proxy features stay off.

## Failure modes the sources name

- Certificates: "By default, ureq uses Mozilla's root certificates via the webpki-roots crate",
  a bundle fixed at build time. A user behind a network that re-signs TLS is refused; the
  `platform-verifier` feature is the documented way to the system's own store, not taken here.
- TLS: "By default, ureq uses the rustls crate with the aws-lc-rs cryptographic provider."
  That provider is built from C and assembly; what each release platform needs to build it is
  shown by building there, not by these sources.
- Proxy settings are read from `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` for a default
  configuration; whether an agent built from `config_builder()` reads them is not stated.
- A server's `Content-Length` is not to be trusted: "A bad server might set `Content-Length` to
  one thing and send something else." The limit of rule 2 is what bounds a body.

## The seam

`ureq::` is called only from `crates/bamboozle-catalogue/src/site*.rs`, behind the `CatalogueSource`
port `bamboozle-preset` declares. `scripts/check-ureq.sh` holds that, the pinned feature set, and that
the seam sets a total time limit and a body limit and never takes an unlimited reader.

## Not established by the sources read

Which error a body past its limit returns, and whether a redirect from HTTPS to HTTP is followed
when `https_only` is off. The fixtures of `crates/bamboozle-catalogue/tests/site_catalogue.rs` hold the
first; rule 4 makes the second moot.

## Sources

- https://docs.rs/ureq/3.6.1/ureq/ — the TLS default, root certificates, the MSRV policy, the agent example
- https://docs.rs/ureq/3.6.1/ureq/config/struct.ConfigBuilder.html — `timeout_global`, `http_status_as_error`, `https_only`, redirects, proxy
- https://docs.rs/ureq/3.6.1/ureq/config/struct.Timeouts.html — every timeout's default
- https://docs.rs/ureq/3.6.1/ureq/struct.Body.html — the 10MB default of the `read_to_*` calls, the unlimited readers
- https://docs.rs/ureq/3.6.1/ureq/struct.BodyWithConfig.html — `limit`, and the unlimited start of `with_config()`
- https://docs.rs/crate/ureq/latest/source/Cargo.toml — the feature map and `rust-version`
- https://raw.githubusercontent.com/algesten/ureq/main/CHANGELOG.md — the 3.0 rewrite, the aws-lc-rs default since 3.6.0
