# Rust Chat

Rust Chat is a real-time, room-based chat app with a Rust backend, a React client, and Caddy in Docker.

## Stack

| Layer | Technology | Role |
| --- | --- | --- |
| Language | Rust 2024 edition | Async HTTP and WebSocket server |
| HTTP | axum 0.8.9 (`ws`), tower-http | Routes, CORS, WebSocket upgrades |
| Runtime | tokio 1.54.1 | Tasks, TCP listener, locks, broadcast channels |
| Database | SQLite with sqlx 0.9.0 | Users, rooms, members, messages |
| Auth | jsonwebtoken 11, bcrypt, axum-extra | JWT in an HTTP-only `token` cookie |
| Logging | tracing, tracing-subscriber | Structured logs |
| UI | React 19, TypeScript 6 | Components and typed client code |
| Routing | TanStack Router 1.170 | File-based routes, loaders, redirects |
| Tooling | Vite 8, Bun | Dev server, build, package management |
| Styling | Tailwind CSS 4 via `@tailwindcss/vite` | Utility classes |
| Feedback | react-hot-toast | Toast notifications |
| Proxy | Caddy 2 | TLS, static files, `/api` and `/ws` proxy |
| Deployment | Docker Compose | Frontend, backend, proxy services |

## Backend

Server code lives in `server/src`. `main.rs` builds the axum router and binds `HOST:PORT`, default `0.0.0.0:3001`.

- `POST /api/register`, `POST /api/login`, `POST /api/logout`, `GET /api/me`: account auth
- `POST /api/rooms`, `GET /api/rooms/my`, `GET /api/rooms/{room_id}`, `POST /api/rooms/join`: room management
- `GET /ws/{room_id}`: WebSocket upgrade after JWT and membership checks

`db.rs` creates the SQLite pool and four tables: `users`, `rooms`, `room_members`, `messages`. Room state stays in memory in a `Mutex` behind an `Arc`.

`handlers/ws.rs` holds a broadcast channel per room. It sends the last 50 messages on join, then relays chat, typing, edit, and delete events. Message writes keep 50 rows per room and delete rows older than 7 days.

## Frontend

Client code lives in `client/src`, built by Vite and served as a static SPA. `main.tsx` mounts `RouterProvider`. Routes in `src/routes` generate `routeTree.gen.ts` through `@tanstack/router-plugin`.

| Route | Purpose |
| --- | --- |
| `/login`, `/register` | Account auth |
| `/rooms` | Room list |
| `/rooms/create` | Create a room |
| `/rooms/join` | Join with an invite code |
| `/chat/$roomId` | Chat, online users, typing, edit, delete |

Route loaders fetch room data. `beforeLoad` redirects anonymous users to `/login`.

The WebSocket client opens `/ws/{roomId}` with the session cookie. It reconnects with exponential backoff up to 30 seconds. Handlers render messages, online users, typing indicators, and edit and delete actions.

## Deployment

`docker-compose.yaml` defines three services: `frontend`, `backend`, `caddy`.

Caddy 2 listens on ports 8080 and 443. It serves the built `dist` files and proxies `/api/*` and `/ws/*` to `backend:3001`. `caddy/Caddyfile` uses `tls internal` for local HTTPS.

Multi-stage Dockerfiles build the client with `oven/bun` and the server with `rust:1.99-alpine`. Both run on `alpine:3.24`.

The Caddyfile hardcodes `localhost`. The `DOMAIN` variable reaches the container, but the config does not read it.

## Configuration

The backend reads these variables from `.env`:

| Variable | Purpose |
| --- | --- |
| `HOST` | Bind address, default `0.0.0.0` |
| `PORT` | Bind port, default `3001` |
| `DATABASE_URL` | SQLite path, default `sqlite:chat.db?mode=rwc` |
| `JWT_SECRET` | Signs and verifies JWTs |
| `FRONTEND_ORIGIN` | Allowed CORS origin, default `http://localhost:3000` |

## Run locally

Full stack:

```sh
docker compose up --build
```

Frontend and backend without Docker:

```sh
cd client
bun install
bun run dev
```

```sh
cd server
cargo run
```

The dev client runs on port 3000. The backend allows that origin by default.
