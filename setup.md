# Rust web server on Render.com

## Create Rust project
``bash
cargo new rust-render
cd rust-render
``

## Project structure
```
rust-render/
├── src/
│   └── main.rs
├── Cargo.toml
└── render.yaml
```

## Cargo.toml

```toml
[package]
name = "rust-render"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```


## 1. Update package list
``bash
sudo apt update
``

## Start locally
``bash
cargo run
localhost:10000
``

## Dockerfile

```Dockerfile
# ---- Build stage ----
FROM rust:1.76 as builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

COPY src ./src
RUN cargo build --release

# ---- Runtime stage ----
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/rust-render /app/rust-render

EXPOSE 10000
CMD ["./rust-render"]

```
