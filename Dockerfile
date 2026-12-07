# 1) Compilation : CSS, JS, polices et contenu sont embarqués dans le binaire
FROM rust:1-bookworm AS builder
WORKDIR /usr/src/homelab
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY assets ./assets
COPY content ./content
RUN cargo build --release --bin arthur-homelab

# 2) Image d'exécution minimale, sans shell ni outil
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/src/homelab/target/release/arthur-homelab /usr/local/bin/arthur-homelab
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/arthur-homelab"]
