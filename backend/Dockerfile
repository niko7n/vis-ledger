# Prepare recipe (speed up rust build)
FROM rust:1.94.0-slim as chef
RUN cargo install cargo-chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Build dependencies
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# Build app
COPY . .
RUN cargo build --release

# Run
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/vis-ledger-backend .

EXPOSE 3000
CMD ["./vis-ledger-backend"]
