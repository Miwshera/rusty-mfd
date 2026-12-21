# Code signing

Status: **Windows releases are not code-signed** (no Authenticode certificate). Windows
SmartScreen therefore warns when a new download is started; see [Install](README.md#install).

What protects you anyway:

- **Transparent builds**: every release is built by GitHub Actions from a public tag with the
  public workflow [.github/workflows/release.yml](.github/workflows/release.yml); nothing is
  built on a personal machine.
- **Checksums**: every release lists the SHA-256 of each file in `SHA256SUMS.txt`.
- **Signed updates**: the update files (installer, AppImage and the bare program for portable
  copies) are signed with this project's own update key (minisign), bound to the release
  version. The app installs an update only if that signature matches, so a tampered or older
  file is rejected.

Whether and how Authenticode signing comes later is open.
