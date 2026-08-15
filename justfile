# Pre-commit hooks setup
[group("setup")]
pre-commit-install:
    prek install --hook-stage commit-msg
    prek install-hooks

changelog:
    git cliff --output CHANGELOG.md

# Changelog for specific tag
changelog-tag TAG:
    git cliff --tag {{ TAG }} --output CHANGELOG.md

# Preview changelog (without writing)
changelog-preview:
    git cliff

apau:
    cargo run --bin apau -- -c assets/configs/default.toml

test:
    cargo test -- --nocapture
