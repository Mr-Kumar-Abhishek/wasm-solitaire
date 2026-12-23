# Software Development Life Cycle (SDLC) — WASM Solitaire

## 1. Process Model
Iterative & Incremental Agile SDLC backed by Rust TDD (`>= 18` automated tests), Clippy (`-D warnings`), `wasm32-unknown-unknown --release` builds, and automated deployment to `gh-pages`.

## 2. System Architecture

```mermaid
flowchart LR
  UI["Mobile-Friendly Emerald Felt UI (web/)"] -->|"C-ABI FFI"| WASM["solitaire-wasm (no_std cdylib)"]
  WASM --> CORE["solitaire-core (Klondike Rules & Xorshift64)"]
  UI -->|"URL ?seed=N&draw=1|3"| SHARE["Shareable Deterministic Deal"]
```
