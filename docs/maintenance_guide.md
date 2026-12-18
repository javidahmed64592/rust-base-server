# Software Maintenance Guide

How to set up a development environment for this project.

## Requirements

- [Rust](https://rustup.rs/), the latest stable version
- [Node.js](https://nodejs.org/) 24
- [cargo-deny](https://embarkstudios.github.io/cargo-deny/), to check dependencies: `cargo install --locked cargo-deny`
- [dist](https://axodotdev.github.io/cargo-dist), only needed to change how releases are built

## Running

Create the settings, build the frontend into `static/`, and start the server:

```sh
cp .env.example .env
cd frontend && npm ci && npm run build && cd ..
mkdir -p db
cargo run
```

The server runs at <http://localhost:8000>, with its API under `/api`. All settings are in `.env`, which git ignores. `Rocket.toml` only says where the database is when `.env` doesn't, so don't put settings there.

There is no login: [rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server) handles it in front of the site. Set `ROCKET_AUTH_ENABLED=true` to see the log out button, which only works behind it.

To try the Docker image without rocket-auth-server, add `docker-compose.dev.yml`. It is for local development and CI only: it publishes the port on `127.0.0.1`, gives the container a private network instead of `authnet`, and hides the log out button:

```sh
docker compose -f docker-compose.yml -f docker-compose.dev.yml up --build -d
```

To work on the frontend with live reloading, leave the server running and start Vite in another terminal. It passes requests for `/api` to the server:

```sh
cd frontend
npm run dev
```

## Testing, Linting and Formatting

CI runs these on every pull request:

```sh
# Check dependencies' licences and known vulnerabilities
cargo deny check

# Format code (add --check to only report problems)
cargo fmt

# Lint code
cargo clippy --all-targets -- -D warnings

# Run tests
cargo test
```

And for the frontend, from `frontend/`:

```sh
npm run quality
npm run build
```

`npm run quality` checks types, linting and formatting, and `npm run quality:fix` fixes what it can.

## Building Documentation

```sh
cargo doc --no-deps --open
```

This guide is part of the documentation. Its source is `docs/maintenance_guide.md`.

## Changing the Release Workflow

`.github/workflows/release.yml` is generated, so don't edit it by hand. Change `dist-workspace.toml`, or `.github/build-setup-frontend.yml` for the steps that build the frontend, then run:

```sh
dist generate
```
