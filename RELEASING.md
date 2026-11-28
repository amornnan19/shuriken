# Releasing Shuriken

Shuriken does not self-update or download release binaries. Releases are built from source:

```bash
cargo build --profile selfdev -p shuriken --bin shuriken   # development build
cargo install --path .                                    # local install
```

Immutable binaries live in `~/.shuriken/builds/versions/<version>/shuriken`.
There are no installers or update channels.
