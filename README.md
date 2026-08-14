# rlpenc

A small Rust project for learning how RLP turns bytes and nested lists into hex. It is a CLI and a library, and it uses only the standard library.

## Why this exists

- RLP is the encoding Ethereum uses for many structures.
- The rules are short, but nested lists are easy to get wrong.
- The parser and encoder stay visible so you can read them in one sitting.

## What it does

- Accepts comma-separated hex byte strings: `0x01,0x02,0x03`.
- Accepts nested lists with square brackets: `[0x01,0x02],0x03`.
- Encodes single bytes, byte strings, empty bytes, and lists.
- Prints lowercase hex, with no `0x` prefix.
- Returns a custom error for bad hex, odd hex length, and unclosed lists.

## Usage

```sh
cargo run -- 0x01,0x02,0x03
```

Output:

```text
c3010203
```

```sh
cargo run -- "[0x01,0x02],0x03"
```

Output:

```text
c4c2010203
```

## Edge cases

- `0x` is an empty byte string and encodes as `80`.
- A single byte below `0x80` encodes as itself.
- Odd-length hex and unclosed brackets are errors.

## Tests

```sh
cargo test
```

Tests cover small bytes, short strings, empty bytes, lists, nesting, and parser errors. This is an encoder only; it does not sign transactions or decode RLP.
