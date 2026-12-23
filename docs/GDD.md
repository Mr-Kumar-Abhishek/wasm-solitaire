# Game Design Document (GDD) — WASM Solitaire

## 1. High Concept
**WASM Solitaire** is a deterministic **Klondike Solitaire** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring shareable seeded deals (`?seed=...&draw=1|3`), Draw-1 / Draw-3 modes, and a mobile-friendly emerald felt UI.

## 2. Core Rules & Mechanics
- **Deck & Deal:** Standard 52-card deck shuffled deterministically via `Xorshift64` Fisher-Yates; 28 cards dealt across 7 Tableau columns (`1..=7`), 24 cards in Stock.
- **Tableau Rules:** Descending rank (`K..A`), alternating colors (`Red`/`Black`); empty columns accept Kings only. Moving a face-up stack automatically flips any exposed face-down card (`+5` pts).
- **Foundations:** Ascending by suit (`A..K`, `+10` pts per card); strategic pullback to Tableau (`-15` pts) supported.
- **Stock & Waste:** Draw 1 or Draw 3; recycling Waste to Stock costs `20` pts (floored at `0`).
