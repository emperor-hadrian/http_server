# Simple HTTP Server

## Command line

Command line arguments: `cargo run -- ip:[...] port:[...] http_root_dir:[...]`

All are optional and default to: Machine's local IP address, port 80, and "" for the root dir which uses the current directory for HTTP root.

WARNING: If http_root_dir is an empty string the webserver will use the machine's filesystem root.

## Use as library in another rust

See `spawn_server()` in `src/lib.rs`