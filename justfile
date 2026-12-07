set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

export RUST_MIN_STACK := "8388608"

# Format the entire workspace using rustfmt.toml (imports_granularity = "Item").
fmt:
    cargo fmt --all

# Verify formatting without modifying files (CI gate).
fmt-check:
    cargo fmt --all -- --check

# Scoped mechanical Clippy autofix for a single crate.
fix crate:
    cargo clippy -p {{crate}} --all-targets --fix --allow-dirty --allow-staged

# Workspace Clippy check (warnings denied).
clippy:
    cargo clippy --workspace --all-targets --no-deps -- -D warnings

# Clippy check including GPUI headless test-support targets.
clippy-ui:
    cargo clippy -p pathfinder-app --all-targets --features test-support --no-deps -- -D warnings

# Run tests for a single crate with nextest.
test-pkg crate *args:
    cargo nextest run --profile local -p {{crate}} {{args}}

# Run the workspace library and Git integration tests with nextest.
test:
    cargo nextest run --profile local --workspace

# Run headless GPUI UI tests with nextest.
test-ui *args:
    cargo nextest run --profile local -p pathfinder-app --features test-support {{args}}

# Check dependency licenses, sources, bans, and advisories.
deny:
    cargo deny check

# Detect unused dependencies across the workspace.
shear:
    cargo shear

# Regenerate the checked-in AppSettings JSON schema fixture.
write-config-schema:
    cargo run -p pathfinder-core --bin write_config_schema -- docs/schemas/settings.schema.json

# Build the clean production release binary (without test-support).
build-release:
    cargo build --release --package pathfinder-app --locked

# Run all static analysis, supply-chain, and test gates.
check-all: fmt-check clippy clippy-ui deny shear test test-ui
