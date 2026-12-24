# The Spindrift protocol

Spindrift sends a file as an endless stream of coded packets. Any receiver that catches enough of them, in any order and from any mix of senders, can rebuild the file. Any node that holds part of a file can send useful packets for it, so files spread across a mesh without anyone tracking who has what.

This document is for anyone building a compatible implementation. It describes what goes on the wire and how nodes behave, not how any one implementation is written.

## Status

The protocol is young, and parts of it are still being worked out. Every section is marked:

- **Settled:** implemented, tested, and not expected to change before version 1 is final.
- **Proposed:** the current design, not yet implemented. Expect changes.
- **Future:** a direction, described only so the rest of the design leaves room for it.
- **Informative:** background and estimates that help an implementer, with no requirements in them.

Until version 1 is final, nothing here is a promise of compatibility.

The data format in this document (223-byte pieces, a 32-byte header and the first byte of section 5.2) is proposed, and replaces the one implemented through milestone 3, which used 196-byte pieces and a 59-byte header. Sections that depend on it say so.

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

_Settled, except the piece size, which is proposed._

- **File:** any sequence of 1 to 1,048,576 bytes (1 MiB). The protocol moves files without knowing what they contain.
- **Key:** a file's SHA-256 hash together with its length in bytes. Two messages are about the same file exactly when their hashes and their lengths are both equal.
- **ID:** the first 8 bytes of a file's SHA-256 hash. Data packets carry the ID and the length instead of the full key, to save space.
- **Piece:** a 223-byte slice of a file. The last piece is padded with zero bytes to 223.
- **Block:** a group of at most 128 consecutive pieces. Coding happens within a block, never across blocks.
- **Mask:** 128 bits saying which pieces of a block were combined.
- **Row:** a mask together with the XOR of the pieces it names. A data packet carries one row.
- **Mix:** a row whose mask names one or more pieces, chosen at random.
- **Rank:** the number of independent rows a node holds for a block. A block is complete when its rank equals its number of pieces.
- **Useful / redundant:** a received row is useful if it raises the block's rank, and redundant if it doesn't.
- **Node:** any participant. Every node can both send and receive.

## 3. Layout: from file to pieces and blocks

_Settled, except the piece size, which is proposed._

Every node derives the same layout from the file's length alone. That's why every data packet carries the length, and why a receiver can start from any packet.

For a file of `L` bytes:

1. **Pieces:** `P = ceil(L / 223)`.
2. **Blocks:** `B = ceil(P / 128)`.
3. **Pieces per block:** let `q = P div B` and `r = P mod B`. Blocks `0` to `r − 1` have `q + 1` pieces, and blocks `r` to `B − 1` have `q`. The pieces are spread as evenly as possible, with the larger blocks first.
4. **Which bytes a piece holds:** block `b` starts at file piece `first(b) = b × q + min(b, r)`. Piece `j` of block `b` is file piece `n = first(b) + j`, covering bytes `n × 223` up to `min((n + 1) × 223, L)`. If that's shorter than 223 bytes, which only happens for the last piece of the file, zero bytes pad it to 223.

**Why spread the pieces evenly:** filling every block to 128 would often leave a tiny last block. Senders take turns between blocks (section 6.1), so that tiny block would get as many turns as the full ones, and most of its share would be wasted.

| File length (bytes) | Pieces | Blocks | Pieces per block                 |
| ------------------- | ------ | ------ | -------------------------------- |
| 1                   | 1      | 1      | 1                                |
| 224                 | 2      | 1      | 2 (the second holds 1 byte)      |
| 28,544              | 128    | 1      | 128                              |
| 28,545              | 129    | 2      | 65, 64                           |
| 250,000             | 1,122  | 9      | 6 blocks of 125, then 3 of 124   |
| 1,048,576           | 4,703  | 37     | 4 blocks of 128, then 33 of 127  |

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

This needs no more memory than the block itself, about 31 KB for 128 pieces, and a node can mix from its stored rows at any point.

### 4.4 Verifying

Once every block is complete, the receiver concatenates the pieces in order, cuts the result to the file's length, and computes its SHA-256. If the hash doesn't match the key, the receiver MUST discard everything it holds for that file and start again (see section 9).

### 4.5 How many packets it takes

A block of `k` pieces needs at least `k` useful rows. With mixes chosen uniformly at random, a receiver needs on average about `k + 1.6` rows per block, however many were lost along the way. Files with several blocks need more, because some blocks finish before others and keep getting turns. In simulations with 196-byte pieces at 50% loss, the extra was about 12–14% for a 250 KB file and 16–19% for a 1 MiB file.

## 5. Messages

Every message is sent whole, one message per datagram or frame, and fits within 255 bytes. That's the largest payload of a LoRa frame, the smallest link Spindrift is meant for. A message that fits in one frame is never split, so a lost frame never takes part of a message with it. Every message ends with a CRC-32 of all the bytes before it.

Fields don't have to fall on byte boundaries. Where several small fields share bytes, they're packed into one big-endian integer and read with shifts and masks.

### 5.1 CRC-32

_Settled._

The CRC is the standard CRC-32 used by Ethernet, zlib and PNG: polynomial `0x04C11DB7`, processed least significant bit first (reflected polynomial `0xEDB88320`), initial value `0xFFFFFFFF`, and final XOR with `0xFFFFFFFF`. The CRC-32 of the ASCII bytes `123456789` is `0xCBF43926`. It's stored big-endian in the message's last 4 bytes.

The CRC detects accidental damage only. It's no defense against someone deliberately sending false packets, which section 9 covers.

### 5.2 The first byte: version and type

_Proposed. The current implementation writes `0x01`, a whole-byte version, and has only data packets._

The top 6 bits of every message's first byte hold two numbers:

| Bits | Meaning                                                                              |
| ---- | ------------------------------------------------------------------------------------ |
| 7–5  | Protocol version. This document is version 1. Version 0 is reserved and never valid. |
| 4–2  | Message type.                                                                        |
| 1–0  | Part of the next field in a data message. Reserved in every other message: senders MUST set them to 0, and receivers MUST ignore them. |

| Type | Message  | First byte in version 1 |
| ---- | -------- | ----------------------- |
| 0    | Data     | `0x20` to `0x23`        |
| 1    | Announce | `0x24`                  |
| 2    | Request  | `0x28`                  |
| 3    | Query    | `0x2C`                  |
| 4–7  | Reserved |                         |

A receiver MUST drop a message whose version it doesn't implement, and MUST drop a message whose type it doesn't know.

**Why so few bits:** only data packets are sent thousands of times, so only they need to be tight. Three bits leave room for seven versions, and versions should be rare. Three bits of type leave four types free, and if they ever run out, type 7 can become an escape to a second type byte. Every message starts the same way, so a receiver reads one byte and knows what it has.

### 5.3 Data

_Proposed. It replaces the implemented format, which had a whole-byte version, the full SHA-256, a 4-byte length, a 2-byte block number and 196 bytes of data._

A data message carries one row of one block of one file, along with everything a receiver needs to place it: which file, its length, and the block number. It is exactly 255 bytes, with 32 bytes of overhead.

| Offset | Bytes | Field                                                                                                                 |
| ------ | ----- | --------------------------------------------------------------------------------------------------------------------- |
| 0      | 4     | The header word, below                                                                                                |
| 4      | 8     | ID: the first 8 bytes of the file's SHA-256                                                                           |
| 12     | 16    | Mask `M`, as one 128-bit integer. Bit `j` stands for piece `j` of block `b`, so piece 0 is the lowest bit of byte 27. |
| 28     | 223   | Row data `D`                                                                                                          |
| 251    | 4     | CRC-32 of bytes 0..251                                                                                                |

The header word is one 32-bit integer:

| Bits  | Field                                                    |
| ----- | -------------------------------------------------------- |
| 31–29 | Version                                                  |
| 28–26 | Type: 0                                                  |
| 25–20 | Block number `b`, from 0 to 63                           |
| 19–0  | `L − 1`, where `L` is the file length, from 1 to 1,048,576 |

Storing `L − 1` fits every allowed length in exactly 20 bits, since a file is never empty. A receiver identifies the file by its ID and length together.

A receiver MUST check a data message in this order, and MUST drop it at the first check it fails:

1. The message is exactly 255 bytes.
2. The CRC matches.
3. The version and type are ones it implements.
4. `b` is less than the number of blocks for `L`.
5. `M` is not zero.
6. `M` has no bit at or above the number of pieces in block `b`.

Every value the length field can hold is a valid length, so it needs no check of its own. The CRC is checked before anything else in the message is trusted. A dropped message has the same effect as a lost one, so the protocol needs no error replies.

**Why an 8-byte ID instead of the full hash:** it saves 24 bytes in every data packet. Two files can only be confused if their packets reach the same node while both are being rebuilt, and with 64 bits that's vanishingly unlikely: about 1 in 37 trillion among 1,000 files in flight at once, before the length makes it rarer still. If it does happen, the rebuilt file fails its hash check. Announces and requests carry the full hash, so a node can also notice two different hashes that share an ID. A deliberate match would take about 2^64 hashes, and an attacker has easier ways to spoil a transfer anyway (section 9).

**Why not send a seed instead of the mask:** a seed would save 12 more bytes, and a node holding the original pieces could use one. But a relay mixes the rows it holds, and each of those is already a mix, so the mask it sends depends on what it holds, not just on a seed. Seeds would stop relays from sending what they hold.

### 5.4 Announce

_Proposed._

An announce says "I hold these files." It's broadcast now and then (section 6.3).

| Offset    | Bytes    | Field                                                                  |
| --------- | -------- | ---------------------------------------------------------------------- |
| 0         | 1        | Version and type: `0x24`                                               |
| 1         | 1        | Count `n`, from 1 to 7                                                 |
| 2         | 35 × `n` | `n` keys, each the SHA-256 (32 bytes) followed by the length `L` (3 bytes) |
| 2 + 35`n` | 4        | CRC-32 of all the bytes before it                                      |

An announce is `6 + 35n` bytes, from 41 to 251. A receiver MUST drop it if its size doesn't match its count, or if any length is outside 1 to 1,048,576.

### 5.5 Request

_Proposed._

A request says "I want this file, and these are the blocks I still need."

| Offset | Bytes | Field                                                                                       |
| ------ | ----- | ------------------------------------------------------------------------------------------- |
| 0      | 1     | Version and type: `0x28`                                                                    |
| 1      | 32    | SHA-256 of the file                                                                         |
| 33     | 3     | File length `L`                                                                             |
| 36     | 5     | Needed blocks, as one 40-bit integer: bit `b` set means the requester still needs block `b` |
| 41     | 4     | CRC-32 of bytes 0..41                                                                       |

A request is exactly 45 bytes. A receiver MUST drop it if `L` is out of range, if the needed blocks are zero, or if any bit is set at or above the number of blocks for `L`. Five bytes cover the 37 blocks of the largest file.

**Why requests list blocks:** most of the extra packets in section 4.5 go to blocks a receiver has already finished. A sender that knows which blocks are still needed can skip the rest.

### 5.6 Query

_Proposed._

A query says "anyone, announce what you have." It has no fields.

| Offset | Bytes | Field                    |
| ------ | ----- | ------------------------ |
| 0      | 1     | Version and type: `0x2C` |
| 1      | 4     | CRC-32 of byte 0         |

Announcements are deliberately rare (section 6.3), so without queries a node that has just joined could wait minutes to learn what's available.

## 6. Behavior

### 6.1 Sending data

_Settled._

- **Send random mixes only.** Choose each row a node holds for the block independently, with probability 1/2, and XOR the chosen rows. Senders MUST NOT send a zero mask, and SHOULD NOT deliberately send plain pieces. When several senders send plain pieces they repeat each other, and receivers end up waiting on their last few gaps. A random mix may happen to name a single piece now and then, and that's fine.
- **Take turns between blocks,** skipping blocks the node holds no rows for. Start at a randomly chosen block, so different senders don't move in step.
- **Send as soon as you hold anything.** A node that has received even one useful row for a block can send mixes of that block. This matters most when a file crosses several hops, or when the original sender disappears.
- **Pace sending.** A node sends at a configured rate, rather than as fast as the link allows. It MUST NOT send faster than that rate, or past any duty-cycle limit its link has, whatever it hears. This is also what bounds the damage from a flood of requests (section 9).
- **Use real randomness.** Each node MUST seed its randomness independently, for example from the operating system. Two nodes with the same seed send the same packets, so the second one adds nothing.

### 6.2 Receiving data

_Settled._

- Drop messages that fail any check in section 5.3.
- Ignore messages the node sent itself. Some links echo a sender's own broadcasts back to it (section 7.1).
- A node MAY keep any valid data packet it hears, whoever sent it, whether or not anyone asked for it. Which files it keeps is local policy (section 6.5).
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

The values are configurable, and their defaults belong to the transport (section 7), since a fast LAN and a slow radio channel need very different ones. Nodes MAY use different values and still work together: those with shorter timers just announce more than their share. Nodes on the same channel SHOULD use the same values.

A node SHOULD send a query when it starts, so it hears what its neighbors hold within about `Imin`, rather than waiting up to `Imax`.

### 6.4 Requesting and streaming

_Proposed._

Requests are _soft state_: they fade unless they're repeated. Nobody sends acknowledgements or "done" messages, so a lost message costs a few seconds and never leaves a node stuck.

- **Requesting:** a node that wants a file, usually because a client asked it for one (section 6.5), sends a request for it every `R` seconds, listing the blocks it still needs, until it has rebuilt the file.
- **Streaming:** a block of a file is _in demand_ until `H` seconds after the last request that listed it. Any node that holds rows of an in-demand block MAY stream data packets for it, even if it doesn't hold the whole file. Its mixes are useful to a requester whose rows don't already cover them, and they keep a transfer going when the original sender has gone. On a fast link, every such node SHOULD stream. On a shared, slow channel see open question 1. Its turns are shared among the in-demand files, then among the in-demand blocks of each file. When nothing is in demand, the node sends no data.
- **Relaying:** a node that wants a file and holds part of it does both: it requests the blocks it lacks and streams the blocks others need.

Both are configurable, with defaults that belong to the transport (section 7). A requester uses its own `R` and a holder its own `H`, so the one rule nodes MUST share is `H` ≥ 3 × `R`. That way a stream survives two lost requests in a row, rather than stopping and restarting between requests. A requester SHOULD add a small random jitter to `R`, so requesters don't fall into step.

A node SHOULD limit how many files it streams at once, so that requests for many files get no more of its turns than one busy file does. Which files it serves is local policy (section 6.5).

A node SHOULD also limit how many files it rebuilds at once. A 1 MiB file in progress needs about 1.2 MB of memory, which is more than a small board like a plain ESP32 has. Such a node can keep its rows in flash, or set a lower size limit (section 6.5).

### 6.5 Local policy

_Proposed._

Three decisions belong to each node, not to the protocol. Nodes that decide them differently still work together:

- **What to keep:** which files to capture from data packets it overhears, including ones it never requested. Capturing costs no airtime, since the packets are already there, but each file in progress costs memory.
- **What to request:** which files to ask for. Requests are usually triggered by a client, such as a user's program asking the node for a hash. A node MAY request any file it hears announced.
- **What to stream:** which in-demand blocks to send data for, within the rules of section 6.4.
- **How big a file to take on:** a node SHOULD set a size limit for each link, and MAY ignore announces for files above it. Announces carry the length, so a node knows a file's size before asking for it.

A transfer can take days. Packets from different days and different senders combine just as well, so a node on a slow or intermittent link can collect a file a little at a time. A node that does this SHOULD keep its rows across restarts.

How a client talks to its node is not part of this protocol. A node will typically offer a local interface for requesting a file by its key and for listing the files it has heard announced. The node needs that list anyway, since it counts announces for Trickle (section 6.3).

## 7. Transports

Spindrift needs only a way to broadcast datagrams of up to 255 bytes to nearby nodes. Nodes are never addressed, because every message is for everyone in range.

### 7.1 UDP over IPv6 multicast

_Settled for data. The numbers below are placeholders: neither is registered with IANA._

- One message per UDP datagram.
- Group `ff02::5d`, which is link-local: it reaches one hop and is never routed. Port `4656`. Implementations MUST let both be configured.
- A node joins the group on one interface, and sends from that interface's link-local address.
- Turn multicast loopback off. A node MUST also ignore datagrams from its own address, because some bridges echo multicast back out the port it came in on, Docker's among them.
- Timer defaults: `Imin` = 8 s, `Imax` = 10 min, `k` = 1, `R` = 3 s, `H` = 10 s. These are first guesses, proposed rather than settled.

### 7.2 LoRa, packet radio and HF

_Future._ One message per frame. These links are why messages are capped at 255 bytes, and why announcements are rare and control messages are short.

On amateur radio bands, regulations generally forbid encrypting or otherwise obscuring a message's meaning. Spindrift's messages are plain and fully specified here, and that's intentional.

### 7.3 What to expect on slow links

_Informative._

Transfers over radio are slow. These are estimates from the standard LoRa airtime formula, with 223-byte pieces and about 13% extra packets, on a channel used for nothing else:

| LoRa setting                         | Per packet | 1 KB  | 25 KB   | 1 MiB  |
| ------------------------------------ | ---------- | ----- | ------- | ------ |
| SF7, 125 kHz (fastest, shortest range) | 0.4 s    | 2 s   | 1 min   | 36 min |
| SF9, 125 kHz                         | 1.3 s      | 8 s   | 2.5 min | 2 h    |
| SF11, 250 kHz                        | 2.1 s      | 13 s  | 4 min   | 3 h    |
| SF12, 125 kHz (longest range)        | 9 s        | 54 s  | 18 min  | 13 h   |

Where a duty-cycle limit applies, such as 1% on much of Europe's 868 MHz band, multiply by 100. Over radio, Spindrift suits small files, such as messages, records and directories, or larger ones collected slowly (section 6.5).

## 8. Directories

_Future._

The transfer layer moves files named by their keys. It doesn't know about filenames or folders. A **directory** is just another file: a list of entries (name, hash, length), where an entry can itself be a directory. Git trees, IPFS and BitTorrent work in a similar way.

So a node can announce a single key, the root directory of everything it shares. Others fetch that directory, read it, and request the entries they want, which makes browsing nothing more than fetching files. Filenames live in directories, so they never have to cross the transfer layer. When signatures arrive, signing a directory vouches for everything it lists.

The directory format will be specified separately, as a layer on top of this one.

## 9. Security considerations

- **The CRC only stops noise.** Anyone can send a false data packet with a valid CRC. One false row spoils its block, and nodes that mix from that block can spread the damage. The SHA-256 check (section 4.4) catches it, but only at the end, and the remedy is to discard the whole file and start again. Signatures, planned for later, are the real defense.
- **Requests make others send.** One small request makes every holder stream for `H` seconds, so a stream of forged requests could keep a channel busy. Nodes can't yet tell a real requester from a forger: requests carry no identity, and a link's source address, where there is one, can be faked. Until signatures arrive, the protocol limits the damage instead:
  - A node never sends faster than its configured rate (section 6.1), so a flood can make nodes stream all the time, but never faster.
  - A node limits how many files it streams at once (section 6.4), so requests for many files can't crowd out the rest.
  - A stream stops `H` seconds after the last request, so keeping nodes busy costs the forger a steady stream of requests, not one message.

  A query can't be used the same way: Trickle still limits each node to at most one announce per file every `Imin`, and suppression usually leaves only one node announcing.

  _Future:_ a request could carry a signature from a known key, about 141 bytes in all, and nodes could serve trusted keys first. On amateur radio, stations must identify themselves anyway, so requests there will likely carry an identity regardless.
- **Announcements can lie.** A node can claim to hold a file it doesn't. The cost is mostly wasted requests.
- **Signatures will live in files, not packets.** _Future._ Files are named by their hashes, so signing a hash vouches for the file. A signature and its public key (96 bytes for Ed25519) are too big for every data packet, and don't need to be there. They'll travel as files, most likely in signed directories (section 8), so the transfer layer never has to know about them. Signatures don't solve false packets, though. A relay's mixes are new packets nobody signed, so the publisher's signature can't cover them. Checking the hash after rebuilding stays the defense. A signed list of short per-block hashes could later limit the damage to one block instead of the whole file.
- **Nothing is confidential.** Every message is readable by anyone in range. That's deliberate, since amateur radio rules generally forbid encryption anyway (section 7.2).

## 10. Open questions

1. **Airtime on shared channels:** on a slow channel such as LoRa, several nodes streaming the same block mostly cost airtime and collisions. "Stay quiet if you hear someone else streaming it" fails when the requester can't hear that other sender (the hidden-terminal problem). Only the requester knows whether it's progressing. One possible fix: a request also carries the requester's rank for each block it needs, so a holder that hears the same requester stuck at the same rank knows nobody it hears is helping, and starts streaming. That would change the request message. Decide once it can be tried on a real radio channel.

## 11. Constants

| Name                      | Value                                  | Status            |
| ------------------------- | -------------------------------------- | ----------------- |
| Piece size                | 223 bytes                              | Proposed          |
| Pieces per block, at most | 128                                    | Settled           |
| File length               | 1 to 1,048,576 bytes                   | Settled           |
| Blocks per file, at most  | 37                                     | Proposed          |
| Data message size         | 255 bytes                              | Settled           |
| Data message overhead     | 32 bytes                               | Proposed          |
| ID length                 | 8 bytes                                | Proposed          |
| Protocol version          | 1                                      | Proposed (3 bits) |
| Message types             | 0 data, 1 announce, 2 request, 3 query | Proposed (3 bits) |
| Keys per announce         | 1 to 7                                 | Proposed          |
| `H` relative to `R`       | `H` ≥ 3 × `R`                          | Proposed          |
| Timer defaults            | per transport (section 7)              | Proposed          |
| IPv6 group and port       | `ff02::5d`, 4656                       | Placeholder       |

## Appendix: test vectors

### CRC-32

_Settled._ The CRC-32 of the ASCII bytes `123456789` is `0xCBF43926`.

### A data packet

_Proposed, with the data format of section 5.3._ Until milestone 4 implements that format, `spindrift-core/tests/protocol_vectors.rs` still checks the implemented format.

- **The file:** 500 bytes, where byte `i` is `i mod 251`. That's 3 pieces in 1 block. The third piece holds 54 bytes plus 169 bytes of padding.
- **SHA-256:** `f6b8396506ad2ac31bfe6d73fa0155e090b62b4321043dafe308090296b28d84`
- **The packet:** block 0, mask `0b101`, so the row is piece 0 XOR piece 2.

```
0000  20 00 01 f3 f6 b8 39 65 06 ad 2a c3 00 00 00 00
0010  00 00 00 00 00 00 00 00 00 00 00 05 c3 c5 c7 c5
0020  c3 cd cf cd c3 c5 c7 c5 c3 dd df dd c3 c5 c7 c5
0030  c3 cd cf cd c3 c5 c7 c5 c3 fd ff fd c3 c5 c7 c5
0040  c3 cd cf cd c3 c5 c7 c5 c3 dd df dd c3 c5 c7 c5
0050  c3 cd 36 37 38 39 3a 3b 3c 3d 3e 3f 40 41 42 43
0060  44 45 46 47 48 49 4a 4b 4c 4d 4e 4f 50 51 52 53
0070  54 55 56 57 58 59 5a 5b 5c 5d 5e 5f 60 61 62 63
0080  64 65 66 67 68 69 6a 6b 6c 6d 6e 6f 70 71 72 73
0090  74 75 76 77 78 79 7a 7b 7c 7d 7e 7f 80 81 82 83
00a0  84 85 86 87 88 89 8a 8b 8c 8d 8e 8f 90 91 92 93
00b0  94 95 96 97 98 99 9a 9b 9c 9d 9e 9f a0 a1 a2 a3
00c0  a4 a5 a6 a7 a8 a9 aa ab ac ad ae af b0 b1 b2 b3
00d0  b4 b5 b6 b7 b8 b9 ba bb bc bd be bf c0 c1 c2 c3
00e0  c4 c5 c6 c7 c8 c9 ca cb cc cd ce cf d0 d1 d2 d3
00f0  d4 d5 d6 d7 d8 d9 da db dc dd de dc fd a7 40
```

Reading it field by field:

- `20 00 01 f3` is the header word, `0x200001f3`: version 1 (bits 31–29 are `001`), type 0, block 0, and `L − 1` = 499.
- `f6 b8 39 65 06 ad 2a c3` is the ID, the first 8 bytes of the SHA-256.
- `00 … 00 05` is the mask, `0b101`.
- `c3 c5 c7 c5 …`, the first 54 bytes of the row, are piece 0's first 54 bytes XORed with piece 2's 54 real bytes. Piece 0 starts at `00`, and piece 2 holds bytes 446 to 499 of the file, which are `c3` to `f8`.
- `36 37 …` continues piece 0 unchanged from its byte 54, because piece 2 is zero padding from there on.
- `dc fd a7 40` is the CRC.
