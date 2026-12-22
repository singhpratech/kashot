//! Where the overlay editor's floating panels go.
//!
//! The editor has two panels that belong to the selection: the tool bar
//! (pen, arrow, colour, undo, ...) and the action row (save, copy, pin, ...).
//! They are placed *together*: every sensible pair of positions is scored and
//! the cheapest one wins. In order of importance the score wants
//!
//!   1. the captured content left uncovered, whenever any free space exists,
//!   2. the two panels near each other, so the pointer never has to cross
//!      the screen between picking a tool and saving,
//!   3. the familiar spot: tools beside the selection, actions under it.
//!
//! The tool bar can also lie down. A column much taller than the selection
//! it serves is a long way to travel and runs off short regions, so those
//! get a horizontal bar instead.
//!
//! All rects are `(x, y, w, h)` in the overlay's frame space. `bounds` is the
//! monitor the selection sits on, whose origin can be negative.

pub type Rect = (i32, i32, i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation { Vertical, Horizontal }

#[derive(Debug, Clone, Copy)]
pub struct PanelRequest {
    pub bounds: Rect,
    pub sel:    Rect,
    /// Tool bar `(length, thickness)`; `None` when the session has no tools
    /// (picking a region to record).
    pub tools:   Option<(i32, i32)>,
    /// Action row `(w, h)`.
    pub actions: (i32, i32),
    /// Fixed chrome neither panel may land on (the video timeline).
    pub avoid:   Option<Rect>,
    /// Space between a panel and its neighbour.
    pub gap:     i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelLayout {
    pub tools:   Option<(Rect, Orientation)>,
    pub actions: Rect,
}

/// Inset of panels that have to sit on top of the selection. Leaves its edge
/// and resize handles reachable.
const DOCK_INSET: i32 = 14;
/// Extra lift for a bottom-right docked action row, clear of the size label.
const SIZE_LABEL_CLEARANCE: i32 = 28;

pub fn place_panels(req: &PanelRequest) -> PanelLayout {
    let mut best: Option<(i64, PanelLayout)> = None;
    let mut consider = |tools: Option<(Rect, Orientation)>, actions: Rect, preference: i32| {
        let panels = [tools.map(|(r, _)| r), Some(actions)];
        for r in panels.into_iter().flatten() {
            if !contains(req.bounds, r) { return; }
            if req.avoid.is_some_and(|a| overlap(a, r) > 0) { return; }
        }
        let mut apart = 0;
        if let Some((t, _)) = tools {
            if overlap(t, actions) > 0 { return; }
            apart = distance(t, actions);
        }
        let covered: i64 = panels.into_iter().flatten().map(|r| overlap(r, req.sel)).sum();
        let cost = covered * 1000 + (preference + apart / 4) as i64;
        if best.map_or(true, |(c, _)| cost < c) {
            best = Some((cost, PanelLayout { tools, actions }));
        }
    };

    match req.tools {
        None => for (a, p) in action_spots(req, None) { consider(None, a, p); },
        Some(size) => {
            for (rect, orient, tool_pref) in tool_spots(req, size) {
                let tools = (rect, orient);
                for (a, p) in action_spots(req, Some(tools)) {
                    consider(Some(tools), a, tool_pref + p);
                }
            }
            for (t, a, p) in docked_spots(req, size) {
                consider(Some((t, Orientation::Horizontal)), a, p);
            }
        }
    }
    best.map(|(_, l)| l).unwrap_or_else(|| fallback(req))
}

/// Place a pop-up (colour palette, opacity slider) beside the tool bar, level
/// with the button it belongs to. `avoid` is chrome it must stay clear of;
/// covering the selection is allowed but the other side is preferred.
pub fn place_popup(
    bounds: Rect, tools: (Rect, Orientation), button: Rect,
    size: (i32, i32), sel: Rect, avoid: &[Rect], gap: i32,
) -> Rect {
    let ((tx, ty, tw, th), orient) = tools;
    let (w, h) = size;
    let cx = button.0 + (button.2 - w) / 2;
    let cy = button.1 + (button.3 - h) / 2;
    let sides = match orient {
        Orientation::Vertical   => [(tx - w - gap, cy), (tx + tw + gap, cy)],
        Orientation::Horizontal => [(cx, ty - h - gap), (cx, ty + th + gap)],
    };
    // The far side of a docked action row, when that row hugs the tool bar.
    let past = avoid.iter().flat_map(|&(ax, ay, aw, ah)| match orient {
        Orientation::Vertical   => [(ax - w - gap, cy), (ax + aw + gap, cy)],
        Orientation::Horizontal => [(cx, ay - h - gap), (cx, ay + ah + gap)],
    });
    sides.into_iter().chain(past)
        .map(|(x, y)| clamp_into(bounds, (x, y, w, h)))
        .min_by_key(|&r| {
            let chrome: i64 = overlap(r, tools.0)
                + avoid.iter().map(|&a| overlap(a, r)).sum::<i64>();
            chrome * 1000 + overlap(r, sel) + distance(r, button) as i64 * 10
        })
        .unwrap_or((bounds.0, bounds.1, w, h))
}

/// Tool-bar positions outside the selection, with their preference.
fn tool_spots(req: &PanelRequest, (len, thick): (i32, i32)) -> [(Rect, Orientation, i32); 4] {
    use Orientation::*;
    let (sx, sy, sw, sh) = req.sel;
    let g = req.gap;
    // Beside the selection while the column is at most twice its height;
    // past that the bar lies down.
    let (beside, along) = if sh * 2 >= len { (0, 60) } else { (60, 0) };
    let col = |x| slide_y(req.bounds, (x, sy, thick, len));
    let row = |y| slide_x(req.bounds, (sx + sw - len, y, len, thick));
    [
        (col(sx + sw + g),    Vertical,   beside),
        (col(sx - thick - g), Vertical,   beside + 20),
        (row(sy + sh + g),    Horizontal, along),
        (row(sy - thick - g), Horizontal, along + 20),
    ]
}

/// Action-row positions for a given tool bar, with their preference.
fn action_spots(req: &PanelRequest, tools: Option<(Rect, Orientation)>) -> Vec<(Rect, i32)> {
    let (sx, sy, sw, sh) = req.sel;
    let (w, h) = req.actions;
    let g = req.gap;
    let right = sx + sw - w;
    let row = |x, y| slide_x(req.bounds, (x, y, w, h));
    let mut out = vec![
        (row(right, sy + sh + g), 0),
        (row(sx,    sy + sh + g), 5),
        (row(right, sy - h - g),  10),
        (row(sx,    sy - h - g),  15),
        // Beside the selection, for regions as tall as the screen.
        (slide_y(req.bounds, (sx + sw + g, sy, w, h)), 40),
        (slide_y(req.bounds, (sx - w - g,  sy, w, h)), 45),
    ];
    match tools {
        Some(((tx, ty, tw, th), Orientation::Vertical)) => {
            // Capping the column, flush with the edge that faces the selection.
            let x = if tx >= sx + sw { tx } else { tx + tw - w };
            out.push(((x, ty + th + g, w, h), 20));
            out.push(((x, ty - h - g,  w, h), 25));
        }
        Some(((tx, ty, tw, th), Orientation::Horizontal)) => {
            // On the same line when the selection is wide enough to carry
            // both, otherwise as a second line.
            let inline = if sw >= tw + g + w { 0 } else { 30 };
            out.push(((tx - g - w,  ty, w, h), inline));
            out.push(((tx + tw + g, ty, w, h), inline + 5));
            out.push((row(tx + tw - w, ty + th + g), 10));
            out.push((row(tx + tw - w, ty - h - g),  10));
        }
        None => {}
    }
    // Last resort: on the selection, in a bottom corner.
    let (vx, vy, vw, vh) = intersect(req.bounds, req.sel);
    let y = vy + vh - DOCK_INSET - h;
    out.push(((vx + vw - DOCK_INSET - w, y - SIZE_LABEL_CLEARANCE, w, h), 60));
    out.push(((vx + DOCK_INSET, y, w, h), 65));
    out
}

/// Both panels as one strip on the selection's bottom edge, for regions that
/// leave no free space around them (a full-screen capture).
fn docked_spots(req: &PanelRequest, (len, thick): (i32, i32)) -> [(Rect, Rect, i32); 2] {
    let (aw, ah) = req.actions;
    let g = req.gap;
    let (vx, vy, vw, vh) = intersect(req.bounds, req.sel);
    let mut bottom = vy + vh - DOCK_INSET;
    if let Some(a) = req.avoid { bottom = bottom.min(a.1 - g); }

    let x = vx + (vw - (len + g + aw)) / 2;
    let line = ((x, bottom - thick, len, thick), (x + len + g, bottom - ah, aw, ah), -100);
    let stacked = (
        (vx + (vw - len) / 2, bottom - thick, len, thick),
        (vx + (vw - aw) / 2,  bottom - thick - g - ah, aw, ah),
        -50,
    );
    [line, stacked]
}

/// A monitor too small for any clean arrangement. Everything stays on screen
/// as far as it can.
fn fallback(req: &PanelRequest) -> PanelLayout {
    let (sx, sy, sw, sh) = req.sel;
    let tools = req.tools.map(|(len, thick)| {
        let (_, _, bw, bh) = req.bounds;
        if bh >= bw {
            (clamp_into(req.bounds, (sx + sw + req.gap, sy, thick, len)), Orientation::Vertical)
        } else {
            (clamp_into(req.bounds, (sx, sy + sh + req.gap, len, thick)), Orientation::Horizontal)
        }
    });
    let (w, h) = req.actions;
    let mut actions = clamp_into(req.bounds, (sx + sw - w, sy + sh + req.gap, w, h));
    if let Some((t, _)) = tools {
        if overlap(t, actions) > 0 {
            actions = clamp_into(req.bounds, (actions.0, t.1 - req.gap - h, w, h));
        }
    }
    PanelLayout { tools, actions }
}

// ── rect arithmetic ─────────────────────────────────────────────────────────

fn contains((bx, by, bw, bh): Rect, (x, y, w, h): Rect) -> bool {
    x >= bx && y >= by && x + w <= bx + bw && y + h <= by + bh
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let x = a.0.max(b.0);
    let y = a.1.max(b.1);
    let w = (a.0 + a.2).min(b.0 + b.2) - x;
    let h = (a.1 + a.3).min(b.1 + b.3) - y;
    (x, y, w.max(0), h.max(0))
}

fn overlap(a: Rect, b: Rect) -> i64 {
    let (_, _, w, h) = intersect(a, b);
    w as i64 * h as i64
}

/// Empty space between two rects along the axis they are further apart on.
fn distance(a: Rect, b: Rect) -> i32 {
    let dx = (b.0 - (a.0 + a.2)).max(a.0 - (b.0 + b.2));
    let dy = (b.1 - (a.1 + a.3)).max(a.1 - (b.1 + b.3));
    dx.max(dy).max(0)
}

fn slide_x((bx, _, bw, _): Rect, (x, y, w, h): Rect) -> Rect {
    (x.min(bx + bw - w).max(bx), y, w, h)
}

fn slide_y((_, by, _, bh): Rect, (x, y, w, h): Rect) -> Rect {
    (x, y.min(by + bh - h).max(by), w, h)
}

fn clamp_into(bounds: Rect, r: Rect) -> Rect { slide_y(bounds, slide_x(bounds, r)) }

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = (0, 0, 1920, 1080);
    const TOOLS: (i32, i32) = (543, 46);
    const ACTIONS: (i32, i32) = (206, 46);

    fn request(bounds: Rect, sel: Rect) -> PanelRequest {
        PanelRequest { bounds, sel, tools: Some(TOOLS), actions: ACTIONS, avoid: None, gap: 5 }
    }

    fn place(sel: Rect) -> (Rect, Orientation, Rect) {
        let l = place_panels(&request(SCREEN, sel));
        let (t, o) = l.tools.unwrap();
        (t, o, l.actions)
    }

    fn covered(sel: Rect) -> i64 {
        let (t, _, a) = place(sel);
        overlap(t, sel) + overlap(a, sel)
    }

    #[test]
    fn ordinary_region_keeps_the_familiar_layout() {
        let (t, o, a) = place((600, 300, 600, 400));
        assert_eq!((t, o), ((1205, 300, 46, 543), Orientation::Vertical));
        assert_eq!(a, (994, 705, 206, 46));
    }

    #[test]
    fn short_regions_get_a_horizontal_bar() {
        for sel in [(900, 500, 60, 30), (700, 960, 200, 80), (40, 500, 1840, 140)] {
            let (t, o, a) = place(sel);
            assert_eq!(o, Orientation::Horizontal, "{sel:?}");
            assert_eq!(covered(sel), 0, "{sel:?}");
            assert!(distance(t, a) <= 5, "{sel:?}: {t:?} / {a:?}");
        }
    }

    #[test]
    fn screen_tall_region_moves_actions_beside_it() {
        let sel = (1300, 20, 600, 1040);
        let (t, o, a) = place(sel);
        assert_eq!(o, Orientation::Vertical);
        assert_eq!(covered(sel), 0);
        assert!(distance(t, a) <= 5);
    }

    #[test]
    fn actions_follow_the_tools_to_the_left_side() {
        let (t, _, a) = place((1500, 700, 400, 360));
        assert_eq!(t.0 + t.2, 1495);
        assert_eq!(a.0, 1500, "the action row starts at the end the tools are on");
    }

    #[test]
    fn full_screen_docks_both_panels_as_one_strip() {
        let (t, o, a) = place(SCREEN);
        assert_eq!(o, Orientation::Horizontal);
        assert_eq!(t.1, a.1);
        assert_eq!(a.0, t.0 + t.2 + 5);
        assert_eq!(t.1 + t.3, 1080 - DOCK_INSET);
    }

    #[test]
    fn docked_strip_stays_clear_of_the_timeline() {
        let timeline = (600, 1024, 720, 40);
        let l = place_panels(&PanelRequest { avoid: Some(timeline), ..request(SCREEN, SCREEN) });
        assert_eq!(overlap(l.tools.unwrap().0, timeline) + overlap(l.actions, timeline), 0);
    }

    #[test]
    fn record_mode_places_only_the_action_row() {
        let sel = (1300, 20, 600, 1040);
        let l = place_panels(&PanelRequest {
            tools: None, actions: (86, 46), ..request(SCREEN, sel)
        });
        assert_eq!(l.tools, None);
        assert_eq!(overlap(l.actions, sel), 0);
    }

    /// The guarantees that must hold for any region on any monitor: panels on
    /// screen, never on each other, and off the shot when a gutter is free.
    #[test]
    fn holds_for_a_sweep_of_regions_and_monitors() {
        for bounds in [SCREEN, (-2560, -200, 2560, 1440), (0, 0, 1366, 768), (1920, 0, 1080, 1920)] {
            let (bx, by, bw, bh) = bounds;
            for x in (0..bw).step_by(97) { for y in (0..bh).step_by(89) {
                for w in [8, 120, 500, 1000, bw] { for h in [8, 90, 300, 700, bh] {
                    let sel = (bx + x, by + y, w.min(bw - x), h.min(bh - y));
                    let l = place_panels(&request(bounds, sel));
                    let (t, _) = l.tools.unwrap();
                    assert!(contains(bounds, t) && contains(bounds, l.actions), "{bounds:?} {sel:?}");
                    assert_eq!(overlap(t, l.actions), 0, "{bounds:?} {sel:?}");
                    let below = by + bh - (sel.1 + sel.3);
                    if below >= 102 || sel.1 - by >= 102 {
                        assert_eq!(overlap(t, sel) + overlap(l.actions, sel), 0, "{bounds:?} {sel:?}");
                    }
                }}
            }}
        }
    }

    #[test]
    fn popup_sits_by_its_button_and_off_the_panels() {
        for sel in [(600, 300, 600, 400), (900, 500, 60, 30), (700, 960, 200, 80), SCREEN,
                    (1500, 700, 400, 360), (40, 500, 1840, 140)] {
            let (t, o, a) = place(sel);
            let button = match o {
                Orientation::Vertical   => (t.0 + 5, t.1 + 382, 36, 36),
                Orientation::Horizontal => (t.0 + 382, t.1 + 5, 36, 36),
            };
            let p = place_popup(SCREEN, (t, o), button, (184, 224), sel, &[a], 5);
            assert!(contains(SCREEN, p), "{sel:?}");
            assert_eq!(overlap(p, t) + overlap(p, a), 0, "{sel:?}: {p:?}");
            assert!(distance(p, button) <= 70, "{sel:?}: {p:?} vs {button:?}");
        }
    }
}
