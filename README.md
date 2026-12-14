# weifmt-cli

A small command-line formatter for wei amounts. It validates unsigned 256-bit
values and inserts the ether decimal point without floating point arithmetic.

```sh
cargo run --bin weifmt -- 1234500000000000000
# 1.2345
```

The output trims trailing zeroes in the fractional part and rejects empty,
negative, fractional, and out-of-range inputs.

Run the tests with `cargo test`.
