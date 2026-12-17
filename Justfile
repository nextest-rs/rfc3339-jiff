set positional-arguments

# Nightly toolchain used for cargo-sync-rdme.
nightly_toolchain := "nightly-2026-09-30"

# Note: help messages should be 1 line long as required by just.

# Print a help message.
help:
    just --list

# cargo-hack skips combinations where one feature turns on another, but not for
# features passed with `--features`. `std` turns on `alloc`, so without this
# exclusion, each run would be repeated with `alloc` added.

# Run `cargo hack --feature-powerset` on crates, always with the `std` feature
powerset *args:
    NEXTEST_NO_TESTS=pass cargo hack --feature-powerset --features std --exclude-features alloc --ignore-unknown-features --workspace "$@"

# `proptest1` is excluded because we don't support no-std builds with it. (Long
# story...)

# Run `cargo hack --feature-powerset` on rfc3339-jiff, never with the `std` feature
powerset-no-std *args:
    NEXTEST_NO_TESTS=pass cargo hack --feature-powerset --exclude-features default,std,proptest1 -p rfc3339-jiff "$@"

# Generate README.md files using `cargo-sync-rdme`.
generate-readmes:
    cargo +stable sync-rdme --toolchain {{nightly_toolchain}} -p rfc3339-jiff --all-features

# The fuzz crate is its own workspace, so we have to update it as part of the
# pre-release hook.

# Update generated files for a release (run by cargo-release as its pre-release hook)
pre-release: generate-readmes
    cargo update --manifest-path fuzz/Cargo.toml -p rfc3339-jiff

# Without -Zrustdoc-map, links to jiff only work if cargo happens to finish
# jiff's docs before rendering ours. Sadly, with --no-deps, the ordering isn't
# guaranteed, resulting in links sometimes being rendered as plain text.

# Build docs for crates and direct dependencies
rustdoc *args:
    @cargo tree --depth 1 -e normal --prefix none --workspace --all-features \
        | gawk '{ gsub(" v", "@", $0); printf("%s\n", $1); }' \
        | xargs printf -- '-p %s\n' \
        | RUSTC_BOOTSTRAP=1 RUSTDOCFLAGS="${RUSTDOCFLAGS:-} --cfg=doc_cfg" xargs cargo doc -Zrustdoc-map --no-deps --all-features {{args}}
