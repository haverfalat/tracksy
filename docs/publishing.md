# Publishing & Releases

Tracksy ships two GitHub Actions workflows:

- **[ci.yml](../.github/workflows/ci.yml)** — runs on every push to `main` and every PR: Rust tests + Python & Node.js binding checks.
- **[release.yml](../.github/workflows/release.yml)** — runs on every `v*` tag push (e.g. `v0.1.0`):
  1. Builds **CLI binaries** for Linux x64, macOS arm64, macOS x64, and Windows x64 and attaches them to the **GitHub Release**.
  2. Builds **Python wheels + sdist** via `maturin` and publishes to **PyPI**.
  3. Builds **Node.js native addons** via `@napi-rs/cli` and publishes to **npm**.

## One-time setup

Add these repository secrets in **GitHub → Settings → Secrets and variables → Actions**:

| Secret | Used for | Where to get it |
| --- | --- | --- |
| `PYPI_API_TOKEN` | Publishing `tracksy` to PyPI | [pypi.org/manage/account/token](https://pypi.org/manage/account/token/) |
| `NPM_TOKEN` | Publishing `tracksy` to npm | [npmjs.com/settings/tokens](https://www.npmjs.com/) (Automation token) |

*(For PyPI you can alternatively configure **Trusted Publishing** pointing to `haverfalat/tracksy` / `release.yml` / environment `pypi` — `id-token: write` is already enabled in the workflow.)*

## Cutting a new release

1. Bump the version in:
   - `Cargo.toml`
   - `package.json`
   - `bindings/node/Cargo.toml`
   - `bindings/python/Cargo.toml`
   - `bindings/python/pyproject.toml`
2. Commit, tag, and push:
   ```sh
   git add -A
   git commit -m "chore: release v0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```
3. GitHub Actions automatically builds all platforms, creates the GitHub Release, and publishes to PyPI and npm.
