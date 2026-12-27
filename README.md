# An unchanged copy of one Horizon build

[Horizon](https://github.com/horizon-rust/horizon) `nightly-2026-12-25-0342a42` for Linux, and the source code it was built from. Horizon stops
offering old builds after a few days, and the checks in this project are made for this one. We changed nothing in it and didn't make it.

Horizon is released under the GNU LGPL, version 3 or later: see `LICENSE`, `LICENSES/` and `THIRD_PARTY_NOTICES.md`.

The files are in pieces, because GitHub takes at most 100 MB a file. To put them together and check them:

```text
cat horizon-linux-x86_64.tar.gz.? > horizon-linux-x86_64.tar.gz
cat horizon-source.tar.gz.? > horizon-source.tar.gz
sha256sum -c SHA256SUMS
```

There are no Minecraft files in it. Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
