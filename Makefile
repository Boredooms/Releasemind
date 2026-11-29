dev:
	docker compose up -d
	cargo run -p control-plane

test:
	cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace

