# Release signing

Steam Monitor uses an Ed25519 detached signature over the exact bytes of
`SHA256SUMS`. The signature file is named `SHA256SUMS.sig`.

The maintainer generates the key locally. Never commit, upload, paste,
or store the private key in GitHub Actions logs. Keep a secure offline
backup; losing the key requires an explicit trust-key rotation.

The public key is intended to be pinned in the application at build
time. Until that integration is complete, current experimental versions
only enforce checksums, not signatures.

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
untrusted download is not an independent trust anchor. Existing unsigned
test releases need an explicit migration plan; never silently downgrade
verification to checksums when a signature is absent or invalid.
