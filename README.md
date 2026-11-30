# SigmaOS-coreutils

Core userland utility library for SigmaOS.

- `human_size` — IEC human-readable byte sizes
- `split_path` / `join_normalized` — path manipulation
- `read_text` / `count_lines` / `path_size` — file helpers
- `expand_tilde` / `valid_filename` — input sanitization

## Usage

```rust
use sigmaos_coreutils::{human_size, count_lines};

println!("{}", human_size(5 * 1024 * 1024)); // "5.0 MiB"
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy
cargo fmt
```

## See Also

- [SigmaOS-busybox](../SigmaOS-busybox/README.md) — busybox multicall binary
- [SigmaOS-system-tools](../SigmaOS-system-tools/README.md) — system utilities
