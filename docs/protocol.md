# The Spindrift protocol

Spindrift sends a file as an endless stream of coded packets. Any receiver that catches enough of them, in any order and from any mix of senders, can rebuild the file. Any node that holds part of a file can send useful packets for it, so files spread across a mesh without anyone tracking who has what.

This document is for anyone building a compatible implementation. It describes what goes on the wire and how nodes behave, not how any one implementation is written.

## Status

The protocol is young, and parts of it are still being worked out. Every section is marked:

- **Settled:** implemented, tested, and not expected to change before version 1 is final.
- **Proposed:** the current design, not yet implemented. Expect changes.
- **Future:** a direction, described only so the rest of the design leaves room for it.

Until version 1 is final, nothing here is a promise of compatibility.

## Contents

1. [Conventions](#1-conventions)
2. [Terms](#2-terms)
3. [Layout: from file to pieces and blocks](#3-layout-from-file-to-pieces-and-blocks)
4. [Coding](#4-coding)
5. [Messages](#5-messages)
6. [Behavior](#6-behavior)
7. [Transports](#7-transports)
8. [Directories](#8-directories)
9. [Security considerations](#9-security-considerations)
10. [Open questions](#10-open-questions)
11. [Constants](#11-constants)
12. [Appendix: test vectors](#appendix-test-vectors)

## 1. Conventions

_Settled._

- MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).
- All multi-byte integers are unsigned and big-endian.
- Bit `i` of an integer `x` means `(x >> i) & 1`. Bit 0 is the least significant.
- Byte offsets count from 0. A range `a..b` includes `a` and excludes `b`.
- `ceil(x / y)` is division rounded up.

## 2. Terms

_Settled._

- **File:** any sequence of 1 to 1,048,576 bytes (1 MiB). The protocol moves files without knowing what they contain.
- **Key:** a file's SHA-256 hash together with its length in bytes. Two messages are about the same file exactly when their hashes and their lengths are both equal.
- **Piece:** a 196-byte slice of a file. The last piece is padded with zero bytes to 196.
- **Block:** a group of at most 128 consecutive pieces. Coding happens within a block, never across blocks.
- **Mask:** 128 bits saying which pieces of a block were combined.
- **Row:** a mask together with the XOR of the pieces it names. A data packet carries one row.
- **Mix:** a row whose mask names one or more pieces, chosen at random.
- **Rank:** the number of independent rows a node holds for a block. A block is complete when its rank equals its number of pieces.
- **Useful / redundant:** a received row is useful if it raises the block's rank, and redundant if it doesn't.
- **Node:** any participant. Every node can both send and receive.

## 3. Layout: from file to pieces and blocks

_Settled._

Every node derives the same layout from the file's length alone. That's why every data packet carries the length, and why a receiver can start from any packet.

For a file of `L` bytes:

1. **Pieces:** `P = ceil(L / 196)`.
2. **Blocks:** `B = ceil(P / 128)`.
3. **Pieces per block:** let `q = P div B` and `r = P mod B`. Blocks `0` to `r − 1` have `q + 1` pieces, and blocks `r` to `B − 1` have `q`. The pieces are spread as evenly as possible, with the larger blocks first.
4. **Which bytes a piece holds:** block `b` starts at file piece `first(b) = b × q + min(b, r)`. Piece `j` of block `b` is file piece `n = first(b) + j`, covering bytes `n × 196` up to `min((n + 1) × 196, L)`. If that's shorter than 196 bytes, which only happens for the last piece of the file, zero bytes pad it to 196.

**Why spread the pieces evenly:** filling every block to 128 would often leave a tiny last block. Senders take turns between blocks (section 6.1), so that tiny block would get as many turns as the full ones, and most of its share would be wasted.

| File length (bytes) | Pieces | Blocks | Pieces per block                 |
| ------------------- | ------ | ------ | -------------------------------- |
| 1                   | 1      | 1      | 1                                |
| 197                 | 2      | 1      | 2 (the second holds 1 byte)      |
| 25,088              | 128    | 1      | 128                              |
| 25,089              | 129    | 2      | 65, 64                           |
| 250,000             | 1,276  | 10     | 6 blocks of 128, then 4 of 127   |
| 1,048,576           | 5,350  | 42     | 16 blocks of 128, then 26 of 127 |

## 4. Coding

_Settled._

Spindrift uses random linear coding over GF(2), the field with two elements. In practice that means everything is XOR.

### 4.1 Making a row

A row for block `b` has a mask `M` and data `D`. `D` is the XOR of the zero-padded pieces `j` of block `b` for which bit `j` of `M` is set. A mask MUST NOT be zero, and MUST NOT set any bit at or above the block's number of pieces.

### 4.2 Mixing

A node can make a new row from any rows it already holds for a block: XOR their masks together and XOR their data together. The result is a valid row of the same block. This is what lets a node send useful packets before it has the whole file.

A node MUST only send rows it can make this way, from rows it holds. A node that holds every piece of a block can make any row of that block.

### 4.3 Decoding

A receiver needs, for each block, as many independent rows as the block has pieces. It can use any correct method to solve for the pieces. The reference implementation does it incrementally:

1. Keep at most one stored row per piece number. A stored row in slot `i` has `i` as its lowest set mask bit.
2. When a row arrives, look at its lowest set bit `i`. If slot `i` is empty, store the row there: it's useful. Otherwise XOR the stored row into it, which clears bit `i`, and repeat. If the mask becomes zero, the row was redundant.
3. When every slot is filled, work from the highest slot down, XORing higher rows into lower ones, until each slot `i` holds exactly piece `i`.

This needs no more memory than the block itself, about 29 KB for 128 pieces, and a node can mix from its stored rows at any point.

### 4.4 Verifying

Once every block is complete, the receiver concatenates the pieces in order, cuts the result to the file's length, and computes its SHA-256. If the hash doesn't match the key, the receiver MUST discard everything it holds for that file and start again (see section 9).

### 4.5 How many packets it takes

A block of `k` pieces needs at least `k` useful rows. With mixes chosen uniformly at random, a receiver needs on average about `k + 1.6` rows per block, however many were lost along the way. Files with several blocks need more, because some blocks finish before others and keep getting turns. In simulations at 50% loss, the extra was about 12–14% for a 250 KB file and 16–19% for a 1 MiB file.

## 5. Messages

Every message is sent whole, one message per datagram or frame, and fits within 255 bytes, the largest LoRa payload. Every message ends with a CRC-32 of all the bytes before it.

### 5.1 CRC-32

_Settled._

The CRC is the standard CRC-32 used by Ethernet, zlib and PNG: polynomial `0x04C11DB7`, processed least significant bit first (reflected polynomial `0xEDB88320`), initial value `0xFFFFFFFF`, and final XOR with `0xFFFFFFFF`. The CRC-32 of the ASCII bytes `123456789` is `0xCBF43926`. It's stored big-endian in the message's last 4 bytes.

The CRC detects accidental damage only. It's no defense against someone deliberately sending false packets, which section 9 covers.

### 5.2 The first byte: version and type

_Proposed. The current implementation writes `0x01`, a whole-byte version, and has only data packets._

The first byte of every message holds two numbers:

| Bits | Meaning                                                                              |
| ---- | ------------------------------------------------------------------------------------ |
| 7–4  | Protocol version. This document is version 1. Version 0 is reserved and never valid. |
| 3–0  | Message type.                                                                        |

| Type | Message  | First byte in version 1 |
| ---- | -------- | ----------------------- |
| 0    | Data     | `0x10`                  |
| 1    | Announce | `0x11`                  |
| 2    | Request  | `0x12`                  |
| 3    | Query    | `0x13`                  |
| 4–15 | Reserved |                         |

A receiver MUST drop a message whose version it doesn't implement, and MUST drop a message whose type it doesn't know.

Splitting the byte by nibbles keeps both numbers readable in a hex dump. It also leaves room for 15 versions and 16 types without spending a second byte on every packet.

### 5.3 Data

_Settled, except the first byte (see 5.2)._

A data message carries one row of one block of one file, along with everything a receiver needs to place it: the file's key, and the block number. It is exactly 255 bytes.

| Offset | Bytes | Field                                                                                                                 |
| ------ | ----- | --------------------------------------------------------------------------------------------------------------------- |
| 0      | 1     | Version and type (currently `0x01`; proposed `0x10`)                                                                  |
| 1      | 32    | SHA-256 of the file                                                                                                   |
| 33     | 4     | File length `L`                                                                                                       |
| 37     | 2     | Block number `b`                                                                                                      |
| 39     | 16    | Mask `M`, as one 128-bit integer. Bit `j` stands for piece `j` of block `b`, so piece 0 is the lowest bit of byte 54. |
| 55     | 196   | Row data `D`                                                                                                          |
| 251    | 4     | CRC-32 of bytes 0..251                                                                                                |

A receiver MUST check a data message in this order, and MUST drop it at the first check it fails:

1. The message is exactly 255 bytes.
2. The CRC matches.
3. The version and type are ones it implements.
4. `L` is from 1 to 1,048,576.
5. `b` is less than the number of blocks for `L`.
6. `M` is not zero.
7. `M` has no bit at or above the number of pieces in block `b`.

The CRC is checked before anything else in the message is trusted. A dropped message has the same effect as a lost one, so the protocol needs no error replies.

The 59 bytes of overhead in every data packet are a lot for a 255-byte frame. Shrinking them is planned, which is part of why version 1 isn't final.

### 5.4 Announce

_Proposed._

An announce says "I hold these files." It's broadcast now and then (section 6.3).

| Offset    | Bytes    | Field                                                                  |
| --------- | -------- | ---------------------------------------------------------------------- |
| 0         | 1        | Version and type: `0x11`                                               |
| 1         | 1        | Count `n`, from 1 to 6                                                 |
| 2         | 36 × `n` | `n` keys, each the SHA-256 (32 bytes) followed by the length (4 bytes) |
| 2 + 36`n` | 4        | CRC-32 of all the bytes before it                                      |

An announce is `6 + 36n` bytes, from 42 to 222. A receiver MUST drop it if its size doesn't match its count, or if any length is outside 1 to 1,048,576.

### 5.5 Request

_Proposed._

A request says "I want this file, and these are the blocks I still need."

| Offset | Bytes | Field                                                                                       |
| ------ | ----- | ------------------------------------------------------------------------------------------- |
| 0      | 1     | Version and type: `0x12`                                                                    |
| 1      | 32    | SHA-256 of the file                                                                         |
| 33     | 4     | File length `L`                                                                             |
| 37     | 6     | Needed blocks, as one 48-bit integer: bit `b` set means the requester still needs block `b` |
| 43     | 4     | CRC-32 of bytes 0..43                                                                       |

A request is exactly 47 bytes. A receiver MUST drop it if `L` is out of range, if the needed blocks are zero, or if any bit is set at or above the number of blocks for `L`. Six bytes cover the 42 blocks of the largest file.

**Why requests list blocks:** most of the extra packets in section 4.5 go to blocks a receiver has already finished. A sender that knows which blocks are still needed can skip the rest.

### 5.6 Query

_Proposed._

A query says "anyone, announce what you have." It has no fields.

| Offset | Bytes | Field                    |
| ------ | ----- | ------------------------ |
| 0      | 1     | Version and type: `0x13` |
| 1      | 4     | CRC-32 of byte 0         |

Announcements are deliberately rare (section 6.3), so without queries a node that has just joined could wait minutes to learn what's available.

## 6. Behavior

### 6.1 Sending data

_Settled._

- **Send random mixes only.** Choose each row a node holds for the block independently, with probability 1/2, and XOR the chosen rows. Senders MUST NOT send a zero mask, and SHOULD NOT deliberately send plain pieces. When several senders send plain pieces they repeat each other, and receivers end up waiting on their last few gaps. A random mix may happen to name a single piece now and then, and that's fine.
- **Take turns between blocks,** skipping blocks the node holds no rows for. Start at a randomly chosen block, so different senders don't move in step.
- **Send as soon as you hold anything.** A node that has received even one useful row for a block can send mixes of that block. This matters most when a file crosses several hops, or when the original sender disappears.
- **Pace sending.** A node sends at a configured rate, rather than as fast as the link allows.
- **Use real randomness.** Each node MUST seed its randomness independently, for example from the operating system. Two nodes with the same seed send the same packets, so the second one adds nothing.

### 6.2 Receiving data

_Settled._

- Drop messages that fail any check in section 5.3.
- Ignore messages the node sent itself. Some links echo a sender's own broadcasts back to it (section 7.1).
- Use every valid data packet for a file the node wants, whoever sent it, whether or not the node asked for it.
- After rebuilding, verify the file (section 4.4).

### 6.3 Announcing

_Proposed._

A node announces the files it holds completely. Announcements follow the [Trickle algorithm (RFC 6206)](https://www.rfc-editor.org/rfc/rfc6206): quick when something is new, then less and less often, and suppressed when others have already said the same thing. Each file a node holds gets its own timer:

1. The timer's interval `I` starts at `Imin`. In each interval, pick a random time `t` between `I/2` and `I`, and set a counter `c` to 0.
2. Each time the node hears someone else announce this file, add 1 to `c`.
3. At time `t`, if `c` is less than `k`, include the file in the node's next announce. Otherwise stay quiet: someone else has already said it.
4. At the end of the interval, double `I`, up to `Imax`.
5. Reset `I` to `Imin` when the node newly holds the file, or when it hears a query.

When several files are due at about the same time, the node puts up to six of them in one announce.

The proposed defaults are `Imin` = 8 seconds, `Imax` = 10 minutes and `k` = 1. `Imax` SHOULD be configurable: a repeater on a busy channel might announce every 10 minutes, and one on an idle LAN much more often.

### 6.4 Requesting and streaming

_Proposed._

Requests are _soft state_: they fade unless they're repeated. Nobody sends acknowledgements or "done" messages, so a lost message costs a few seconds and never leaves a node stuck.

- **Requesting:** a node that wants a file sends a request for it every `R` seconds, listing the blocks it still needs, until it has rebuilt the file.
- **Streaming:** a block of a file is _in demand_ until `H` seconds after the last request that listed it. A node that holds any rows of an in-demand block streams data packets for it. Its turns are shared among the in-demand files, then among the in-demand blocks of each file. When nothing is in demand, the node sends no data.
- **Relaying:** a node that wants a file and holds part of it does both: it requests the blocks it lacks and streams the blocks others need.

The proposed defaults are `R` = 3 seconds and `H` = 10 seconds, so a stream survives two lost requests in a row. A requester SHOULD add a small random jitter to `R`, so requesters don't fall into step.

A node SHOULD also limit how many files it rebuilds at once. A 1 MiB file in progress needs about 1.2 MB of memory.

## 7. Transports

Spindrift needs only a way to broadcast datagrams of up to 255 bytes to nearby nodes. Nodes are never addressed, because every message is for everyone in range.

### 7.1 UDP over IPv6 multicast

_Settled for data. The numbers below are placeholders: neither is registered with IANA._

- One message per UDP datagram.
- Group `ff02::5d`, which is link-local: it reaches one hop and is never routed. Port `4656`. Implementations MUST let both be configured.
- A node joins the group on one interface, and sends from that interface's link-local address.
- Turn multicast loopback off. A node MUST also ignore datagrams from its own address, because some bridges echo multicast back out the port it came in on, Docker's among them.

### 7.2 LoRa, packet radio and HF

_Future._ One message per frame. These links are why messages are capped at 255 bytes, and why announcements are rare and control messages are short.

On amateur radio bands, regulations generally forbid encrypting or otherwise obscuring a message's meaning. Spindrift's messages are plain and fully specified here, and that's intentional.

## 8. Directories

_Future._

The transfer layer moves files named by their keys. It doesn't know about filenames or folders. A **directory** is just another file: a list of entries (name, hash, length), where an entry can itself be a directory. Git trees, IPFS and BitTorrent work in a similar way.

So a node can announce a single key, the root directory of everything it shares. Others fetch that directory, read it, and request the entries they want, which makes browsing nothing more than fetching files. Filenames live in directories, so they never have to cross the transfer layer. When signatures arrive, signing a directory vouches for everything it lists.

The directory format will be specified separately, as a layer on top of this one.

## 9. Security considerations

- **The CRC only stops noise.** Anyone can send a false data packet with a valid CRC. One false row spoils its block, and nodes that mix from that block can spread the damage. The SHA-256 check (section 4.4) catches it, but only at the end, and the remedy is to discard the whole file and start again. Signatures, planned for later, are the real defense.
- **Requests make others send.** One request makes every holder stream, so a stream of forged requests could use up a channel's airtime. Limiting how much any one requester can trigger is left for later.
- **Announcements can lie.** A node can claim to hold a file it doesn't. The cost is mostly wasted requests.
- **Nothing is confidential.** Every message is readable by anyone in range. That's deliberate, since amateur radio rules generally forbid encryption anyway (section 7.2).

## 10. Open questions

1. **What a node wants:** everything it hears announced, up to a limit, or only an explicit list? "Everything" moves toward full sync, which is out of scope for now.
2. **Who streams:** every node holding any rows of an in-demand block (as section 6.4 proposes), or only nodes holding the complete file?
3. **Timer defaults:** `Imin`, `Imax`, `k`, `R` and `H` above are first guesses.
4. **Smaller data packets:** the 59 bytes of per-packet overhead, mostly the 32-byte hash and the 16-byte mask, could be cut down, for example with a shorter transfer ID or a seed that generates the mask.
5. **Request floods:** how far to go in limiting them before signatures arrive.

## 11. Constants

| Name                      | Value                                  | Status            |
| ------------------------- | -------------------------------------- | ----------------- |
| Piece size                | 196 bytes                              | Settled           |
| Pieces per block, at most | 128                                    | Settled           |
| File length               | 1 to 1,048,576 bytes                   | Settled           |
| Blocks per file, at most  | 42                                     | Settled           |
| Data message size         | 255 bytes                              | Settled           |
| Protocol version          | 1                                      | Proposed (4 bits) |
| Message types             | 0 data, 1 announce, 2 request, 3 query | Proposed          |
| Keys per announce         | 1 to 6                                 | Proposed          |
| `Imin`, `Imax`, `k`       | 8 s, 10 min, 1                         | Proposed          |
| `R`, `H`                  | 3 s, 10 s                              | Proposed          |
| IPv6 group and port       | `ff02::5d`, 4656                       | Placeholder       |

## Appendix: test vectors

_Settled._ The reference implementation checks itself against these in `spindrift-core/tests/protocol_vectors.rs`.

### CRC-32

The CRC-32 of the ASCII bytes `123456789` is `0xCBF43926`.

### A data packet

- **The file:** 400 bytes, where byte `i` is `i mod 251`. That's 3 pieces in 1 block. The third piece holds 8 bytes plus 188 bytes of padding.
- **SHA-256:** `358dece80234759cc7cceb5771b653fc80b6c0374757c3d6d1511eef6e40742b`
- **The packet:** block 0, mask `0b101`, so the row is piece 0 XOR piece 2. The first byte is `0x01`, the current implementation's version byte. Under section 5.2 it would be `0x10`, and the CRC would change with it.

```
0000  01 35 8d ec e8 02 34 75 9c c7 cc eb 57 71 b6 53
0010  fc 80 b6 c0 37 47 57 c3 d6 d1 51 1e ef 6e 40 74
0020  2b 00 00 01 90 00 00 00 00 00 00 00 00 00 00 00
0030  00 00 00 00 00 00 05 8d 8f 8d 93 95 97 95 93 08
0040  09 0a 0b 0c 0d 0e 0f 10 11 12 13 14 15 16 17 18
0050  19 1a 1b 1c 1d 1e 1f 20 21 22 23 24 25 26 27 28
0060  29 2a 2b 2c 2d 2e 2f 30 31 32 33 34 35 36 37 38
0070  39 3a 3b 3c 3d 3e 3f 40 41 42 43 44 45 46 47 48
0080  49 4a 4b 4c 4d 4e 4f 50 51 52 53 54 55 56 57 58
0090  59 5a 5b 5c 5d 5e 5f 60 61 62 63 64 65 66 67 68
00a0  69 6a 6b 6c 6d 6e 6f 70 71 72 73 74 75 76 77 78
00b0  79 7a 7b 7c 7d 7e 7f 80 81 82 83 84 85 86 87 88
00c0  89 8a 8b 8c 8d 8e 8f 90 91 92 93 94 95 96 97 98
00d0  99 9a 9b 9c 9d 9e 9f a0 a1 a2 a3 a4 a5 a6 a7 a8
00e0  a9 aa ab ac ad ae af b0 b1 b2 b3 b4 b5 b6 b7 b8
00f0  b9 ba bb bc bd be bf c0 c1 c2 c3 2b 86 6e 04
```

Reading it field by field:

- `01` is the version.
- `35 8d … 74 2b` is the SHA-256.
- `00 00 01 90` is the length, 400.
- `00 00` is block 0.
- `00 … 00 05` is the mask, `0b101`.
- `8d 8f 8d 93 95 97 95 93` is piece 0's first 8 bytes XORed with piece 2's 8 real bytes. Piece 2 holds bytes 392 to 399 of the file, which are `8d` to `94`.
- `08 09 …` continues piece 0 unchanged, because piece 2 is zero padding from there on.
- `2b 86 6e 04` is the CRC.
