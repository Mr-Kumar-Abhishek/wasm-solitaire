#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use solitaire_core::SolitaireGame;

struct StateCell(UnsafeCell<SolitaireGame>);

// SAFETY: WebAssembly execution is single-threaded.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(SolitaireGame {
    stock: solitaire_core::Pile::new(),
    waste: solitaire_core::Pile::new(),
    foundations: [
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
    ],
    tableau: [
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
        solitaire_core::Pile::new(),
    ],
    draw_count: 1,
    score: 0,
    moves: 0,
    seed: 1,
}));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_state<R>(f: impl FnOnce(&mut SolitaireGame) -> R) -> R {
    // SAFETY: Single-threaded WASM / synchronized unit test access.
    let state = unsafe { &mut *STATE.0.get() };
    f(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_init(seed_lo: u32, seed_hi: u32, draw_count: u32) {
    let seed = u64::from(seed_lo) | (u64::from(seed_hi) << 32);
    with_state(|g| *g = SolitaireGame::new(seed, draw_count as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_draw() -> u32 {
    with_state(|g| u32::from(g.draw_stock()))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_waste_to_found(f: u32) -> u32 {
    with_state(|g| u32::from(g.move_waste_to_foundation(f as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_waste_to_tab(t: u32) -> u32 {
    with_state(|g| u32::from(g.move_waste_to_tableau(t as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_tab_to_found(t: u32, f: u32) -> u32 {
    with_state(|g| u32::from(g.move_tableau_to_foundation(t as usize, f as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_tab_to_tab(sc: u32, si: u32, dc: u32) -> u32 {
    with_state(|g| u32::from(g.move_tableau_to_tableau(sc as usize, si as usize, dc as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_found_to_tab(f: u32, t: u32) -> u32 {
    with_state(|g| u32::from(g.move_foundation_to_tableau(f as usize, t as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_auto_waste() -> u32 {
    with_state(|g| u32::from(g.auto_waste_to_foundation()))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_auto_tab(t: u32) -> u32 {
    with_state(|g| u32::from(g.auto_tableau_to_foundation(t as usize)))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_stock_len() -> u32 {
    with_state(|g| g.stock.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_waste_len() -> u32 {
    with_state(|g| g.waste.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_waste_card(i: u32) -> u32 {
    with_state(|g| g.waste.get(i as usize).map_or(0, |c| u32::from(c.pack())))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_found_len(f: u32) -> u32 {
    with_state(|g| g.foundations.get(f as usize).map_or(0, |p| p.len() as u32))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_found_top(f: u32) -> u32 {
    with_state(|g| {
        g.foundations
            .get(f as usize)
            .and_then(|p| p.top())
            .map_or(0, |c| u32::from(c.pack()))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_tab_len(t: u32) -> u32 {
    with_state(|g| g.tableau.get(t as usize).map_or(0, |p| p.len() as u32))
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_tab_card(t: u32, i: u32) -> u32 {
    with_state(|g| {
        g.tableau
            .get(t as usize)
            .and_then(|p| p.get(i as usize))
            .map_or(0, |c| u32::from(c.pack()))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_score() -> u32 {
    with_state(|g| g.score)
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_moves() -> u32 {
    with_state(|g| g.moves)
}

#[unsafe(no_mangle)]
pub extern "C" fn sol_is_won() -> u32 {
    with_state(|g| u32::from(g.is_won()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn wasm_ffi_deals_and_draws_cards() {
        let _g = TEST_LOCK.lock().unwrap();
        sol_init(42, 0, 1);
        assert_eq!(sol_stock_len(), 24);
        assert_eq!(sol_waste_len(), 0);
        assert_eq!(sol_tab_len(6), 7);
        assert_eq!(sol_draw(), 1);
        assert_eq!(sol_stock_len(), 23);
        assert_eq!(sol_waste_len(), 1);
        assert_eq!(sol_moves(), 1);
    }

    #[test]
    fn wasm_ffi_exposes_score_and_win_flag() {
        let _g = TEST_LOCK.lock().unwrap();
        sol_init(99, 0, 3);
        assert_eq!(sol_score(), 0);
        assert_eq!(sol_is_won(), 0);
        assert_eq!(sol_draw(), 1);
        assert_eq!(sol_waste_len(), 3);
    }
}
