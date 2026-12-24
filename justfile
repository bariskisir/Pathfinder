run:
    cargo run --locked

test:
    cargo test --locked

check:
    cargo fmt --check
    cargo clippy --locked --all-targets --no-deps -- -D warnings

build:
    cargo build --release --locked

write-config-schema:
    cargo run --locked -- --write-config-schema docs/schemas/settings.schema.json
