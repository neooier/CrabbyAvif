# How to contribute

We'd love to accept your patches and contributions to this project.

## Checking registry packages locally

Use a recent stable Cargo with workspace packaging support. Run from a clean
checkout with libclang and the native development libraries discoverable by
pkg-config. Cargo verifies extracted archives, so libraries built only under
`sys/` in the checkout are unavailable to those builds.

For a dav1d-only check:

```sh
cargo package --workspace --no-default-features --features crabby-avif/dav1d
python3 tools/test_registry.py
```

For the default features, also provide libyuv, libpng and libsharpyuv:

```sh
cargo package --workspace
python3 tools/test_registry.py --defaults
```

Use `--workspace` so Cargo can resolve all eight private bindings during
verification, including optional ones that are not yet on crates.io. The script
uses Cargo's staging index under `target/package/tmp-registry`, checks archive
hashes, and points sibling entries at a temporary file registry. A separate
consumer installs the unchanged archives by version and decodes a five-frame
sample. Other dependencies are still resolved on crates.io. No upload endpoint
or registry credentials are required.

## Before you begin

### Sign our Contributor License Agreement

Contributions to this project must be accompanied by a
[Contributor License Agreement](https://cla.developers.google.com/about) (CLA).
You (or your employer) retain the copyright to your contribution; this simply
gives us permission to use and redistribute your contributions as part of the
project.

If you or your current employer have already signed the Google CLA (even if it
was for a different project), you probably don't need to do it again.

Visit <https://cla.developers.google.com/> to see your current agreements or to
sign a new one.

### Review our community guidelines

This project follows
[Google's Open Source Community Guidelines](https://opensource.google/conduct/).

## Contribution process

### Code reviews

All submissions, including submissions by project members, require review. We
use GitHub pull requests for this purpose. Consult
[GitHub Help](https://help.github.com/articles/about-pull-requests/) for more
information on using pull requests.
