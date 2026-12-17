FROM rust:bookworm AS builder

WORKDIR /app

COPY . .

RUN cargo build --release --locked

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/rust-cicd .

CMD ["./rust-cicd"]