FROM rust:1.99-slim-trixie AS build
WORKDIR /app
# Dependencies first, so rebuilds after a code change reuse this layer.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs && cargo build --release && rm -rf src
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release

FROM debian:trixie-slim
WORKDIR /app
COPY --from=build /app/target/release/mnemosyne /usr/local/bin/mnemosyne
COPY data/musee.json ./data/musee.json
COPY web ./web
ENV PORT=3000 VOTES_PATH=/data/votes.json
EXPOSE 3000
CMD ["mnemosyne"]
