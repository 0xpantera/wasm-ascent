FROM rust:1.88.0 AS builder

RUN USER=root cargo new --bin hallo_host
WORKDIR /hallo_host

# copy the Cargo.toml to get the dependencies
COPY hallo_host/Cargo.toml Cargo.toml

# run build to cache deps
RUN cargo build --release
RUN rm src/*.rs

# copy source code
COPY hallo_host/src src

# build your application
RUN rm target/release/deps/hallo_host*
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /hallo_host/target/release/hallo_host hallo_host

ENTRYPOINT ["./hallo_host"]
