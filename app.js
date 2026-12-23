(() => {
  const SUITS = ['♠', '♥', '♣', '♦'];
  const RANKS = ['', 'A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K'];

  let wasm = null;
  let currentSeed = 123456;
  let drawCount = 1;
  let selected = null; // { zone: 'waste' | 'tab' | 'found', col, idx }

  const scoreEl = document.getElementById('scoreVal');
  const movesEl = document.getElementById('movesVal');
  const seedEl = document.getElementById('seedVal');
  const winBanner = document.getElementById('winBanner');
  const stockSlot = document.getElementById('stockSlot');
  const wasteSlot = document.getElementById('wasteSlot');
  const tableauRow = document.getElementById('tableauRow');
  const btnDrawMode = document.getElementById('btnDrawMode');

  function unpackCard(packed) {
    return {
      faceUp: (packed & 0x80) !== 0,
      suit: (packed >> 4) & 0x03,
      rank: packed & 0x0f,
    };
  }

  function makeCardEl(packed, isSelected) {
    const c = unpackCard(packed);
    const el = document.createElement('div');
    el.className = 'card';
    if (!c.faceUp) {
      el.classList.add('back');
      return el;
    }
    if (c.suit === 1 || c.suit === 3) el.classList.add('red');
    if (isSelected) el.classList.add('selected');
    const label = `${RANKS[c.rank]}${SUITS[c.suit]}`;
    el.innerHTML = `<div class="card-corner">${label}</div><div class="card-center">${SUITS[c.suit]}</div>`;
    return el;
  }

  function render() {
    if (!wasm) return;
    scoreEl.textContent = String(wasm.sol_score());
    movesEl.textContent = String(wasm.sol_moves());
    seedEl.textContent = String(currentSeed);
    btnDrawMode.textContent = `Draw ${drawCount}`;
    winBanner.classList.toggle('hidden', wasm.sol_is_won() === 0);

    // Stock
    const stockLen = wasm.sol_stock_len();
    stockSlot.innerHTML = '';
    if (stockLen > 0) {
      const back = document.createElement('div');
      back.className = 'card back';
      stockSlot.appendChild(back);
      const badge = document.createElement('span');
      badge.style.cssText = 'position:absolute;bottom:4px;right:6px;font-size:11px;color:#fff;background:rgba(0,0,0,0.6);padding:1px 5px;border-radius:4px;';
      badge.textContent = String(stockLen);
      stockSlot.appendChild(badge);
    } else {
      stockSlot.textContent = '↻';
    }

    // Waste
    const wasteLen = wasm.sol_waste_len();
    wasteSlot.innerHTML = '';
    if (wasteLen > 0) {
      const topPacked = wasm.sol_waste_card(wasteLen - 1);
      const isSel = selected && selected.zone === 'waste';
      const el = makeCardEl(topPacked, isSel);
      el.addEventListener('dblclick', (e) => {
        e.stopPropagation();
        if (wasm.sol_auto_waste() === 1) {
          selected = null;
          render();
        }
      });
      wasteSlot.appendChild(el);
    }

    // Foundations
    document.querySelectorAll('.found').forEach((slot) => {
      const f = Number(slot.dataset.found);
      const len = wasm.sol_found_len(f);
      slot.innerHTML = '';
      if (len > 0) {
        const isSel = selected && selected.zone === 'found' && selected.col === f;
        slot.appendChild(makeCardEl(wasm.sol_found_top(f), isSel));
      } else {
        slot.textContent = `A${SUITS[f]}`;
      }
    });

    // Tableau
    tableauRow.innerHTML = '';
    const isMobile = window.innerWidth <= 640;
    const stepPx = isMobile ? 16 : 24;
    for (let t = 0; t < 7; t++) {
      const colEl = document.createElement('div');
      colEl.className = 'tab-col';
      const len = wasm.sol_tab_len(t);
      for (let i = 0; i < len; i++) {
        const packed = wasm.sol_tab_card(t, i);
        const isSel = selected && selected.zone === 'tab' && selected.col === t && i >= selected.idx;
        const cardEl = makeCardEl(packed, isSel);
        cardEl.style.top = `${i * stepPx}px`;
        cardEl.addEventListener('click', (e) => {
          e.stopPropagation();
          onTableauCardClick(t, i, unpackCard(packed).faceUp);
        });
        cardEl.addEventListener('dblclick', (e) => {
          e.stopPropagation();
          if (i === len - 1 && wasm.sol_auto_tab(t) === 1) {
            selected = null;
            render();
          }
        });
        colEl.appendChild(cardEl);
      }
      colEl.addEventListener('click', () => onTableauEmptyClick(t));
      tableauRow.appendChild(colEl);
    }
  }

  function tryMoveToTableau(dstCol) {
    if (!selected) return false;
    let ok = false;
    if (selected.zone === 'waste') ok = wasm.sol_waste_to_tab(dstCol) === 1;
    else if (selected.zone === 'tab') ok = wasm.sol_tab_to_tab(selected.col, selected.idx, dstCol) === 1;
    else if (selected.zone === 'found') ok = wasm.sol_found_to_tab(selected.col, dstCol) === 1;
    if (ok) {
      selected = null;
      render();
      return true;
    }
    return false;
  }

  function onTableauEmptyClick(t) {
    if (tryMoveToTableau(t)) return;
    selected = null;
    render();
  }

  function onTableauCardClick(t, i, faceUp) {
    if (selected) {
      if (selected.zone === 'tab' && selected.col === t && selected.idx === i) {
        // Second tap on top card auto-moves to foundation if possible
        if (i === wasm.sol_tab_len(t) - 1 && wasm.sol_auto_tab(t) === 1) {
          selected = null;
          render();
          return;
        }
        selected = null;
        render();
        return;
      }
      if (tryMoveToTableau(t)) return;
    }
    if (faceUp) {
      selected = { zone: 'tab', col: t, idx: i };
    } else {
      selected = null;
    }
    render();
  }

  stockSlot.addEventListener('click', () => {
    if (!wasm) return;
    selected = null;
    wasm.sol_draw();
    render();
  });

  wasteSlot.addEventListener('click', () => {
    if (!wasm || wasm.sol_waste_len() === 0) return;
    if (selected && selected.zone === 'waste') {
      if (wasm.sol_auto_waste() === 1) {
        selected = null;
        render();
        return;
      }
      selected = null;
    } else {
      selected = { zone: 'waste', col: 0, idx: 0 };
    }
    render();
  });

  document.querySelectorAll('.found').forEach((slot) => {
    slot.addEventListener('click', () => {
      if (!wasm) return;
      const f = Number(slot.dataset.found);
      if (selected) {
        let ok = false;
        if (selected.zone === 'waste') ok = wasm.sol_waste_to_found(f) === 1;
        else if (selected.zone === 'tab') ok = wasm.sol_tab_to_found(selected.col, f) === 1;
        if (ok) {
          selected = null;
          render();
          return;
        }
      }
      if (wasm.sol_found_len(f) > 0) {
        selected = { zone: 'found', col: f, idx: 0 };
        render();
      }
    });
  });

  function startDeal(seed, draw) {
    currentSeed = seed >>> 0;
    drawCount = draw === 3 ? 3 : 1;
    selected = null;
    wasm.sol_init(currentSeed, 0, drawCount);
    const url = new URL(window.location.href);
    url.searchParams.set('seed', String(currentSeed));
    url.searchParams.set('draw', String(drawCount));
    window.history.replaceState({}, '', url.toString());
    render();
  }

  document.getElementById('btnNewDeal').addEventListener('click', () => {
    if (!wasm) return;
    startDeal(Math.floor(Math.random() * 0xffffffff) + 1, drawCount);
  });

  btnDrawMode.addEventListener('click', () => {
    if (!wasm) return;
    startDeal(currentSeed, drawCount === 1 ? 3 : 1);
  });

  document.getElementById('btnCopySeed').addEventListener('click', (e) => {
    navigator.clipboard?.writeText(window.location.href);
    const btn = e.target;
    const old = btn.textContent;
    btn.textContent = 'Copied!';
    setTimeout(() => { btn.textContent = old; }, 1200);
  });

  async function boot() {
    const res = await fetch('./pkg/solitaire_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;

    const params = new URLSearchParams(window.location.search);
    const seed = parseInt(params.get('seed') || '', 10) || (Math.floor(Math.random() * 999999) + 1);
    const draw = parseInt(params.get('draw') || '1', 10) === 3 ? 3 : 1;
    startDeal(seed, draw);
  }

  boot().catch((err) => {
    winBanner.classList.remove('hidden');
    winBanner.textContent = `WASM load error: ${err.message}`;
  });
})();
