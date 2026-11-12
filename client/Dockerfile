# ---- Build stage ----
FROM oven/bun:1.4-debian AS builder

WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile

ARG VITE_WS_TOKEN
ARG VITE_API_URL

# Expose them as environment variables during the build step
ENV VITE_WS_TOKEN=${VITE_WS_TOKEN}
ENV VITE_API_URL=${VITE_API_URL}

COPY . .
RUN bun run build

# ---- Final stage ----
FROM alpine:3.24

WORKDIR /app
COPY --from=builder /app/dist /app/dist

# keep container alive so volume stays populated
CMD ["sleep", "infinity"]
