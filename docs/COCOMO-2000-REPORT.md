# COCOMO II.2000 Post-Architecture Cost & Effort Report — WASM Solitaire

## 1. Executive Summary
- **Project:** WASM Solitaire (`Mr-Kumar-Abhishek/wasm-solitaire`) — Klondike Solitaire in `#![no_std]` Rust + WebAssembly
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **1,195 SLOC** (**1.195 KSLOC**; `1,417` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **3.57 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **1.59 Person-Months**
- **Development Schedule ($TDEV$):** **4.25 Months**
- **Average Staffing:** **0.37 FTE**
- **Estimated Cost (at $10,000 / PM):** **$15,922**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/solitaire-core/src/lib.rs` | 590 | 482 | no_std Klondike Solitaire engine & 16 TDD tests |
| `crates/solitaire-wasm/src/lib.rs` | 185 | 128 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 63 | 58 | Mobile-friendly HTML5 shell & felt layout |
| `web/style.css` | 183 | 164 | Responsive emerald felt & card styles |
| `web/app.js` | 258 | 231 | WASM loader, interactive card UI, seeded deals |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,417** | **1,195** | **1.195 KSLOC** |
