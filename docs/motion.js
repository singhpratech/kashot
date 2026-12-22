/* Kashot landing page — scroll motion.
 *
 * One idea: scrolling the page behaves like taking a screenshot.
 *
 *  1. #showcase is scrubbed by scroll. Dragging, magnifying, annotating,
 *     saving and pinning all follow the scroll position, in both directions.
 *  2. One selection box travels down the page and snaps to whatever is being
 *     read, labelled with that element's real size in pixels.
 *  3. The grid floor speeds up, slows down and reverses with the scroll.
 *
 * One rAF loop drives all three and stops as soon as everything has settled.
 * With "reduce motion" on, only (1) runs, and it jumps between still frames.
 */
(function () {
  'use strict';

  const $  = (q, el) => (el || document).querySelector(q);
  const $$ = (q, el) => Array.from((el || document).querySelectorAll(q));
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
  const seg   = (v, a, b) => clamp((v - a) / (b - a), 0, 1);
  const ease  = (t) => t * t * (3 - 2 * t);
  const mix   = (a, b, t) => a + (b - a) * t;

  // ── 1. Showcase ───────────────────────────────────────────────────────
  // `p` is the position in the story: 0, 1, 2, 3 are the four steps, reached
  // when that step sits on the reading line.
  const shell = $('.showcase-shell');
  const steps = $$('.showcase-step');
  const REST  = [0.35, 1.4, 2.5, 3.3];
  const P_MIN = -0.5, P_MAX = 3.3;
  const SEL   = { x: 150, y: 100, w: 460, h: 280 };
  let p = P_MIN, pTarget = P_MIN, shellVisible = false;

  const d = shell && {
    dim: $('.kd-dim', shell), key: $('.kd-key', shell), guides: $('.kd-guides', shell),
    gx: $('.kd-gx', shell), gy: $('.kd-gy', shell),
    sel: $('.kd-sel', shell), border: $('.kd-border', shell), handles: $$('.kd-handle', shell),
    size: $('.kd-size', shell), sizeText: $('.kd-size text', shell),
    loupe: $('.kd-loupe', shell), zoom: $('.kd-zoom', shell), pos: $('.kd-pos', shell),
    tools: $('.kd-tools', shell), tool: $$('.kd-tool', shell),
    acts: $('.kd-acts', shell), act: $$('.kd-act', shell),
    crop: $('.kd-crop', shell), copy: $('.kd-copy', shell), edge: $('.kd-edge', shell),
    rect: $('.kd-rect', shell), arrow: $('.kd-arrow', shell), head: $('.kd-head', shell),
    s1: $('.kd-s1', shell), s2: $('.kd-s2', shell), mosaic: $('.kd-mosaic-clip rect', shell),
    flash: $('.kd-flash', shell), cursor: $('.kd-cursor', shell),
  };

  // Where the cursor is at each moment. The drag itself (0.45 – 1.25) is
  // computed from the selection so the two can never drift apart.
  const PATH = [
    [-0.5, 420, 420], [-0.1, 300, 300], [0.4, 150, 100],
    [1.25, 610, 380], [1.42, 640, 152], [1.55, 164, 279],
    [1.8, 430, 307], [1.86, 524, 148], [2.05, 397, 158],
    [2.1, 538, 147], [2.2, 448, 293], [2.27, 246, 336], [2.48, 396, 356],
    [2.64, 524, 405], [2.76, 524, 405], [2.84, 558, 405], [2.9, 558, 405],
    [2.98, 592, 405], [3.02, 592, 405], [3.3, 700, 440],
  ];

  function cursorAt(t) {
    for (let i = 1; i < PATH.length; i++) {
      if (t <= PATH[i][0]) {
        const a = PATH[i - 1], b = PATH[i], k = ease(seg(t, a[0], b[0]));
        return [mix(a[1], b[1], k), mix(a[2], b[2], k)];
      }
    }
    return PATH[PATH.length - 1].slice(1);
  }

  const show = (el, v) => { el.style.opacity = v.toFixed(3); };
  const pop  = (el, x, y, t) => {
    const s = t <= 0 ? 0 : 1 + Math.sin(t * Math.PI) * 0.35 * (1 - t) - (1 - ease(t));
    el.setAttribute('transform', `translate(${x} ${y}) scale(${Math.max(0, s).toFixed(3)})`);
  };

  function drawShowcase() {
    const lift = ease(seg(p, 3.0, 3.28));
    const open = seg(p, 0.05, 0.25) * (1 - lift);
    const drag = ease(seg(p, 0.45, 1.25));
    const w = SEL.w * drag, h = SEL.h * drag;
    let [cx, cy] = cursorAt(p);
    if (p > 0.4 && p < 1.25) { cx = SEL.x + w; cy = SEL.y + h; }

    // Hotkey, then the dimmed overlay with a hole where the selection is.
    const press = seg(p, -0.06, 0.02) * (1 - seg(p, 0.08, 0.16));
    show(d.key, seg(p, -0.45, -0.3) * (1 - seg(p, 0.18, 0.34)));
    d.key.setAttribute('transform', `translate(590 ${(340 + press * 5).toFixed(1)}) scale(${(1 - press * 0.05).toFixed(3)})`);
    d.key.classList.toggle('is-down', press > 0.3);
    show(d.dim, open);
    d.dim.setAttribute('d', `M0 0H800V500H0Z M${SEL.x} ${SEL.y}v${h.toFixed(1)}h${w.toFixed(1)}v${(-h).toFixed(1)}Z`);

    // Full-screen guides lead the drag, then get out of the way.
    show(d.guides, open * (1 - seg(p, 1.2, 1.35)) * 0.55);
    d.gx.setAttribute('transform', `translate(0 ${cy.toFixed(1)})`);
    d.gy.setAttribute('transform', `translate(${cx.toFixed(1)} 0)`);

    show(d.sel, seg(p, 0.45, 0.5) * (1 - seg(p, 3.0, 3.08)));
    d.border.setAttribute('width', w.toFixed(1));
    d.border.setAttribute('height', h.toFixed(1));
    d.handles.forEach((el) => {
      el.setAttribute('x', (SEL.x + w * el.dataset.u - 4).toFixed(1));
      el.setAttribute('y', (SEL.y + h * el.dataset.v - 4).toFixed(1));
    });
    d.sizeText.textContent = `${Math.round(w)} × ${Math.round(h)}`;

    // 7× magnifier. It flips sides so it stays inside the frame.
    const lx = clamp(cx + 74, 60, 740), ly = cy > 330 ? cy - 78 : cy + 78;
    show(d.loupe, seg(p, 0.4, 0.5) * (1 - seg(p, 1.26, 1.38)));
    d.loupe.setAttribute('transform', `translate(${lx.toFixed(1)} ${ly.toFixed(1)})`);
    d.zoom.setAttribute('transform', `scale(7) translate(${(-cx).toFixed(2)} ${(-cy).toFixed(2)})`);
    d.pos.textContent = `${Math.round(cx)}, ${Math.round(cy)}`;

    // Toolbars, with the tool in use lit.
    const bars = seg(p, 1.28, 1.42) * (1 - seg(p, 3.0, 3.08));
    show(d.tools, bars);
    show(d.acts, bars);
    d.tools.setAttribute('transform', `translate(${((1 - ease(bars)) * -14).toFixed(1)} 0)`);
    d.acts.setAttribute('transform', `translate(0 ${((1 - ease(bars)) * -14).toFixed(1)})`);
    const tool = p < 1.4 || p > 2.55 ? -1 : p < 1.83 ? 0 : p < 2.07 ? 1 : p < 2.24 ? 2 : 3;
    d.tool.forEach((el, i) => el.classList.toggle('is-on', i === tool));
    [2.7, 2.86, 3.0].forEach((t, i) => d.act[i].classList.toggle('is-on', p >= t));

    // Annotations draw at the speed of the scroll.
    const r = ease(seg(p, 1.55, 1.8));
    d.rect.setAttribute('width', (266 * r).toFixed(1));
    d.rect.setAttribute('height', (28 * r).toFixed(1));
    show(d.rect, r > 0 ? 1 : 0);
    const a = ease(seg(p, 1.86, 2.05));
    d.arrow.style.strokeDashoffset = (1 - a).toFixed(3);
    show(d.arrow, a > 0 ? 1 : 0);
    show(d.head, seg(a, 0.85, 1));
    pop(d.s1, 538, 147, seg(p, 2.08, 2.17));
    pop(d.s2, 448, 293, seg(p, 2.18, 2.26));
    d.mosaic.setAttribute('width', (150 * ease(seg(p, 2.27, 2.48))).toFixed(1));

    // Shutter, then the shot lifts off the screen and stays pinned on top.
    show(d.flash, seg(p, 2.68, 2.72) * (1 - seg(p, 2.72, 2.84)) * 0.7);
    show(d.copy, lift > 0 ? 1 : 0);
    show(d.edge, lift);
    d.crop.setAttribute('transform',
      `translate(${mix(380, 548, lift).toFixed(1)} ${(mix(240, 158, lift) - Math.sin(lift * Math.PI) * 22).toFixed(1)}) ` +
      `rotate(${(lift * -3.5).toFixed(2)}) scale(${mix(1, 0.72, lift).toFixed(3)}) translate(-380 -240)`);

    d.cursor.setAttribute('transform', `translate(${cx.toFixed(1)} ${cy.toFixed(1)})`);
    show(d.cursor, 1 - seg(p, 3.1, 3.25));
  }

  function readShowcase() {
    const vh = window.innerHeight;
    const box = shell.getBoundingClientRect();
    shellVisible = box.bottom > 0 && box.top < vh;
    // On phones the frame is pinned above the steps, so the reading line is
    // the middle of the space left below it.
    const stacked = window.matchMedia('(max-width: 880px)').matches;
    const line = stacked ? ($('.showcase-screen-col').offsetHeight + 69 + vh) / 2 : vh / 2;
    const c = steps.map((el) => {
      const r = el.getBoundingClientRect();
      return r.top + r.height / 2;
    });
    let i = 0;
    while (i < c.length - 2 && c[i + 1] < line) i++;
    pTarget = clamp(i + (line - c[i]) / (c[i + 1] - c[i]), P_MIN, P_MAX);
    const active = clamp(Math.round(pTarget), 0, steps.length - 1);
    if (reduced) pTarget = REST[active];
    shell.dataset.step = String(active + 1);
    steps.forEach((el, n) => el.classList.toggle('active', n === active));
  }

  // ── 2. Travelling selection ───────────────────────────────────────────
  const targets = reduced ? [] : $$('.stat, .section-head, .origin-body, .module, .dl-card, .manual-cols > *, .section.cta');
  let box = null, boxLabel = null, cur = null, aim = null, hovered = null, boxOn = false;

  if (targets.length) {
    box = document.createElement('div');
    box.className = 'snapbox';
    box.setAttribute('aria-hidden', 'true');
    box.innerHTML = '<span class="snapbox-size"></span>' + '<i></i>'.repeat(8);
    document.body.appendChild(box);
    boxLabel = box.firstChild;
    targets.forEach((el) => {
      el.addEventListener('pointerenter', (e) => {
        if (e.pointerType === 'mouse') { hovered = el; wake(); }
      });
    });
  }

  // Headings are full-width blocks with centred text, so measure the text.
  function bounds(el) {
    const r = el.getBoundingClientRect();
    if (!el.matches('.section-head')) return r;
    let left = Infinity, right = -Infinity;
    const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    while (walk.nextNode()) {
      if (!walk.currentNode.data.trim()) continue;
      range.selectNodeContents(walk.currentNode);
      const t = range.getBoundingClientRect();
      left = Math.min(left, t.left); right = Math.max(right, t.right);
    }
    return { left, right, top: r.top, height: r.height };
  }

  function readTarget() {
    const mid = window.innerHeight / 2;
    let el = hovered;
    if (!el) {
      let best = null, bestDist = Infinity;
      const rects = targets.map((t) => t.getBoundingClientRect());
      rects.forEach((r, i) => {
        const dist = r.top > mid ? r.top - mid : r.bottom < mid ? mid - r.bottom : 0;
        if (dist < bestDist) { bestDist = dist; best = i; }
      });
      if (bestDist < window.innerHeight * 0.15) {
        // Several in the same row: walk across them as the row passes.
        const row = targets.filter((_, i) => Math.abs(rects[i].top - rects[best].top) < 4);
        const t = seg(mid, rects[best].top, rects[best].bottom);
        el = row[Math.min(row.length - 1, Math.floor(t * row.length))];
      }
    }
    boxOn = !!el;
    if (!el) return;
    const r = bounds(el);
    const pad = el.matches('.section-head, .origin-body') ? 16 : 0;
    const vw = document.documentElement.clientWidth;
    const x0 = Math.max(6, r.left - pad), x1 = Math.min(vw - 6, r.right + pad);
    aim = { x: x0 + window.scrollX, y: r.top - pad + window.scrollY, w: x1 - x0, h: r.height + pad * 2 };
    if (!cur) cur = Object.assign({}, aim);
  }

  function moveBox(k) {
    box.classList.toggle('is-on', boxOn);
    if (!cur || !aim) return true;
    let still = true;
    for (const key in cur) {
      const gap = aim[key] - cur[key];
      if (Math.abs(gap) < 0.4) cur[key] = aim[key];
      else { cur[key] += gap * k; still = false; }
    }
    box.style.transform = `translate(${cur.x.toFixed(1)}px, ${cur.y.toFixed(1)}px)`;
    box.style.width  = cur.w.toFixed(1) + 'px';
    box.style.height = cur.h.toFixed(1) + 'px';
    boxLabel.textContent = `${Math.round(cur.w)} × ${Math.round(cur.h)}`;
    return still;
  }

  // ── 3. Grid floor ─────────────────────────────────────────────────────
  const floor = $('.grid-floor');
  const flow  = !reduced && floor && floor.getAnimations ? floor.getAnimations()[0] : null;
  let lastY = window.scrollY, speed = 1;

  function moveFloor(dt, k) {
    if (!flow) return true;
    const y = window.scrollY;
    const v = (y - lastY) / Math.max(dt, 0.001);      // px per second
    lastY = y;
    speed += (clamp(1 + v / 110, -14, 16) - speed) * k;
    const still = Math.abs(speed - 1) < 0.05 && v === 0;
    if (still) speed = 1;
    flow.playbackRate = speed;
    return still;
  }

  // ── Loop ──────────────────────────────────────────────────────────────
  let raf = 0, then = 0;

  function tick(now) {
    const dt = clamp((now - then) / 1000, 0.001, 0.05);
    then = now;
    if (shell) readShowcase();
    if (box) readTarget();

    let still = true;
    if (shell) {
      const gap = pTarget - p;
      if (reduced || !shellVisible || Math.abs(gap) < 0.0015) p = pTarget;
      else { p += gap * (1 - Math.exp(-dt * 11)); still = false; }
      drawShowcase();
    }
    if (box) still = moveBox(1 - Math.exp(-dt * 10)) && still;
    still = moveFloor(dt, 1 - Math.exp(-dt * 7)) && still;
    raf = still ? 0 : requestAnimationFrame(tick);
  }

  function wake() {
    if (raf) return;
    then = performance.now() - 16;
    raf = requestAnimationFrame(tick);
  }

  window.addEventListener('scroll', () => { hovered = null; wake(); }, { passive: true });
  window.addEventListener('resize', wake, { passive: true });
  if ('ResizeObserver' in window) new ResizeObserver(wake).observe(document.body);
  wake();
})();
