# abidec-static

`abidec-static` decodes static ABI return data into typed values. It reads one comma-separated type list and one hex payload, then prints one value per line. No network access, no JSON-RPC client, and no third-party crates.

## Quick start

```sh
cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001111111111111111111111111111111111111111
```

Sample output:

```text
42
0x1111111111111111111111111111111111111111
```

## How it works

ABI return data for static types is a sequence of 32-byte words. The decoder splits the payload at 32-byte boundaries, checks each word against the requested type, and formats the result. Address words must have zeroed high bytes. Bool words must contain only 0 or 1. Bytes32 values print as lowercase hex.

## Supported types

| Type | ABI width | Output |
| --- | --- | --- |
| `uint256` | 32 bytes | Base-10 integer |
| `address` | 32 bytes | `0x` plus 40 lowercase hex characters |
| `bool` | 32 bytes | `true` or `false` |
| `bytes32` | 32 bytes | `0x` plus 64 lowercase hex characters |

## Input rules

- The type list is comma-separated and order-sensitive.
- The data argument may start with `0x` or `0X`.
- Hex characters are case-insensitive.
- The payload length must be a positive multiple of 32 bytes.
- The number of types must equal the number of words.
- Unknown types and dirty address padding are rejected.

## Exit codes

- `0`: decoded successfully.
- `2`: usage, hex, type, or word-alignment error.

## Project layout

```text
src/main.rs      CLI entry point and argument parsing
src/decode.rs    static ABI type checks and formatting
src/hexutil.rs   hex payload validation and word splitting
```

## Development and tests

```sh
git clone https://github.com/x0att/abidec-static
cd abidec-static
cargo test
cargo fmt --check
```

The unit tests live beside the modules they cover. They exercise uint256 formatting, address padding, bool validation, bytes32 output, and payload alignment.

## Limitations and license

Only fixed-width static return values are supported. Dynamic arrays, tuples, strings, and nested encoding are intentionally out of scope. The crate uses Rust's standard library only and is released under the MIT license.
