# Zebra-ZCL CI

Zebra-ZCL uses a lean GitHub Actions setup focused on building, testing, and linting the
`zcld` node. The heavier GCP/Docker-Hub deployment, release-automation, and external
integration-test workflows from upstream Zebra were removed, since they depend on Zcash
Foundation infrastructure and secrets that this fork does not have.

## Workflows

| Workflow | Purpose |
| --- | --- |
| `lint.yml` | Clippy, rustfmt, docs, feature/dependency checks, MSRV build of the `zcld` binary |
| `tests-unit.yml` | Unit/property tests across platforms (the supported test gate is `cargo test --workspace --lib`) |
| `test-crates.yml` | Per-crate build/test matrix with feature combinations |
| `test-docker.yml` | Builds the Docker image and validates the `zcld` container (config, RPC, startup) |
| `coverage.yml` | Code coverage via `cargo-llvm-cov` |
| `docs-check.yml` | Spell-check and markdown lint |
| `pr-title-check.yml` | Enforces conventional-commit PR titles |
| `status-checks.patch.yml` | Satisfies required checks when no Rust files changed |
| `zizmor.yml` | GitHub Actions security analysis |

## Notes for this fork

- The bundled RocksDB needs `CXXFLAGS="-include cstdint"` on modern toolchains; the Dockerfile
  sets this, and local builds should pass it too (see [`build.sh`](../../build.sh)).
- Many upstream integration tests assume Zcash networks/vectors and are not adapted for
  Zclassic, so the **unit** suite is the supported gate. Zcash-only unit tests are gated with
  `#[ignore = "Zclassic fork: …"]` (see the test policy in [`AGENTS.md`](../../AGENTS.md)).
- Checkpoints are updated manually from a synced `zclassicd` (see
  [`docs/zclassic.md`](../../docs/zclassic.md)), not via an automated workflow.
- If/when a container registry is set up for the fork, add a publish workflow here; the
  Dockerfile already builds a `runtime` image whose entrypoint runs `zcld`.
