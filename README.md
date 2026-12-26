[![Rust](https://img.shields.io/badge/Rust-1.95.0-blue?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/github/actions/workflow/status/javidahmed64592/rust-base-server/ci.yml?branch=main&style=flat-square&label=CI&logo=github)](https://github.com/javidahmed64592/rust-base-server/actions/workflows/ci.yml)
[![Build](https://img.shields.io/github/actions/workflow/status/javidahmed64592/rust-base-server/build.yml?branch=main&style=flat-square&label=Build&logo=github)](https://github.com/javidahmed64592/rust-base-server/actions/workflows/build.yml)
[![Docs](https://img.shields.io/github/actions/workflow/status/javidahmed64592/rust-base-server/docs.yml?branch=main&style=flat-square&label=Docs&logo=github)](https://github.com/javidahmed64592/rust-base-server/actions/workflows/docs.yml)
[![Docker](https://img.shields.io/github/actions/workflow/status/javidahmed64592/rust-base-server/docker.yml?branch=main&style=flat-square&label=Docker&logo=github)](https://github.com/javidahmed64592/rust-base-server/actions/workflows/docker.yml)
[![Release](https://img.shields.io/github/actions/workflow/status/javidahmed64592/rust-base-server/release.yml?style=flat-square&label=Release&logo=github)](https://github.com/javidahmed64592/rust-base-server/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

<!-- omit from toc -->
# Rust Base Server

A template for web servers built with Rust and [Rocket](https://rocket.rs/), with a React frontend.
It has no login of its own: [rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server) handles it in front of the site.

<!-- omit from toc -->
## Table of Contents

- [Features](#features)
- [Quick Start](#quick-start)
  - [Configuration](#configuration)
  - [Managing the Container](#managing-the-container)
- [Running Behind rocket-auth-server](#running-behind-rocket-auth-server)
- [Using as a Template](#using-as-a-template)
- [License](#license)

## Features

- **SQLite database:** for the application's data
- **Log out button:** shown when the site is behind rocket-auth-server
- **React frontend:** Vite, TypeScript and MUI, served by Rocket
- **Docker:** a multi-stage build with a health check
- **CI, documentation and releases:** the same setup as [template-rust](https://github.com/javidahmed64592/template-rust)

## Quick Start

You need [Docker](https://docs.docker.com/get-docker/) with the Compose plugin, and [rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server) running on the same host. The container publishes no ports: it joins rocket-auth-server's `authnet` network, and nginx is the only way in. To run it on its own for development, see the [maintenance guide](docs/maintenance_guide.md).

### Configuration

Copy the example environment file:

```sh
cp .env.example .env
```

| Variable | Description |
| --- | --- |
| `ROCKET_ADDRESS` | Address to listen on. Keep `0.0.0.0` in Docker |
| `ROCKET_PORT` | Port to listen on |
| `ROCKET_DATABASES` | Where the database is |
| `ROCKET_AUTH_ENABLED` | `true` to show a log out button. `docker-compose.yml` always sets it, and `docker-compose.dev.yml` turns it off. It protects nothing |

### Managing the Container

```sh
# Build and start the container
docker compose up --build -d

# Stop the container
docker compose down

# View the logs
docker compose logs -f rust-base-server
```

The site is at the address that rocket-auth-server's nginx gives it.

## Running Behind rocket-auth-server

[rocket-auth-server](https://github.com/javidahmed64592/rocket-auth-server) puts one login in front of every site on the home network. There is no login in the server itself, so it must only be reachable through that nginx. The container publishes no ports, and joins the `authnet` Docker network, which rocket-auth-server creates, so start that one first.

Then follow its [guide to adding a protected site](https://github.com/javidahmed64592/rocket-auth-server#adding-a-new-protected-site), with:

| Subdomain | Container | Port |
| --- | --- | --- |
| `base-server` | `rust-base-server` | `ROCKET_PORT` in `.env`, `8000` in the example |

The log out button needs nothing more, as nginx answers `/api/logout` on every protected site.

## Using as a Template

1. Follow the [template-rust guide](https://github.com/javidahmed64592/template-rust#implementation-guide) to rename the project and give it new installer IDs.
2. Also rename `rust-base-server` in `Dockerfile`, `docker-compose.yml`, `frontend/index.html` and `frontend/src/pages/Home.tsx`, and `rust_base_server` in `src/` and `tests/`.
3. Replace `/message` in `src/api.rs` with your endpoints.
4. Replace the `app_data` table in `src/db.rs` with your tables.
5. Replace `frontend/src/pages/Home.tsx` with your pages.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
