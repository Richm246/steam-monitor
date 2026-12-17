# Release signing

Steam Monitor uses an Ed25519 detached signature over the exact bytes of
`SHA256SUMS`. The signature file is named `SHA256SUMS.sig`.

The maintainer generates the key locally. Never commit, upload, paste,
or store the private key in GitHub Actions logs. Keep a secure offline
backup; losing the key requires an explicit trust-key rotation.

From v0.9.6, the public key is pinned at build time from
`resources/release-signing-public.pem`. The graphical updater and
rollback verify the detached signature before trusting package hashes.
Copied installation commands also use the pinned key. Missing or
invalid signatures are fatal; no checksum-only fallback is allowed.

## Publishing an experimental build

Use the reviewed local `packaging/publish-test-release.sh` script with
an explicit successful workflow run ID and its expected full commit SHA:

```bash
bash packaging/publish-test-release.sh RUN_ID EXPECTED_COMMIT
```

The publisher checks the repository, workflow, branch, result and commit;
reads the version and changelog from that exact commit; verifies the
package checksums and Debian metadata; and requests explicit approval.
It signs locally using the encrypted key in the maintainer’s configuration
directory and verifies against the pinned key before publishing a pre-release.
Existing tags are refused. It cannot publish a stable release. The private
key stays on the maintainer’s computer. This is local release automation,
not unattended signing on GitHub Actions. Review the source before installing
or updating the local publisher.

## Promoting the first stable release

Build and sign v1.0.0 as a pre-release while the repository remains private.
Test those exact signed package bytes; do not rebuild or replace them for
promotion. After the maintainer has reviewed the repository history, approved
the launch and confirmed the release tag points to the reviewed commit, use
GitHub's release editor to remove the pre-release flag and mark it latest.
Changing repository visibility is a separate explicit maintainer decision.
Do not promote an untested or unsigned build.

Future experimental 1.x releases need a channel-aware recovery policy
before distribution; the initial stable series excludes 0.x recovery,
but the signature currently authenticates package bytes rather than
GitHub's mutable pre-release flag.

## Signing a build

Download the artifact for the exact reviewed successful workflow run.
Verify the manifest and package version. Run:

```bash
bash packaging/sign-release.sh VERSION PACKAGE_DIR PRIVATE_KEY PUBLIC_KEY
```

The script checks the three expected package filenames, compares their
hashes against the original build manifest, checks that the supplied
public key corresponds to the private key, signs the manifest, then
verifies the signature. Publish the signature with the unchanged
manifest and packages. Do not sign arbitrary downloaded release files.

Verification on a machine with a trusted copy of the public key:

```bash
openssl pkeyutl -verify -rawin -pubin -inkey release-signing-public.pem \
  -in SHA256SUMS -sigfile SHA256SUMS.sig
sha256sum --strict -c SHA256SUMS
```

Both commands must succeed. A public key obtained from the same
untrusted download is not an independent trust anchor. For the one-time migration from unsigned v0.9.5, verify the signed
v0.9.6 artifact independently using the locally generated trusted key
before installing it. Older recovery files remain on disk but versions
below v0.9.6 cannot be restored through the new graphical updater.
Subsequent signed upgrades retain the previous signed package and
manifest for offline rollback. From v0.9.8, graphical recovery requires
v0.9.7 or newer to avoid removing the hardened installer.

This protects against tampered release files, not a compromised signing
key, trusted build environment, or local account. From v0.9.7 the Debian graphical installer verifies twice: as the desktop
user before requesting authentication, then inside a root-owned private
staging directory. The installed helper receives only a bounded stream
and an explicit operation and numeric version. It verifies the pinned
signature, exact package hash, metadata and installed version before
invoking APT with fixed options. It is not setuid and still requires
administrator authorisation. Manual copied commands verify as the
calling user and do not use this helper. The update and rollback cycle has been exercised on the maintainer's
Pop!_OS desktop. This is not an independent security audit.
