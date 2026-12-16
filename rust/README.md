# escape-string-regexp-port

A dependency-free Rust port of [escape-string-regexp 5.0.0](https://github.com/sindresorhus/escape-string-regexp/tree/a7f7dabaf336bda98d2166848af15d9168b10bcf).

```rust
use escape_string_regexp_port::escape_string_regexp;

assert_eq!(escape_string_regexp("foo-bar?"), r"foo\x2dbar\?");
```

The function accepts a Rust string slice and returns an escaped fragment for a
JavaScript regular expression pattern. If writing a JavaScript regex literal,
handle its slash delimiters separately. Run `cargo test --locked --offline`.
The upstream MIT license and attribution are in [LICENSE](LICENSE).
