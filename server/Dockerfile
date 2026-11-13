# --- Build stage -----
FROM rust:1.99-alpine AS builder 

RUN apk add --no-cache musl-dev openssl-dev openssl-libs-static pkgconfig

WORKDIR /app
#  Cache dependencies 
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs 
RUN cargo build --release
RUN rm -rf src 

# Real source 
COPY src ./src 
RUN touch src/main.rs && cargo build --release 

# Prepare writable data directory for the distroless nonroot user
# RUN mkdir -p /data && chown 65532:65532 /data

# --- Runtime stage --- 
FROM alpine:3.24 

RUN apk add --no-cache ca-certificates

WORKDIR /app 

COPY --from=builder /app/target/release/server /app/server

# COPY --from=builder --chown=65532:65532 /data /data

ENV HOST=0.0.0.0
ENV PORT=3001
ENV DATABASE_URL=sqlite:/data/chat.db?mode=rwc
ENV FRONTEND_ORIGIN=http://localhost
ENV RUST_ENV=production

EXPOSE 3001
# USER nonroot:nonroot

CMD ["/app/server"]
