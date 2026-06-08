# Zebra-ZCL: Zclassic adaptation

This document describes how Zebra-ZCL differs from upstream Zebra, the Zclassic consensus
parameters it implements, how to build and run it, and the project's test policy. It is the
authoritative reference for the fork.

## Overview

Zebra-ZCL keeps Zebra's engine (networking, peer management, state/RocksDB storage,
checkpoint verifier, RPC server) and replaces Zcash's consensus parameters with Zclassic's.
The fork targets **checkpoint-based historical sync** of the Zclassic chain. See
[Limitations](#limitations) for what it intentionally does not do.

## Zclassic consensus parameters

Sourced from the Zclassic node (`zclassicd`, `src/chainparams.cpp`).

| Parameter | Value |
| --- | --- |
| Mainnet genesis hash | `0007104ccda289427919efc39dc9e4d499804b7bebc22df55f8b834301260602` |
| Network magic | `0x24e92764` (same as Zcash mainnet) |
| Default P2P port | `8033` |
| Equihash (initial) | (n=200, k=9), 1344-byte solution |
| Equihash (from height 585,318) | (n=192, k=7), 400-byte solution — "Bubbles" upgrade |
| Overwinter activation | height 476,969 |
| Sapling activation | height 476,969 |
| Difficulty-adjustment change | height 585,322 ("DiffAdj") |
| Buttercup | height 707,000 |
| Founders reward | none |
| Block target spacing | 150 s |

Upgrades that exist in Zcash but not Zclassic (Blossom, Heartwood, Canopy, NU5, NU6, NU6.1)
are **disabled** by setting their activation heights to `2_000_000_000` (effectively never).

## Change map

All changes are relative to upstream Zebra. File paths are within the workspace.

### Consensus / chain data

- `zebra-chain/src/parameters/checkpoint/list.rs` — Mainnet `genesis_hash()` → Zclassic genesis.
- `zebra-chain/src/parameters/checkpoint/main-checkpoints.txt` — regenerated Zclassic
  checkpoints, `0` … `3,139,552` (400-block spacing). Regenerate the tail from `zclassicd`
  as the chain grows (see [Extending checkpoints](#extending-checkpoints)).
- `zebra-chain/src/block/genesis.rs` + `genesis/block-mainnet-0-000-000.txt` —
  `mainnet_genesis_block()` loads the Zclassic genesis block; committed at startup in
  `zebrad/src/commands/start.rs`.
- `zebra-chain/src/block.rs` — `coinbase_height()` returns `Height(0)` for the genesis block
  (all-zero previous-block-hash), whose pre-BIP34 coinbase would otherwise parse as garbage.
- `zebra-chain/src/parameters/constants.rs` — Mainnet activation heights (Overwinter/Sapling
  = 476,969; Blossom…NU6.1 = 2,000,000,000).
- `zebra-chain/src/parameters/network.rs` — Mainnet `default_port()` → 8033.
- `zebra-chain/src/work/equihash.rs` — `Solution::Zclassic([u8; 400])` variant for Equihash
  (192,7); length-dispatched parsing; `check()` selects `(n,k)` per variant.
- `zebra-consensus/src/block.rs` — genesis (height 0) skips the tx-verifier loop and commits
  via `CommitCheckpointVerifiedBlock`.
- `zebra-consensus/src/block/check.rs` — pre-Canopy founders-reward enforcement removed.

The checkpoint verifier's difficulty checks (`difficulty_threshold_is_valid`,
`difficulty_is_valid`) are **context-free** (PoW limit + PoW filter only), so Zclassic's
different difficulty-adjustment algorithm does not need porting for checkpoint sync. The
checkpoint verifier *does* validate the Equihash solution per block, so the (192,7) fork is
exercised during sync.

### Networking

- `zebra-network/src/config.rs` — default seeds → Zclassic DNS seeds + IPs; default
  `listen_addr` → `[::]:8033`.
- `zebra-network/src/peer/priority.rs` — canonical/peer port checks use 8033/18233.
- `zebra-network/src/constants.rs` — `INITIAL_MIN_NETWORK_PROTOCOL_VERSION` (Mainnet) lowered
  to `170_002` so Zclassic peers (which advertise 170011, "Buttercup") are not rejected as
  obsolete.

### Sync robustness (general-purpose, but motivated by `zclassicd` peers)

Zclassic peers skip blocks in `getblocks` responses, which broke Zebra's `extend_tips` and
left unverifiable gaps that deadlocked the lookahead pause. `zebrad/src/components/sync.rs`:

- `SYNC_STALL_TIMEOUT` (25 s) breaks the lookahead-pause loop when nothing completes, cancels
  the stuck downloads, and restarts so `obtain_tips` re-requests the gap with a full locator.
- The restart delay is IBD-aware: while the chain tip is below `max_checkpoint_height` (or the
  last round made progress) it uses the short 2 s restart instead of the 67 s back-off, so the
  entire checkpoint sync stays fast.

### Identity / branding

- Node binary renamed `zebrad` → **`zcld`** (`zebrad/src/bin/zcld/`, `default-run`,
  `CONFIG_FILE = "zcld.toml"`, log file `zcld.log`).
- Network user-agent `/Zebra:x/` → `/Zebra-ZCL:x/`; startup banner, end-of-support messages,
  and CLI metadata rebranded; repository → `https://github.com/z-classic/zebra-zcl`.

## Building and running

```sh
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo build --release   # or ./build.sh
target/release/zcld start
```

The `CXXFLAGS` workaround is required for the bundled RocksDB C++ on modern toolchains.
Config: `~/.config/zcld.toml` (see `zcld generate`). State cache: configurable via
`[state] cache_dir`. See the [README](../README.md) for an example config and RPC usage.

## Extending checkpoints

Checkpoints currently reach height 3,139,552. To extend as the chain grows, pull block hashes
from a synced `zclassicd` (whose `getblockhash` output matches Zebra's checkpoint format) and
append, then rebuild (checkpoints are `include_str!`'d):

```sh
# foreground loop (backgrounded multi-call curl loops can be killed early in some shells)
LAST=$(tail -1 zebra-chain/src/parameters/checkpoint/main-checkpoints.txt | cut -d' ' -f1)
TIP=$(curl -s --user USER:PASS --data-binary '{"method":"getblockcount","params":[]}' \
  http://127.0.0.1:9999/ | grep -oE '[0-9]+')
for ht in $(seq $((LAST + 400)) 400 $TIP); do
  h=$(curl -s --user USER:PASS --data-binary "{\"method\":\"getblockhash\",\"params\":[$ht]}" \
    http://127.0.0.1:9999/ | grep -oE '[0-9a-f]{64}')
  printf '%s %s\n' "$ht" "$h" >> zebra-chain/src/parameters/checkpoint/main-checkpoints.txt
done
```

## Limitations

- **No live-tip / semantic validation.** Past the final checkpoint, Zebra uses semantic
  verification, which requires `zcash_protocol::consensus::BranchId` values for each block's
  network upgrade. That enum is closed and lacks Zclassic's branches, so Zclassic transactions
  cannot be semantically verified without forking `zcash_protocol` / `zcash_primitives` via
  `[patch.crates-io]`. The node therefore syncs the historical chain up to the checkpoint tip
  but cannot follow the live tip.
- **Disabled-upgrade surface.** Because Blossom…NU6.1 are disabled and the founders reward is
  removed, the corresponding Zcash logic is inactive on Mainnet.

## Test policy

The Zcash-specific consensus changes make a number of upstream unit tests inapplicable: they
assert real Zcash mainnet activation heights, founders-reward/funding-stream amounts, halving
schedule, the Zcash genesis, the mandatory-checkpoint-at-Canopy invariant, or drive code paths
with Zcash mainnet block test-vectors that don't match the Zclassic genesis.

These tests are marked `#[ignore = "Zclassic fork: …"]` (grep `Zclassic fork:` to list them).
The full workspace unit-test suite (`cargo test --workspace --lib`) passes with these gated.
Tests that exercise generic logic with only a Zcash constant (e.g. the default-port and
peer-ban networking tests) were **updated** to the Zclassic value rather than ignored, to keep
real coverage. Re-enabling the gated tests would require Zclassic-specific test vectors.

## Relationship to upstream Zebra

This fork tracks upstream Zebra as the `upstream-zebra` git remote. The networking engine,
state layer, and RPC server are largely unchanged, so upstream fixes in those areas can often
be merged. Consensus-parameter files (`constants.rs`, `equihash.rs`, checkpoints, genesis) are
fork-specific and will usually conflict on merge — resolve in favour of the Zclassic values
documented above.
