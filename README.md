# WASM Solitaire — Klondike Solitaire (Rust + WASM)

A deterministic **Klondike Solitaire** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring shareable seeded deals (`?seed=...&draw=1|3`), Draw-1 / Draw-3 modes, mobile-friendly felt UI, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/wasm-solitaire/](https://mr-kumar-abhishek.github.io/wasm-solitaire/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Build & Test

```bash
cargo test --workspace
cargo build -p solitaire-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
