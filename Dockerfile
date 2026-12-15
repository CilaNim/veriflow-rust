FROM rust:1.83-slim AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY backend/Cargo.toml backend/Cargo.toml
COPY frontend/Cargo.toml frontend/Cargo.toml
COPY frontend/build.rs frontend/build.rs

# Pre-cache dependencies
RUN mkdir -p backend/src frontend/src && \
    echo "pub fn placeholder() {}" > backend/src/lib.rs && \
    echo "fn main() {}" > backend/src/main.rs && \
    echo "fn main() {}" > frontend/src/main.rs && \
    cargo build --release --manifest-path backend/Cargo.toml || true

COPY backend/ backend/
RUN touch backend/src/lib.rs backend/src/main.rs && \
    cargo build --release --manifest-path backend/Cargo.toml

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/veriflow-backend /usr/local/bin/veriflow-backend

ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=8000
EXPOSE 8000

CMD ["veriflow-backend"]
