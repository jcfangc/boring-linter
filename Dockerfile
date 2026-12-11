FROM rust:1.92-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates git \
    && apt-get clean \
    && find /var/lib/apt/lists -mindepth 1 -delete
COPY --from=build /build/target/release/boring-linter /usr/local/bin/boring-linter
ENV HOME=/tmp
WORKDIR /work
ENTRYPOINT ["/usr/local/bin/boring-linter"]
