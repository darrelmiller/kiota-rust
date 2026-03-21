# kiota-rust

Rust companion libraries for [Microsoft Kiota](https://github.com/microsoft/kiota) — a command-line tool for generating API clients from OpenAPI descriptions.

## Crates

| Crate | Description |
|---|---|
| `kiota-abstractions` | Core traits and types that generated code compiles against |
| `kiota-http-reqwest` | HTTP request adapter backed by [reqwest](https://crates.io/crates/reqwest) |
| `kiota-serialization-json` | JSON serialization/deserialization using [serde_json](https://crates.io/crates/serde_json) |

## Status

**Experimental** — This project is in early development. APIs will change.

## Getting Started

Add the dependencies to your `Cargo.toml`:

```toml
[dependencies]
kiota-abstractions = "0.1"
kiota-http-reqwest = "0.1"
kiota-serialization-json = "0.1"
```

## License

MIT
