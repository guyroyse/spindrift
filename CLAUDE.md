# Spindrift

Send a file as an endless stream of coded packets. Any receiver that catches enough of them, in any order, from any mix of senders, can rebuild the file.

The name: spindrift is spray blown off the tops of waves. It doesn't matter which droplets you catch.

## Goal

Build a working prototype quickly. Longer term, this becomes the transfer layer for a mesh that syncs signed, hash-named content over LoRa, packet radio, HF, and Ethernet, including on small boards like the ESP32.

## Working with me

- I've written some Rust, but not a lot. Briefly explain the parts that aren't obvious.
- Tell me the reasoning behind design decisions. I want to know how to build things like this, not derive the math.
- Work one milestone at a time, and end each with something I can run.
- If my `code-like-guy` skills are available, use them.

## The codec

We use our own random linear coding, where everything is XOR. `codec.rs`, next to this file, is a working starting point. Move it into `spindrift-core`, give it tests, and reshape it to fit my style.

1. A file is cut into 223-byte pieces, and the pieces are grouped into blocks of at most 128.
2. A packet is the XOR of a random selection of one block's pieces, plus a 128-bit mask saying which ones.
3. A receiver cancels what it already knows out of each arriving packet and keeps whatever is left. If nothing is left, the packet was redundant.
4. When a block has as many rows as pieces, back-substitution recovers the pieces.

**Why not the `raptorq` crate?** We tried it. It needs slightly fewer packets, but a node can't make new packets until it has the whole file, and decoding 25 KB peaked at about 500 KB of memory. Ours takes about 31 KB per block and can mix at any time.

**Any node can send as soon as it holds anything.** Mixing uses whatever rows it has, finished or not. This matters most when a file crosses several hops, or when the original sender disappears.

### Sending rules

- **Within a block, send random mixes only.** Never send plain pieces. Several senders would repeat each other, and receivers would wait on their last few gaps.
- **Between blocks, take turns,** skipping blocks where the node holds nothing. Start at a random block so senders don't move in step.
- **Make blocks nearly equal.** For K pieces, use `ceil(K / 128)` blocks and spread the pieces evenly, with the larger blocks first. Filling each block to 128 can leave a tiny last block, and taking turns then wastes most of its share of the airtime.

## Structure

A Cargo workspace:

- `spindrift-core`: codec, blocks, packet format, file verification.
- `spindrift-node`: command-line program with UDP multicast and files. Runs in Docker.

**The rule that matters most:** `spindrift-core` never touches a network, clock, file, or random number generator. Callers pass those things in, including the random numbers used for mixing. Keep it `no_std`. The codec itself needs no heap.

## Commands

- Build: `cargo build --workspace`
- Suite: `cargo test --workspace`
- One unit's tests: `cargo test -p spindrift-core --lib <module>::tests::`
- Check: `cargo mutants -f <source file>`, for example `cargo mutants -f spindrift-core/src/row.rs`. To check one unit while other parts of the workspace are broken mid-change, scope it to the library and the unit's own tests: `cargo mutants -C --lib -f spindrift-core/src/row.rs -- row::tests::`. Filter on `<module>::tests::`, since a bare `row::` also matches other units' test names. The threshold is zero missed mutants: it exits non-zero if any survive or time out. Unviable mutants (ones that don't compile) don't count.

- Rebuild example (no network): `cargo run --release --example rebuild -- <file> --loss 50`
- Three-node demo (IPv6 link-local multicast on a Docker bridge; the file to send goes in `demo/file`, rebuilt files land in `demo/out/<node>/`, and `demo/` is git-ignored). Make `demo/out/alice` and `demo/out/bob` first, or Docker creates them owned by root:
  - `docker compose up --build -d seed alice`
  - `docker compose up -d bob` (joins late and hears both)
  - `docker compose stop seed` (alice and bob finish only if together they heard enough)
  - `docker compose logs -f alice bob`, then `docker compose down`

Each unit's tests live in a separate file, `src/<module>/tests.rs`, wired in with `#[cfg(test)] mod tests;`.

## Protocol

The wire format and node behavior are specified in [docs/protocol.md](docs/protocol.md), written for people building compatible implementations as well as for us. It is the single source of truth: when code and spec disagree, one of them is wrong, so fix it or raise it. Mark each section *settled*, *proposed* or *future*, and keep `spindrift-core/tests/protocol_vectors.rs` in step with its test vectors.

Implementation notes that aren't part of the protocol:

- Use `crc32fast` and `sha2` with `default-features = false`, so the core stays `no_std`.
- A false packet with a valid CRC spoils its block. For now, discard the whole transfer and start again; signatures come later.

## Milestones

1. **Core.** Encode, decode, and verify, with tests that drop, shuffle, duplicate, and corrupt packets. Cover one-piece files, exact block boundaries, and one byte over.
2. **Two containers.** One streams a file forever over UDP multicast on a Docker bridge network. The other starts at any time and rebuilds it. Include a setting that randomly drops received packets.
3. **Three containers.** Every node sends mixes as soon as it holds anything. A third joins late and hears both. Log how many useful and redundant packets came from each sender. Then stop the original sender early and see whether the others finish from each other. They can only if, together, they heard enough.
4. **Many files.** Each node shares a folder. Nodes announce the hashes they hold and request the ones they want, and streaming happens only on request.

## Watch out for

- Pace the senders, with a configurable rate. Docker's network is fast enough to overflow receive buffers, and an unpaced demo ends before you can watch it.
- A node hears its own multicast packets unless loopback is off. Ignore them.
- Seed each node's randomness from the operating system. Two nodes with the same seed send the same packets.
- A `Block` is about 31 KB. That's fine on a laptop's stack, but not on a small board's.

## What to expect

From quick simulations, not real networks:

- One full block takes about 130 received packets for 128 pieces, however many are lost along the way.
- Files with several blocks need more, because some blocks finish before others and keep getting packets. At 50% loss, the extra was about 8% for a 250 KB file and 19% for 1 MiB (one seed, with 223-byte pieces; earlier runs with 196-byte pieces gave 12–14% and 16–19%).

## Not yet

Signatures, encryption, sync, routing, radio simulation, ESP32 support. Don't build toward these beyond the rules above.
