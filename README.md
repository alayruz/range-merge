# range-merge

`rmerge` merges overlapping numeric ranges from a file or standard input. It prints normalized `START..END` lines in ascending order.

```sh
cargo run --quiet -- --in ranges.txt
cargo run --quiet -- --help
```

Input accepts blank lines, `#` comments, and either `START..END` or `START-END`. Use the `..` form for negative bounds. Tests run with `cargo test`.
