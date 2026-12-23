# Spindrift

Spindrift sends a file as an endless stream of coded packets. Any receiver that catches enough of them, in any order and from any mix of senders, can rebuild the file.

The name: spindrift is the spray blown off the tops of waves. It doesn't matter which droplets you catch.

Every packet is a random XOR of some of the file's pieces, so a receiver never asks for anything to be sent again. It just keeps listening until it has enough. Any node that holds part of a file can make new useful packets from it, so a file can spread through a mesh even after its original sender is gone. Packets are at most 255 bytes, the largest LoRa frame, and the decoder needs about 29 KB of memory per block of 128 pieces.

The long-term aim is a transfer layer for a mesh that syncs signed, content-addressed files over LoRa, packet radio, HF and Ethernet, including small boards like the ESP32.

## Status

An early prototype. It works over IPv6 multicast between Docker containers. The protocol isn't final, and nothing is stable yet.

## The protocol

The wire format and the rules nodes follow are specified in [docs/protocol.md](docs/protocol.md), with test vectors, for anyone who wants to build a compatible implementation.

## Layout

- `spindrift-core`: the codec, the packet format and file verification. It's `no_std`, and never touches a network, clock, file or random number generator.
- `spindrift-node`: a command-line node that sends and receives over IPv6 UDP multicast.

## Try it

You need Rust, and Docker for the multi-node demo.

```sh
cargo test --workspace

# Cut a file into packets, lose half of them, and rebuild it.
cargo run --release --example rebuild -- <any file up to 1 MiB> --loss 50
```

The three-node demo streams `demo/file` from a seed to two other nodes, which also help each other:

```sh
mkdir -p demo/out/alice demo/out/bob
head -c 250000 /dev/urandom > demo/file
docker compose up --build -d seed alice
docker compose up -d bob                 # joins late and hears both
docker compose stop seed                 # do alice and bob finish without it?
docker compose logs -f alice bob
docker compose down
```

Rebuilt files appear in `demo/out/<node>/`, named by their SHA-256.

## License

[AGPL-3.0-or-later](LICENSE).
