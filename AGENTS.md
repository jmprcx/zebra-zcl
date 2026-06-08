# Zebra-ZCL — Agent Guidelines

> This file is read by AI coding agents (Claude Code, GitHub Copilot, Cursor, Devin, etc.).
> It provides project context and contribution policies for **Zebra-ZCL**, a Zclassic
> validator node forked from the Zcash Foundation's Zebra.

## What this project is

Zebra-ZCL is a **Zclassic (ZCL) validator node**. It is a hard fork of
[Zebra](https://github.com/ZcashFoundation/zebra) that replaces Zcash's consensus parameters
with Zclassic's. It is **not** a Zcash node and is **not** affiliated with the Zcash Foundation.

- The node binary/command is **`zcld`**.
- Read [`docs/zclassic.md`](docs/zclassic.md) first — it is the authoritative reference for
  the Zclassic consensus parameters and the full change map versus upstream Zebra.
- The goal is checkpoint-based historical sync of the Zclassic chain. Full live-tip semantic
  validation is a known limitation (see `docs/zclassic.md`).

## Contribution model

This is a community-maintained fork with its own repository
(`https://github.com/z-classic/zebra-zcl`). Contributions target **this** repo, not upstream
Zebra.

- There is **no upstream-Zebra contribution gate** here. (Upstream Zebra's `AGENTS.md` requires
  prior issue discussion with a Zcash Foundation maintainer before any PR — that gate applies
  to `ZcashFoundation/zebra`, not to this fork. Do not apply it here.)
- Keep changes scoped to a Zclassic validator. Out-of-scope: wallets, mining pools, block
  explorers, and Zcash-specific features that don't apply to Zclassic.
- Before changing consensus behavior, confirm the intended Zclassic semantics against
  `zclassicd` (`src/chainparams.cpp`) and document the change in `docs/zclassic.md`.
- Do **not** propose this fork's Zclassic-specific changes to upstream Zebra — they violate
  Zebra's validator-for-Zcash scope and will be closed. General-purpose engine fixes (e.g. the
  sync-robustness work) could in principle be offered upstream, but only cleanly separated from
  the Zclassic changes and via upstream's own process.

### Merging upstream Zebra fixes

The original Zebra is tracked as the `upstream-zebra` git remote. The networking, state, and
RPC layers are largely unchanged, so upstream fixes there can often be merged. The
consensus-parameter files (`constants.rs`, `equihash.rs`, checkpoints, genesis) are
fork-specific and will usually conflict — resolve in favour of the Zclassic values in
`docs/zclassic.md`.

## Before you change consensus or networking

1. Read `docs/zclassic.md` and verify the Zclassic value in `zclassicd` source.
2. Keep `zebra-chain` sync-only (no async/tokio/Tower).
3. Run formatting, linting, and the unit-test suite locally (see below).
4. If you change which unit tests apply, follow the [test policy](#test-policy).

## Project Structure & Module Organization

Zebra-ZCL is a Rust workspace. Main crates:

- `zebrad/` (node CLI/orchestration — builds the `zcld` binary),
- core libraries `zebra-chain/`, `zebra-consensus/`, `zebra-network/`, `zebra-state/`,
  `zebra-rpc/`,
- support crates `zebra-node-services/`, `zebra-test/`, `zebra-utils/`, `tower-batch-control/`,
  `tower-fallback/`.

Code is in each crate's `src/`; integration tests in `*/tests/`; many unit/property tests are
colocated in `src/**/tests/` (e.g. `prop.rs`, `vectors.rs`). Fork-specific documentation is in
[`docs/zclassic.md`](docs/zclassic.md); upstream architecture docs are in `book/`.

## Build, Test, and Development Commands

The bundled RocksDB needs a C++ workaround on modern toolchains, so prefix Cargo invocations
with `CXXFLAGS`:

```bash
# Build the zcld binary
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo build --release          # or ./build.sh
# Binary: target/release/zcld

# These must pass before any PR to this fork
cargo fmt --all -- --check
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo clippy --workspace --all-targets -- -D warnings
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo test --workspace --lib

# Single crate / single test
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo test -p zebra-chain
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo test -p zebra-chain -- test_name
```

Note: many upstream integration tests assume Zcash networks/vectors and are not adapted for
Zclassic; the **unit** suite (`--lib`) is the supported gate for this fork.

## Commit & Pull Request Guidelines

- PR titles follow [conventional commits](https://www.conventionalcommits.org/) (squash-merge).
- Use the PR template and include motivation, solution summary, and test evidence.
- For user-visible changes, update `CHANGELOG.md`.
- If AI tools were used, disclose the tool and scope in the PR description. The contributor is
  the responsible author.

## Project Overview

- **Rust edition**: 2021
- **MSRV**: 1.85.1 (libraries), 1.91 (`zcld` binary)
- **Database format version**: defined in `zebra-state/src/constants.rs`

## Crate Architecture

```text
zebrad (CLI orchestration, builds `zcld`)
  ├── zebra-consensus (block/transaction verification)
  │     └── zebra-script (script validation via FFI)
  ├── zebra-state (finalized + non-finalized storage)
  ├── zebra-network (P2P, peer management)
  └── zebra-rpc (JSON-RPC + gRPC)
        └── zebra-node-services (service trait aliases)
              └── zebra-chain (core data types, no async)
```

**Dependency rules**:

- Dependencies flow **downward only** — lower crates must not depend on higher ones.
- `zebra-chain` is **sync-only**: no async, no tokio, no Tower services.
- `zebrad` orchestrates all components but contains minimal logic.

### Per-Crate Concerns

| Crate | Key Concerns |
| --- | --- |
| `zebra-chain` | Serialization correctness, no async, consensus-critical data structures (Zclassic genesis, Equihash 192,7) |
| `zebra-network` | Protocol correctness, peer handling, rate limiting, DoS resistance (Zclassic port 8033, min protocol version) |
| `zebra-consensus` | Verification completeness, checkpoint vs semantic paths |
| `zebra-state` | Read/write separation (`ReadRequest` vs `Request`), database migrations |
| `zebra-rpc` | zcashd compatibility, error responses, timeout handling |
| `zebra-script` | FFI safety, memory management, lifetime/ownership across boundaries |

## Coding Style & Naming Conventions

- Rust 2021 + `rustfmt` defaults (4-space indentation).
- `snake_case` functions/modules/files, `CamelCase` types/traits, `SCREAMING_SNAKE_CASE`
  constants.
- Respect workspace lint policy in `.cargo/config.toml` and `clippy.toml`.
- Keep dependencies flowing downward; keep `zebra-chain` sync-only.

## Code Patterns

### Tower Services

```rust
S: Service<Req, Response = Resp, Error = BoxError> + Send + Clone + 'static,
S::Future: Send + 'static,
```

- `poll_ready` must check all inner services; clone services before moving into async blocks.

### Error Handling

- Use `thiserror` with `#[from]` / `#[source]`.
- `expect()` messages explain **why** the invariant holds, not what happens if it fails.
- Don't turn invariant violations into misleading `None`/default values.

### Numeric Safety

- External/untrusted values: use `saturating_*` / `checked_*`.
- All `as` casts need a comment explaining why the cast is safe.

### Async & Concurrency

- CPU-heavy work (crypto, proofs): `tokio::task::spawn_blocking`.
- All external waits need timeouts. Prefer `tokio::sync::watch` over `Mutex` for shared async
  state. Prefer freshness tracking to detect stalls.

### Security

- Use `TrustedPreallocate` for deserializing collections from untrusted sources.
- Bound all loops/allocations over attacker-controlled data. Validate at boundaries.

## Test policy

The Zclassic consensus changes make some upstream unit tests inapplicable (they assert Zcash
mainnet activation heights, founders reward/funding streams, halving schedule, the Zcash
genesis, or drive code paths with Zcash mainnet block test-vectors).

- Such tests are marked `#[ignore = "Zclassic fork: …"]`. Grep `Zclassic fork:` to list them.
- `cargo test --workspace --lib` must pass with these gated.
- Prefer **updating** a test to the Zclassic value when it exercises generic logic with only a
  Zcash constant (e.g. default-port, peer-ban tests). Reserve `#[ignore]` for tests that
  genuinely depend on Zcash-only consensus or Zcash block vectors.
- New consensus-affecting behavior needs test evidence (see the Equihash 192,7 vector test in
  `zebra-chain/src/work/tests/vectors.rs` as a model).

## Configuration

```rust
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// Documentation for field
    pub field: Type,
}
```

- Use `#[serde(deny_unknown_fields)]` and `#[serde(default)]`. Document all fields. Defaults
  must be sensible for production (Zclassic Mainnet).
