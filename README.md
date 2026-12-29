# An unchanged copy of one Horizon build

`nightly-2026-12-29-fbf1ec3` for Linux, by the [Horizon project](https://github.com/horizon-rust/horizon) (LGPL-3.0-or-later, see `LICENSE`), with its source code from the
same release. Horizon stops offering old builds, and the test runs in [horizon-mod-checks](https://github.com/scaileflorida/horizon-mod-checks) need this one.
Nothing in it was changed. There are no files of Minecraft in it.

GitHub takes no files this big, so both are cut in pieces. To put them together: `cat horizon-linux-x86_64.tar.gz.* > horizon-linux-x86_64.tar.gz` and `cat horizon-source.tar.gz.* > horizon-source.tar.gz`,
then `sha256sum -c SHA256SUMS`. Not made or approved by the Horizon project.
