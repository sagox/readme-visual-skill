FROM rust:1-slim AS builder
WORKDIR /src
COPY Cargo.toml ./
COPY crates ./crates
RUN cargo build --release --bin readme-visual-skill

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/readme-visual-skill /usr/local/bin/readme-visual-skill
USER nobody
ENTRYPOINT ["readme-visual-skill", "mcp"]
