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

1. Raise `version` (see [Version numbers](#version-numbers)) in `[workspace.package]` of [Cargo.toml](../Cargo.toml) (the only place), commit.
2. `git tag -a v1.1.0 -m "What changed"` and `git push origin v1.1.0`. The tag message becomes
   the release notes.
3. The workflow builds Windows and Linux, signs the updates (installer, AppImage and the portable
   zip and tar.gz, each bound to the version) and creates a **draft** release with
   fixed file names, `latest.json` and `SHA256SUMS.txt`.
4. Check the draft and publish it. Only a published release reaches the installed copies.

A manual run of the workflow (*Actions › Release › Run workflow*) is a dry run: it builds the
packages as workflow artifacts without making a release.

## Version numbers

Since 1.0.0: `major.minor.patch`, seen from the user's side.

| Part | When | Examples |
|---|---|---|
| Patch (1.0.**2**) | Only fixes, nothing new to discover | A wrong reading, a translation error, an adjustment to a game patch |
| Minor (1.**1**.0) | A new feature, or behaviour that noticeably changes | A new display, a new language, starting in the system's language |
| Major (**2**.0.0) | Users have to do something themselves, or lose something | Settings are not carried over, a platform is dropped, phones must be paired again |

- The biggest change decides: five fixes and one new feature make a minor release. The parts after
  the raised one go back to 0 (1.0.1 → 1.1.0).
- 1.9.0 is followed by 1.10.0, not by 2.0.0. The updater compares the numbers correctly.
- Changes to the website or the documentation alone need no release.

When in doubt, look at the release notes: anything listed as new or changed makes it at least a
minor release, only fixes make a patch.
