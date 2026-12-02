# Might now work, see <https://github.com/rust-lang/rustc_codegen_cranelift/issues/1707>
run-cranelift *FLAGS:
	CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift cargo run -Zcodegen-backend {{FLAGS}}

run *FLAGS:
	RUST_LOG=info,dreamgame=debug,mini_udp=debug,wgpu_hal=off cargo run -p dreamgame_game \
		-- {{FLAGS}}

run-trace *FLAGS:
	RUST_LOG=info,dreamgame=debug,mini_udp=trace,wgpu_hal=off cargo run -p dreamgame_game \
		-- {{FLAGS}}

run-on-server *FLAGS:
	just run --addr 72.61.104.16 --no-fake-unreliability {{FLAGS}}

serve *FLAGS:
	RUST_LOG=info,dreamgame=debug,mini_udp=debug cargo run -p dreamgame_server -- {{FLAGS}}

serve-trace *FLAGS:
	RUST_LOG=info,dreamgame=debug,mini_udp=trace cargo run -p dreamgame_server -- {{FLAGS}}

serve-release *FLAGS:
	RUST_LOG=info,dreamgame=debug,mini_udp=debug cargo run -p dreamgame_server \
		--release \
		--no-default-features \
		-- {{FLAGS}}

ci-check:
	cargo +nightly fmt -- --config error_on_line_overflow=true --check && cargo clippy

test:
	cargo test
