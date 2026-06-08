# Zebra-ZCL

**A [Zclassic](https://zclassic.org) validator node, written in Rust.**

Zebra-ZCL is a fork of the Zcash Foundation's [Zebra](https://github.com/ZcashFoundation/zebra)
node, adapted to validate and sync the **Zclassic (ZCL)** chain instead of Zcash. It reuses
Zebra's networking, state, and checkpoint-verification engine, with Zclassic's genesis,
Equihash parameters, and upgrade schedule swapped in.

![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)

- [What this is](#what-this-is)
- [Status & scope](#status--scope)
- [Building](#building)
- [Running](#running)
- [Talking to the node](#talking-to-the-node)
- [How it differs from Zebra/Zcash](#how-it-differs-from-zebrazcash)
- [Documentation](#documentation)
- [License & attribution](#license--attribution)

## What this is

Zebra-ZCL is a **validator node**: it connects to the Zclassic peer-to-peer network,
downloads blocks, verifies them against Zclassic's consensus rules via checkpoints, and
serves a zcashd-compatible JSON-RPC interface. Like Zebra, it deliberately excludes wallet,
mining-pool, and block-explorer functionality.

The node command is **`zcld`**.

## Status & scope

Zebra-ZCL performs **checkpoint-based historical sync** of the Zclassic chain:

- ✅ Connects to the Zclassic network (shares Zcash's network magic; P2P port `8033`).
- ✅ Syncs and validates the chain via checkpoints, including the Equihash (200,9) → (192,7)
  fork at block **585,318** and Zclassic's difficulty algorithm.
- ✅ Serves blockchain/network/mempool JSON-RPC methods.

**Known limitation — live-tip following.** Past the last hard-coded checkpoint, Zebra falls
back to full *semantic* verification, which Zebra-ZCL cannot yet perform for Zclassic
transactions: `zcash_protocol`'s consensus branch IDs are a closed enum and don't include
Zclassic's pre-Overwinter / Bubbles / Buttercup branches. As a result the node syncs the
historical chain up to the checkpoint tip, but cannot semantically validate the most recent
blocks. Full live-tip validation would require forking `zcash_protocol` / `zcash_primitives`.
See [`docs/zclassic.md`](docs/zclassic.md) for details.

## Building

Zebra-ZCL builds with a recent stable Rust toolchain. The bundled RocksDB needs a small C++
workaround on modern toolchains:

```sh
# from the repo root
env CXXFLAGS="$CXXFLAGS -include cstdint" cargo build --release
```

A convenience script, [`build.sh`](build.sh), wraps this.

The resulting binary is `target/release/zcld`.

## Running

```sh
zcld start
```

Configuration lives at `~/.config/zcld.toml` (platform-dependent; see `zcld generate`).
A minimal config that connects to public Zclassic peers and exposes the RPC:

```toml
[network]
network = "Mainnet"
listen_addr = "[::]:8033"
initial_mainnet_peers = [
    "74.50.74.102:8033",
    "205.209.104.118:8033",
    "140.174.189.17:8033",
    "142.54.184.106:8033",
    "51.178.179.75:8033",
]

[rpc]
listen_addr = "127.0.0.1:8235"

[state]
cache_dir = "/path/to/zcld-state"
```

Generate a full annotated config skeleton with `zcld generate`.

## Talking to the node

Zebra-ZCL has no bundled RPC client, but its JSON-RPC is zcashd-compatible, so any
`zcash-cli`/`zclassic-cli` works against it. With cookie auth disabled, pass dummy
credentials:

```sh
zclassic-cli -rpcconnect=127.0.0.1 -rpcport=8235 -rpcuser=x -rpcpassword=x getblockchaininfo
```

or plain `curl`:

```sh
curl -s --data-binary '{"jsonrpc":"2.0","id":1,"method":"getblockcount","params":[]}' \
  -H 'content-type:application/json' http://127.0.0.1:8235/
```

Supported: `getblockchaininfo`, `getinfo`, `getblock`, `getblockcount`, `getblockhash`,
`getpeerinfo`, `getrawtransaction`, `getrawmempool`, `sendrawtransaction`, … Wallet RPCs are
not implemented (this is a validator).

## How it differs from Zebra/Zcash

See [`docs/zclassic.md`](docs/zclassic.md) for the full change map. In brief:

| Area | Zcash (Zebra) | Zclassic (Zebra-ZCL) |
| --- | --- | --- |
| Genesis | `00040fe8…dce08` | `0007104c…60602` |
| Equihash | (200, 9) | (200, 9) → (192, 7) at height 585,318 |
| Overwinter / Sapling | 347,500 / 419,200 | 476,969 / 476,969 |
| Blossom … NU6.1 | various | disabled (no Zclassic equivalent) |
| Founders reward | enforced | none |
| Default P2P port | 8233 | 8033 |
| Binary | `zebrad` | `zcld` |
| Network user-agent | `/Zebra:x/` | `/Zebra-ZCL:x/` |

## Documentation

- [`docs/zclassic.md`](docs/zclassic.md) — Zclassic consensus parameters, the full fork
  change map, build/run details, and the test-gating policy.
- Upstream Zebra architecture docs (still largely applicable to the engine) live in `book/`.

## License & attribution

Zebra-ZCL is a fork of [Zebra](https://github.com/ZcashFoundation/zebra) by the
[Zcash Foundation](https://zfnd.org), and retains Zebra's dual license:

- [MIT license](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

See [`NOTICE`](NOTICE) for attribution. Upstream Zebra remains the canonical Zcash node;
this fork targets the Zclassic chain only and is not affiliated with or endorsed by the
Zcash Foundation.
