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

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/wasm-solitaire`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/wasm-solitaire`](https://github.com/Mr-Kumar-Abhishek/wasm-solitaire) (Public, `22 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.14 MB** (`147.1 KB`) |
| **Raw Brain On-Disk Footprint** | 0.41 MB (`419.0 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **10,082** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.11 KB/SLOC` (`7.8 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `6.69x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$8,685** (`7,38,218 INR`, `0.77 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.17% share)** | **$1** (`51 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 108.5 KB | 0.11 MB | 73.8% |
| Steps, Tasks & Messages | 36.7 KB | 0.04 MB | 25.0% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
