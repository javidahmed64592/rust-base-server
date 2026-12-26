# Rust Base Server

A GitHub template for Rocket servers, with a SQLite database and a React frontend. It has no login: rocket-auth-server handles it in front of the site, as for python-template-server.
[rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server) was made from it. Repository files such as the CI workflows come from [template-rust](https://github.com/javidahmed64592/template-rust). Projects have their own copies, so copy changes across by hand.
The workflows use the shared actions in [actions-template-rust](https://github.com/javidahmed64592/actions-template-rust) at `@main`, so change what a job does there.

## Layout

- `src/lib.rs` - `build()`, which puts the server together, serves the frontend, and reads `Settings`
- `src/main.rs` - Loads `.env` and starts the server
- `src/api.rs` - The application's endpoints, with `/auth_enabled` and an example
- `src/db.rs` - The application's database
- `tests/server.rs` - Tests that send requests to the whole server
- `frontend/` - The home page (Vite, React, TypeScript and MUI), built into `static/`
- `docs/maintenance_guide.md` - Development guide, included in the published documentation

## Rules That Are Easy to Break

- **There is no login here.** Every endpoint is open to anyone who can reach the server. Behind rocket-auth-server, nginx checks the login and answers `/api/logout`. `ROCKET_AUTH_ENABLED` only shows the log out button.
- **nginx doesn't pass the username on,** so endpoints can't tell who is asking.
- **`docker-compose.yml` must not publish ports.** The container joins the external `authnet` network, so nginx is the only way in. A published port skips the login. `docker-compose.dev.yml`, for local development and CI only, publishes it on `127.0.0.1`, makes `authnet` a private network and hides the log out button. The Docker CI workflow uses it through `COMPOSE_FILE`.
- **Settings belong in `.env`,** not `Rocket.toml`, which is committed. It only holds the default database location.
- **Route ranks matter.** The API comes first, then 404 for unknown `/api` addresses, then files, then the frontend for everything else.
- **Both Docker stages use the same Debian release.** A newer one for the build can need a C library that the runtime image doesn't have.
- **The job names in `.github/workflows/` are required checks on GitHub,** and the same in every Rust repository. Renaming one blocks every pull request. The rulesets are in [actions-template-rust](https://github.com/javidahmed64592/actions-template-rust).
- **`.github/workflows/release.yml` is generated.** Change `dist-workspace.toml` and run `dist generate` instead of editing it.
- **The IDs in `Cargo.toml` and `wix/main.wxs` must match,** and every project needs its own. Windows treats applications with the same IDs as one application.

## Commands

```sh
cargo run                                           # Start the server on http://localhost:8000
cargo test                                          # Run tests
cargo clippy --all-targets -- -D warnings           # Linting
cargo fmt                                           # Formatting
cargo deny check                                    # Check dependencies
dist generate --check                               # Check that the release workflow is up to date
docker compose up --build -d                        # Build and start in Docker, on rocket-auth-server's authnet

# Docker, without needing nginx or the authnet network
export COMPOSE_FILE=docker-compose.yml:docker-compose.dev.yml  # Publishes on 127.0.0.1 only
docker compose up --build -d
docker compose down

# Frontend, from frontend/
npm ci
npm run quality                                     # Type checking, linting and formatting
npm run build
```

## Conventions

- Doc comments on everything, including modules and tests. `missing_docs` is a warning, and CI treats warnings as errors.
- The neon terminal theme in `src/lib/theme.ts` is the same file in `rocket-auth-server` and `pi-mcp-server`. Change it in all of them.
- The version must match in `Cargo.toml` and `Cargo.lock`.
