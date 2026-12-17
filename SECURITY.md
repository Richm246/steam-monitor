# Security

## Supported versions

Steam Monitor 1.x is the supported release series.
Earlier 0.x versions were experimental development builds.

## Release verification

All supported release packages require a valid Ed25519
signature and matching SHA-256 checksum.

See docs/release-signing.md for the verification process.

## Known dependency advisories

The v1.0.0 dependency audit performed on 17 December 2026
reported no vulnerability errors and ten warnings:
eight unmaintained dependencies and two unsoundness advisories.

The two memory-safety advisories concern upstream dependencies:

- RUSTSEC-2026-0253: lru 0.16.4
- RUSTSEC-2026-0186: memmap2 0.8.0

Initial source inspection did not identify use of the
affected operations in the inspected upstream code.
Complete reachability has not been established.

These advisories remain under review.

## Security limitations

Steam Monitor uses Steam's unofficial local CEF debugging
interface. Never expose this interface to the network.

Release signing does not protect against a compromised
signing key, build environment or local account.

The project has not undergone an independent security audit.
