# MyBrigitte workflows

The repository keeps a Rust workspace at its root, with an Axum backend in
[backend/](../../backend/). SeaORM connects to PostgreSQL at startup. Microsoft OAuth is planned.
The [web/](../../web/) client uses React/Vite and demonstration data;
[mobile/](../../mobile/) is reserved for React Native.

## Workflow files

| Workflow | Purpose |
| --- | --- |
| [all_checks.yml](all_checks.yml) | Runs repository validation and every component check on pull requests, manual runs, or calls from the release workflow. |
| [repository_validation.yml](repository_validation.yml) | Validates the Cargo workspace and required files; initialized clients must have Bun lockfiles. |
| [backend_code_quality.yml](backend_code_quality.yml) | Runs rustfmt and Clippy with warnings treated as errors. |
| [backend_build_test.yml](backend_build_test.yml) | Runs unit tests on dev PRs; elsewhere runs the whole suite once, under LLVM coverage. |
| [web.yml](web.yml) | Installs the web client once, then runs lint, typecheck and the axe-core checks on the production build. |
| [mobile_code_quality.yml](mobile_code_quality.yml) | Runs available React Native lint, format:check, and typecheck scripts. |
| [mobile_build_test.yml](mobile_build_test.yml) | Runs available test and build scripts; builds a debug APK when the Android Gradle wrapper exists. |
| [release.yml](release.yml) | Verifies tag ancestry, builds the runtime images once, and tags them for release when checks and smoke test pass. |
| [mirror.yml](mirror.yml) | Mirrors the repository after a successful release build or on manual runs, using MIRROR_URL and SSH_PRIVATE_KEY. |

Mobile workflows report a placeholder and skip client commands until a package.json
exists. Once initialized, bun ci requires a committed bun.lock. Available
scripts must fail on errors, and test scripts must run once and exit.
Strict validation requires both clients to be initialized. The quality gate requires
every job required by the selected profile to succeed; only planned skips pass.

Branch pushes do not trigger standalone checks. Opening or updating a pull request
selects the checks for its target branch, including full checks from dev to main. Manual runs remain
available through all_checks.yml, release.yml, and mirror.yml; component workflows
run through all_checks.yml. A manual mirror run does not run checks first.
To enforce the PR gate, configure branch protection or a ruleset to require pull
requests and the Quality Gate Decision status check before merging into main
(and dev if desired). Workflow configuration alone does not prevent merging.

## Check profiles and caching

| Event | Component checks | Security | Coverage / production builds |
| --- | --- | --- | --- |
| PR targeting dev | Changed components: lint/types and unit tests | RustSec + Bun; Actions CodeQL when workflows change | Skipped |
| PR targeting main (or other branches) | All workspace/client tests including integration and doc tests | Full CodeQL + audits | Enabled |
| Manual checks / release workflow calls | Full checks regardless of branch/tag | Full CodeQL + audits | Enabled |

`scripts/ci-plan.py` computes the profile and validates Quality Gate Decision.
Dev PR file selection uses a two-commit checkout and the event's base SHA, fetching
that single base commit if it is missing when dev advances during a run. Shared
files and unknown paths select all components; a failed diff selects the full
profile, including coverage and CodeQL. Markdown at the
repository root and docs changes do not compile components. Validation always
runs actionlint and the Python tests; dependency audits always run. A skipped,
failed or cancelled required job cannot produce a green gate.

Runners are pinned to Ubuntu 24.04 rather than following ubuntu-latest migrations.
Rust 1.100.1 keeps cache keys stable and matches the Docker toolchain. Rust caches
include workspace artifacts and remain separate for build/tests, Clippy and LLVM
coverage. The new prefix starts caches that retain workspace artifacts. Cargo
fingerprints invalidate changed source; Cargo.lock/compiler versions contribute
to the keys. Cargo test already builds its targets, so an extra cargo build runs
only when tests are explicitly disabled. Bun's existing download caches remain
keyed by OS, runtime and lockfile. Advisory databases are refreshed on every audit.
A new test runner would add installation overhead here; the current tests take
about a second once compiled, so reducing compilation/scanning work matters more.

## GHCR release channels

Git tags have no branch of their own. The tag convention selects a channel and
`scripts/release-channel.py` verifies that the tagged commit belongs to its
expected remote branch before checks or publication:

| Trigger | Required ancestry | Published runtime images |
| --- | --- | --- |
| `v1.2.3` / `v1.2.3-rc.1` | `origin/main` | `backend`, `web`, `proxy` |
| `dev-v1.2.3` | `origin/dev` | `backend-dev`, `web-dev`, `proxy-dev` |
| Manual run on main/dev | Selected branch | Matching channel, version `sha-<commit>` |

Feature-branch tags, wrong-channel commits and malformed versions are rejected.
A commit present on both branches is disambiguated by the prefix. All packages
live below `ghcr.io/<owner>/<repo>/`; tags include the requested version and full
commit SHA. Stable prod and dev packages each receive their own `latest` alias;
production release candidates do not advance `latest`.

Hosted dev images are optimized runtime images built from dev code, not the
local Vite/Cargo hot-reload images. The full checks, the Docker smoke test and the
three image builds run in parallel. Images are pushed under their commit tag only;
the `publish` job adds the version and `latest` tags to those same digests
(`docker buildx imagetools create`, no rebuild) once all three succeeded. A failed
release therefore leaves only `sha-<commit>` tags, which nothing deploys.

GitHub Releases on tags contain `release-images.json`, with the three published
GHCR digests and deployment commands; binary/frontend tarballs are no longer the
release output. BuildKit also publishes provenance and SBOM attestations. The
mirror runs after a successful tagged release. Manual publication creates images
but no GitHub Release or mirror push.

Deploy published digests by setting `BACKEND_IMAGE`, `WEB_IMAGE` and
`PROXY_IMAGE` in the environment-specific env file and running `pull`, then
`up -d --no-build --wait` with the same project. PostgreSQL data is preserved.
Configure GHCR read access for private packages on the target. No automatic SSH
server deployment is configured. Watchtower (opt-in Compose profile, see the
root README) replaces `web` and `proxy` when their tag gets a new image; the
backend stays a manual `pull` + `up` so `migrate` runs before the new API.

## Additional CI security and coverage

This branch adds `security.yml`: RustSec Cargo dependency audit, Bun high/critical
advisory audit and CodeQL security-extended reports for Rust, TS/JS and Actions.
Dependency findings fail CI; CodeQL findings need repository code-scanning merge
rules to enforce severity thresholds. CodeQL skips `backend/tests` and `web/tests`, whose
fixture passwords only raise false hard-coded-credential alerts; dismiss the
same alerts from `#[cfg(test)]` modules as "used in tests". Dependabot checks Cargo, Bun, Docker and
GitHub Actions weekly, grouping version updates by ecosystem and targeting `dev`.
GitHub reads its configuration from the default branch, so promote the config to
`main` to activate this policy. Security results join Quality Gate Decision.

Full backend runs execute the test suite under LLVM instrumentation and upload LCOV,
HTML and a percentage summary. Coverage joins the quality gate but has no arbitrary
percentage threshold while business endpoints remain under construction. The
additional jobs require a real GitHub run; local YAML validation is not a remote
success certificate. Mirroring summary
shell quoting is corrected without changing its target or credentials.

`web.yml` builds the web client, serves it with `vite preview` and runs axe-core
through Playwright on every route of `web/src/App.tsx`, on desktop and mobile
viewports. Any WCAG 2.1 A/AA violation fails the job, whenever web checks run.
On failure, the HTML report is uploaded as the `web-accessibility-report` artifact. Run it locally with `bun run test:a11y` in
`web/` (first time: `bunx playwright install chromium`).

## Local checks

Hooks use the CI component classifier: pre-commit checks the staged index,
pre-push checks each outgoing commit against its remote ref. Shared changes,
tags and unknown bases check everything; documentation-only diffs skip Docker.
New branches compare against the merge base with remote dev or main. Hooks
ignore unrelated working changes and audit only affected components on push.

From the [repository root](../../), manual Docker commands check all components
using the working tree:

```bash
make check-quick
make audit
make check
```

Optional native equivalents for an already installed toolchain:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo test --workspace --locked
```

From an initialized client directory:

```bash
bun ci
bun run --if-present lint
bun run --if-present format:check
bun run --if-present typecheck
if jq -e '.scripts.test | type == "string"' package.json > /dev/null; then bun run test; fi
bun run --if-present build
```

See [the project README](../../README.md), [contribution guidelines](../../CONTRIBUTING.md),
and [Microsoft configuration names](../../backend/.env.example).

## Registry deployment helper

Download `release-images.json` from a matching release, configure environment
secrets/GHCR read access, then run:

```bash
python3 scripts/deploy-registry.py prod .env release-images.json
python3 scripts/deploy-registry.py dev .env.dev release-images.json
```

The helper validates the channel and digest-pinned image references, rejects
placeholder hosted secrets, serializes deployments on the server, pulls images,
runs migrations and starts Compose with `--no-build --wait`. Development hosting
uses a separate `mybrigitte-dev-hosted` project, runtime images and no fixture seed.
DB volumes are preserved. No SSH target or remote deployment workflow is enabled.
A previous image manifest can be used for application rollback only when the
schema remains compatible; this does not replace backups or reverse migrations.
Tests cover channel separation, missing/duplicate services, image origins and
invalid digests. Run `python3 -m unittest discover -s scripts -p 'test_*.py'`.
