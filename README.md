# rlpenc-cli

A small RLP encoder for nested byte arrays. It reads a comma separated list of
hex literals, treats square brackets as nested lists, and prints the encoded
bytes as hex.

```sh
cargo run --quiet -- 0x01,0x02,0x03
# 0xc3010203
cargo run --quiet -- 0x01,[0x02,0x03]
# 0xc401c20203
```

A single top level item is encoded on its own, while several items are wrapped
in a list. Built in vectors are reachable with `--preset cat`, and `--presets`
lists the available names.

Run the tests with `cargo test`.
