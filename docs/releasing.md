# Releasing

Releases are built by GitHub Actions ([release.yml](../.github/workflows/release.yml)) from a tag,
never on a personal machine.

One-time setup:

1. Create the update signing key (keep the password):
   `npx tauri signer generate -w ~/.tauri/rusty-mfd.key` (in `ui/`, after `npm ci`).
2. Put the private key (the contents of `rusty-mfd.key`) and its password into the repository
   secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and the public
   key (`rusty-mfd.key.pub`) into `plugins.updater.pubkey` in
   [app/tauri.conf.json](../app/tauri.conf.json).
3. Back the key up somewhere safe. **If it is lost, installed copies can no longer update**;
   everybody would have to reinstall by hand.

Each release:

1. Raise `version` in `[workspace.package]` of [Cargo.toml](../Cargo.toml) (the only place), commit.
2. `git tag -a v0.2.0 -m "What changed"` and `git push origin v0.2.0`. The tag message becomes
   the release notes.
3. The workflow builds Windows and Linux, signs the updates (installer, AppImage and the portable
   zip and tar.gz, each bound to the version) and creates a **draft** release with
   fixed file names, `latest.json` and `SHA256SUMS.txt`.
4. Check the draft and publish it. Only a published release reaches the installed copies.

A manual run of the workflow (*Actions › Release › Run workflow*) is a dry run: it builds the
packages as workflow artifacts without making a release.
