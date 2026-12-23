# Build in the full Rust image, then copy only the binary into a slim image of
# the same Debian release (trixie), so the C library versions match.
FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p spindrift-node

FROM debian:trixie-slim
COPY --from=build /src/target/release/spindrift-node /usr/local/bin/
ENTRYPOINT ["spindrift-node"]
