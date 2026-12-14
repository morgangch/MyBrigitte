# MyBrigitte

Time management project with an Axum/SeaORM Rust API, React/Vite web client,
SeaORM migrations, and a reserved mobile directory. The backend opens a PostgreSQL
connection on startup. The web dashboard currently uses demonstration data;
its `/api` proxy is ready for API integration. Microsoft OAuth is planned.

## Docker development

Requires Docker Engine 25+ with Compose 2.24+ (Compose Watch `sync+restart`,
`!reset`, healthcheck `start_interval`).
Run all commands from this directory. The default stack is **production**:
`docker compose up` reads the root `.env` and uses production runtime images.
See the production setup below. Development requires its explicit override.

`make` lists every target. `make dev` creates `.env.dev` from its example if
absent, builds and starts development, then follows the backend and web logs with
hot reload (Ctrl+C stops it, `make dev-up` starts it in the background instead).
`make dev-down` stops it while preserving data. `make prod` uses the production
`.env`; `make prod-down` preserves its data. `make logs`, `make prod-logs`
(`s=<service>` for one service), `make ps` and `make shell` help inspect them.

On a terminal with Python 3.8+, `make dev`, `make dev-up` and `make prod` show
progress bars for the image builds (including Rust crates compiled) and a startup
checklist of every service. Crate estimates are remembered in
`~/.cache/mybrigitte/stack-stats.json` (`%LOCALAPPDATA%\mybrigitte` on Windows).
Without Python, outside a terminal, in CI or with `make <target> PLAIN=1`, they
print Compose's own output.

On Windows 10/11, the targets work from PowerShell, cmd or Git Bash with Docker
Desktop (Linux containers) and GNU make, for example `winget install
ezwinports.make`. Native Windows make runs recipes through cmd.exe and finds
Python as `py`, `python` or `python3`; the quality targets (`hooks`, `check*`,
`audit`) use Git Bash from Git for Windows. Outside Windows Terminal and the VS
Code terminal, the progress UI uses ASCII symbols.

Copy the development configuration:

```bash
cp .env.dev.example .env.dev
docker compose -p mybrigitte-dev --env-file .env.dev -f docker-compose.yml -f docker-compose.dev.yml up --build --watch
```

Open http://localhost:5173. Vite reloads mounted frontend sources and starts
without waiting for the API. Compose Watch syncs Rust sources and restarts the
backend, which recompiles incrementally. Changes to workspace/dependency/migration
files rebuild the dev backend image. Migration changes also need the migration job
rebuilt (migrate reuses the backend image) and rerun before the backend:

```bash
docker compose -p mybrigitte-dev --env-file .env.dev -f docker-compose.yml -f docker-compose.dev.yml build backend
docker compose -p mybrigitte-dev --env-file .env.dev -f docker-compose.yml -f docker-compose.dev.yml run --rm migrate
```

The dev images contain only toolchains and sources: Rust compiles at container
start, in the `backend_target` volume shared by `migrate` and `backend`. The first
start downloads and compiles every dependency; later starts and source edits
recompile only the workspace crates, even after a base-image refresh. Crates are
fetched while building the image (`migrate` has no Internet access), so cargo runs
offline in the containers. Frontend dependencies use a development-only named
volume too. The web
container runs `bun install --frozen-lockfile` on start, so after changing
`web/bun.lock`, restarting `make dev` refreshes its dependency volume.

Production images keep the Cargo registry/target and Bun download caches in
BuildKit cache mounts: a source edit recompiles only the workspace crates.
`docker builder prune` drops these caches along with the rest of the build cache;
`make prune` drops only build cache unused for 7 days.

## Disposable development fixtures

The dev override adds a one-shot `seed` service after migrations and before the
backend. It imports [web/tests/fixtures/apiData.ts](web/tests/fixtures/apiData.ts) (the
same data the web tests use as mocked API responses) directly at execution time, with `TZ=Europe/Paris`, and inserts 9 users (including Léa), 5
teams, 8 memberships, Léa's work policy, 5 schedule days and 7 work sessions.
Text IDs such as `user-1` are converted into stable UUIDs using
`md5('mybrigitte-dev:user-1')::uuid`.

```bash
make dev          # migrations, seed, then app with hot reload
make dev-seed     # rebuild and replay fixtures without overwriting existing rows
make dev-reset-db # DELETE the development database, then recreate and seed it
```

`dev-reset-db` stops only the `mybrigitte-dev` project and removes only
`mybrigitte-dev_postgres_data`. Production and development dependency/build
cache volumes remain intact. Fixture dates are relative to the seed execution
date; replay preserves existing records, while reset creates a fresh dataset.
Dev `POSTGRES_DB` must end in `_dev`: the seed rejects other database names
before writing. No seed service is present in the default production stack.

The seed runs in one transaction, with an advisory lock and conflict handling
for replays. Every seeded account gets the password `DEV_SEED_PASSWORD` from `.env.dev`
(default `mybrigitte-dev-password`), so you can sign in at http://localhost:5173 with
`lea.martin@mybrigitte.fr` (manager) or `ines.moreau@mybrigitte.fr` (employee) without
Microsoft. A replay sets it only on accounts that still have no password; no genuine
Microsoft OAuth identity is fabricated from its display email.
Summary/KPI values and `today_status` are derived display values and are not
inserted into separate tables. The demo RTT day maps to a day with no expected
work because the schema does not store leave categories.

## Docker production

```bash
# On a fresh checkout only; preserve any existing .env values.
cp .env.example .env
# Replace both example secrets with distinct random URL-safe values first.
docker compose up --build -d --wait
# Subsequent launches can simply use: docker compose up
```

If `.env` already exists (for example from host Rust development), add the
`POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`, `JWT_SECRET` and optional
`WEB_PORT` / `WEB_BIND_ADDRESS` keys from `.env.example` without overwriting your
other values. The `.env` defines `DATABASE_URL` using `$POSTGRES_USER`, `$POSTGRES_PASSWORD`,
`$POSTGRES_HOST`, `$POSTGRES_PORT` and `$POSTGRES_DB`. Compose expands these
references and passes the resulting URL to the backend and migration job.
`PORT` controls the backend listener, healthcheck and proxy upstream; `WEB_PORT`
controls the public proxy port. Docker uses `POSTGRES_HOST=postgres`, while the
host Rust example uses `POSTGRES_HOST=localhost`.
There are two runtime env files: `.env` for production and `.env.dev` for local
development. Their tracked templates are `.env.example` and `.env.dev.example`.
The optional explicit production Compose override uses the same root `.env`:

```bash
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d --build --wait
```

Open http://localhost. For deployment, set `BACKEND_IMAGE`, `WEB_IMAGE` and `PROXY_IMAGE`
to release image digests in `.env`, then use `pull` followed by
`up -d --no-build --wait` with the same project, env and Compose arguments.
The backend release image contains both `backend` and `migration` executables.
Production runs compiled Rust and Nginx static files without source mounts.

Only the dedicated Nginx `proxy` service publishes a port, bound to loopback by default in both environments.
For hosting, put an HTTPS ingress in front and configure its access restrictions;
TLS, OAuth and hosted deployment automation are separate work. `WEB_BIND_ADDRESS`
can change the production bind address. `WEB_PORT` can change either host port.
The ingress must send `X-Forwarded-For` (and `X-Forwarded-Proto: https`): the
proxy takes the client address from it only for peers in `TRUSTED_PROXIES`, so
the per-IP rate limits apply to each client instead of to the ingress. The default
(private ranges and loopback) fits an ingress on the same host; narrow it when the
port is reachable from other machines, since a trusted peer can pick any address.
Dev and prod use distinct project names, credentials, networks and data volumes,
so both can run simultaneously. Keep `.env.dev` and `.env` outside Git and
never reuse production secrets or data in development. Compose isolation on one
host does not isolate host/daemon failures.

## Networking and database lifecycle

Browser requests use relative URLs: `/api/health` forwards to backend `/health`,
and `/api/users` to `/users`. The dedicated proxy forwards `/api` directly to the backend in both stacks,
and other requests to Vite (development) or the static web server (production).
It supports Vite WebSockets and resolves upstreams after container replacement.
Vite also retains its API proxy for development outside Docker. The
browser needs only the web origin. No CORS configuration or Compose DNS names
are needed in browser code. SPA routes fall back to `index.html`.

For API clients (curl, Postman, Bruno), the development proxy also serves the raw
API on the backend port, without the `/api` prefix or rate limit:
`http://localhost:3001/health`, `http://localhost:3001/users`, and so on (`PORT`
and `WEB_BIND_ADDRESS` in `.env.dev`). It has no CORS headers, so browser code
keeps using `/api`. The backend container itself publishes no port, and the
production proxy serves only the web port.

Proxy, web and backend share `application`; only backend, migrator and PostgreSQL join
the internal `database` network. PostgreSQL, backend and web publish no host ports.
Startup waits for PostgreSQL readiness, then a successful `migration up`, then
backend/web health, then proxy. An unsuccessful migration blocks the application.
Production migrations never reset or seed the database. The dev override
explicitly runs the separate seed job after migrations.

PostgreSQL 18 stores data at `/var/lib/postgresql` in the project-scoped
`postgres_data` volume. Stop a stack with the same arguments and `down`; its data
survives. Never use `down --volumes` for production. Back up before schema changes;
rolling back an image does not roll back the schema. Migration conventions are in
[docs/db/sea-orm.md](docs/db/sea-orm.md), with database references in [docs/db/](docs/db/).
Containers use Docker's `local` logging driver, rotating three 10 MB files per
container. Logs survive restarts but are removed with containers; durable archives
still require an external logging service.

## Registry releases and deployment

Push `vX.Y.Z` for a commit reachable from **main**, or `dev-vX.Y.Z` for a commit
reachable from **dev**. CI rejects mismatched tags, runs checks and Compose smoke
tests, then publishes three images to GHCR. Production packages are `backend`,
`web`, `proxy`; development packages are `backend-dev`, `web-dev`, `proxy-dev`.
The tag prefix makes commits shared by both branches unambiguous. Tagged releases
attach `release-images.json` with immutable image digests.

Set `BACKEND_IMAGE`, `WEB_IMAGE` and `PROXY_IMAGE` to the GHCR references and
immutable digests in the release manifest, then use `docker compose pull` and
`docker compose up -d --no-build --wait` with the environment-specific env file
and project. The release builds and publishes images; it does not configure a
remote server or automatic deployment. See [release details](.github/workflows/README.md#ghcr-release-channels).

### Continuous deployment (Watchtower)

Optional. Watchtower polls GHCR and replaces `web` and `proxy` when their tag
points to a new image. Enable it in the production `.env`:

```bash
BACKEND_IMAGE=ghcr.io/morgangch/mybrigitte/backend:latest
WEB_IMAGE=ghcr.io/morgangch/mybrigitte/web:latest
PROXY_IMAGE=ghcr.io/morgangch/mybrigitte/proxy:latest
COMPOSE_PROFILES=watchtower
# Private packages only: a token with read:packages, nothing more.
WATCHTOWER_REGISTRY_USER=<github user>
WATCHTOWER_REGISTRY_TOKEN=<token>
```

then deploy the published images (not `make prod`, which rebuilds them locally):

```bash
docker compose -p mybrigitte-prod --env-file .env pull
docker compose -p mybrigitte-prod --env-file .env up -d --no-build --wait
```

Use tags, not digests: a digest never changes, so Watchtower
would never see an update. Check it with `make prod-logs s=watchtower`.

- **Backend stays manual.** Its migrations (`migrate` service) must run before
  the new API starts, which Watchtower cannot order. Update it with
  the same `pull` + `up` commands.
- **Image:** `nickfedor/watchtower`, the maintained fork. The original
  `containrrr/watchtower` is archived and rejected by Docker Engine 29+.
- **Docker socket:** Watchtower has full control of the Docker host. Run it only
  on a host dedicated to this stack.
- **Rollback:** pin `WEB_IMAGE`/`PROXY_IMAGE` back to a known digest and run
  `up` again; Watchtower never updates a digest reference.

## Security and conformity limits

The proxy sets a production CSP that blocks inline scripts and external script
sources, frame embedding protection, nosniff, referrer/permission policies, a 1 MB
request-body limit and API rate limiting. Local dev allows inline scripts and
WebSockets for Vite. Inline styles remain allowed for the current chart/UI
components. React text rendering is used; no raw HTML injection sink was found
in the reviewed application sources. Frontend page behavior is outside this Docker branch.

These measures do **not** make the application production-ready: API routes still
lack authentication/authorization, Microsoft and password/session flows remain
unfinished, and business endpoints/UI integration are incomplete. CSRF protection
must be implemented with the real session design (secure HttpOnly/SameSite cookies,
Origin/CSRF-token checks as appropriate). Keep HTTPS at the hosting ingress;
no secure cookie/session handling is claimed for the current demo. Rotate the
previously hard-coded database password if it was used outside a disposable DB.

The Compose/Docker foundation meets the school requirements for separate services,
production config and persistent DB. The Linear achievements ask about a port for
each service, while MYB-76 explicitly requires only a public reverse proxy: the
implemented configuration follows MYB-76 and keeps other ports internal.
Local Docker logs survive stops/restarts/crashes within rotation limits; container
removal deletes them. Off-container archives/backups remain deployment work.
Keycloak was dropped: authentication is built into the Rust API (backend image), so
no Keycloak service or image is planned. Watchtower (bonus MYB-78) is available
as an opt-in profile; see "Continuous deployment (Watchtower)". No complete school/achievement compliance is claimed. Additional security/coverage CI work is separated into the `cicd/security-coverage`
branch. Remote validation and accessibility CI remain to be completed. Requirements were reviewed against the school PDF and
[Linear achievements](https://linear.app/mybrigitte/document/achievements-59d8fc479d26).

## Verification

```bash
bash scripts/docker-smoke.sh
```

This builds and starts both stacks concurrently under unique test project names,
checks web/SPA/API proxies and migrations, checks network/port configuration,
verifies database isolation, and recreates dev to verify persistence while prod
stays available. It uses synthetic example credentials and deletes only its own
test volumes on exit. Override `SMOKE_DEV_PORT` / `SMOKE_PROD_PORT` if needed.
Release CI runs this check before publishing Docker images, including on tags.

## Development outside Docker

Use Rust 1.99 and Bun 1.4.3. Provide a local PostgreSQL instance. Use
[backend/.env.example](backend/.env.example) as a reference and export
`DATABASE_URL`, `PORT` and `JWT_SECRET` for the host process. Preserve the root
production `.env`; explicit process environment values take precedence.
Run migrations before starting the API:

```bash
cargo run --locked -p migration -- up
cargo run --locked -p backend
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cd web
bun ci
bun run dev
```

Vite defaults to proxying `/api` to localhost:3001 outside Docker.
`API_PROXY_TARGET` overrides that server-side target when needed.
The API exposes `/health` and demonstration `/users` routes.

See [workflow documentation](.github/workflows/README.md),
[contributing](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md).
