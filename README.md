# share-tech-mono-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/share-tech-mono-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/share-tech-mono/assets/FONT-LICENSE.txt)

The [Share Tech Mono](https://fonts.google.com/specimen/Share+Tech+Mono) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
share-tech-mono = { git = "https://github.com/smearor/share-tech-mono-rs", features = ["all"] }
```

```rust
share_tech_mono::SHARE_TECH_MONO.install_app("my-app");
```

Or a hand-picked set:

```rust
share_tech_mono::SHARE_TECH_MONO_REGULAR.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `regular` | `SHARE_TECH_MONO_REGULAR` | `ShareTechMono-Regular.ttf` |
| `all` | `SHARE_TECH_MONO` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Share Tech Mono font files: [SIL Open Font License 1.1](crates/share-tech-mono/assets/FONT-LICENSE.txt),
  upstream at <https://fonts.google.com/specimen/Share+Tech+Mono>
