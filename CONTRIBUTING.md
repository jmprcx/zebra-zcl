# Contributing

- [Contributing](#contributing)
  - [Running and Debugging](#running-and-debugging)
  - [Bug Reports](#bug-reports)
  - [Pull Requests](#pull-requests)
  - [AI-Assisted Contributions](#ai-assisted-contributions)
  - [When We Close PRs](#when-we-close-prs)
  - [Code Standards](#code-standards)

> Zebra-ZCL is a community-maintained Zclassic validator node, forked from
> [Zebra](https://github.com/ZcashFoundation/zebra). Contributions target **this** repository
> (`z-classic/zebra-zcl`), not upstream Zebra. See [`AGENTS.md`](AGENTS.md) and
> [`docs/zclassic.md`](docs/zclassic.md) for project context.

## Running and Debugging

See the [README](README.md) for how to build and run `zcld`, and
[`docs/zclassic.md`](docs/zclassic.md) for the Zclassic consensus parameters and change map.

## Bug Reports

Please [create an issue](https://github.com/z-classic/zebra-zcl/issues/new) on the Zebra-ZCL
issue tracker. Include the affected version/commit, your config, and steps to reproduce.

## Pull Requests

PRs are welcome. To make review time count:

1. **Start with an issue** for anything beyond a small fix — describe what you want to change
   and why, so the approach can be discussed before code is written.
2. **Keep PRs focused.** One logical change per PR.
3. **Follow conventional commits.** PRs are squash-merged, so the PR title becomes the commit
   message ([conventional commits](https://www.conventionalcommits.org/en/v1.0.0/#specification)).
4. **Stay in scope.** Zebra-ZCL is a Zclassic validator node — it excludes features not needed
   for block validation and chain sync (wallets, block explorers, mining pools).
5. **Confirm Zclassic semantics.** Consensus changes must match `zclassicd`
   (`src/chainparams.cpp`) and be documented in [`docs/zclassic.md`](docs/zclassic.md).

## AI-Assisted Contributions

Contributions that use AI tools are welcome. What matters is the quality of the result and the
contributor's understanding of it.

- **Disclose AI usage** in your PR description (tool and scope).
- **Understand your code:** you are the responsible author and must be able to explain the
  logic and trade-offs of every change.
- **Don't submit without reviewing:** run the unit-test suite locally and review every line.

## When We Close PRs

A maintainer may close a PR with an explanation. Common reasons:

- Feature or refactor nobody requested, or out of scope for a Zclassic validator
- Consensus change that doesn't match Zclassic semantics or isn't documented
- Missing test evidence, or inability to explain the changes

## Code Standards

For the full list of architecture rules, code patterns, testing requirements, and the test
policy, see [`AGENTS.md`](AGENTS.md). Key points:

- **Build requirements**: `cargo fmt`, `cargo clippy`, and `cargo test --workspace --lib` must
  all pass (prefix Cargo with `CXXFLAGS="$CXXFLAGS -include cstdint"` for RocksDB).
- **Architecture**: dependencies flow downward only; `zebra-chain` is sync-only.
- **Error handling**: use `thiserror`; `expect()` messages explain why the invariant holds.
- **Async**: CPU-heavy work in `spawn_blocking`; all waits need timeouts.
- **Security**: bound allocations from untrusted data; validate at system boundaries.
- **Tests**: gate Zcash-only tests with `#[ignore = "Zclassic fork: …"]`; prefer updating tests
  that only use a Zcash constant. See the test policy in `AGENTS.md`.
