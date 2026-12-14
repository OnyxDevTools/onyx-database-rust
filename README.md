# onyx-database-rust
Rust Client SDK for onyx.dev database 

## Image chat over HTTP

Set `ONYX_DATABASE_ID`, `ONYX_DATABASE_API_KEY` and `ONYX_DATABASE_API_SECRET` on your server. Run the [Rust example](examples/vision.rs) using `cargo run --example vision` for a public photo or `cargo run --example vision -- room.jpg` for a Base64 JPEG. This example calls Onyx directly and requires no published Onyx crate.
