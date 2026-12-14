//! Mosaic drawing (shared with Another Rift and Terminal Orbit): each cell is sampled on a
//! 4x6 grid and drawn with whichever
//! character, with two colours, matches those samples best. The characters are
//! the ones whose shapes are pure geometry, so every font and every terminal
//! that draws them itself shows the same thing: half blocks, quadrants,
//! sextants, and the diagonal wedges and triangles of Unicode's Symbols for
//! Legacy Computing (U+1FB3C to U+1FB6F). The idea of matching every cell
//! against a whole font comes from viznut's Unscii and its bm2uns converter.

use std::sync::OnceLock;

/// Samples per cell, across and down.
pub const SX: usize = 4;
pub const SY: usize = 6;
pub const N: usize = SX * SY;

/// A wedge is used only when its leftover error is below this share of the
/// best plain shape's.
const SLANT_KEEP: f32 = 0.67;

/// One character and the samples it covers, bit `row * SX + col`.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub ch: char,
    pub mask: u32,
}

const FULL: u32 = (1 << N) - 1;

// Corners and edge points the wedges are named by, in cell units
// (x across, y down, both 0 to 1).
fn point(name: &str) -> (f64, f64) {
    match name {
        "UL" => (0.0, 0.0),
        "UC" => (0.5, 0.0),
        "UR" => (1.0, 0.0),
        "UML" => (0.0, 1.0 / 3.0),
        "LML" => (0.0, 2.0 / 3.0),
        "UMR" => (1.0, 1.0 / 3.0),
        "LMR" => (1.0, 2.0 / 3.0),
        "LL" => (0.0, 1.0),
        "LC" => (0.5, 1.0),
        "LR" => (1.0, 1.0),
        _ => unreachable!("{name}"),
    }
}

/// U+1FB3C to U+1FB67: the corner whose side of the line is filled, and the
/// line, from the Unicode names ("LOWER LEFT BLOCK DIAGONAL LOWER MIDDLE LEFT
/// TO LOWER CENTRE" is LL, LML to LC).
const WEDGES: [(&str, &str, &str); 44] = [
    ("LL", "LML", "LC"), ("LL", "LML", "LR"), ("LL", "UML", "LC"), ("LL", "UML", "LR"),
    ("LL", "UL", "LC"),
    ("LR", "UML", "UC"), ("LR", "UML", "UR"), ("LR", "LML", "UC"), ("LR", "LML", "UR"),
    ("LR", "LL", "UC"), ("LR", "LML", "UMR"), ("LR", "LC", "LMR"), ("LR", "LL", "LMR"),
    ("LR", "LC", "UMR"), ("LR", "LL", "UMR"), ("LR", "LC", "UR"),
    ("LL", "UC", "UMR"), ("LL", "UL", "UMR"), ("LL", "UC", "LMR"), ("LL", "UL", "LMR"),
    ("LL", "UC", "LR"), ("LL", "UML", "LMR"),
    ("UR", "LML", "LC"), ("UR", "LML", "LR"), ("UR", "UML", "LC"), ("UR", "UML", "LR"),
    ("UR", "UL", "LC"),
    ("UL", "UML", "UC"), ("UL", "UML", "UR"), ("UL", "LML", "UC"), ("UL", "LML", "UR"),
    ("UL", "LL", "UC"), ("UL", "LML", "UMR"), ("UL", "LC", "LMR"), ("UL", "LL", "LMR"),
    ("UL", "LC", "UMR"), ("UL", "LL", "UMR"), ("UL", "LC", "UR"),
    ("UR", "UC", "UMR"), ("UR", "UL", "UMR"), ("UR", "UC", "LMR"), ("UR", "UL", "LMR"),
    ("UR", "UC", "LR"), ("UR", "UML", "LMR"),
];

/// Which samples a shape covers: each sample's own little rectangle is
/// supersampled 8x8 and counts when more than half of it is inside.
fn mask_of(inside: impl Fn(f64, f64) -> bool) -> u32 {
    let mut mask = 0;
    for r in 0..SY {
        for c in 0..SX {
            let mut n = 0;
            for j in 0..8 {
                for i in 0..8 {
                    let x = (c as f64 + (i as f64 + 0.5) / 8.0) / SX as f64;
                    let y = (r as f64 + (j as f64 + 0.5) / 8.0) / SY as f64;
                    if inside(x, y) { n += 1; }
                }
            }
            if n > 32 { mask |= 1 << (r * SX + c); }
        }
    }
    mask
}

fn side(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn in_triangle(p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    let (d1, d2, d3) = (side(a, b, p), side(b, c, p), side(c, a, p));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// Every character the mosaic may use, each mask once (simplest shape first).
pub fn glyphs() -> &'static [Glyph] {
    static G: OnceLock<Vec<Glyph>> = OnceLock::new();
    G.get_or_init(|| {
        let mut v: Vec<Glyph> = Vec::new();
        let mut add = |ch: char, mask: u32| {
            if mask != 0 && !v.iter().any(|g| g.mask == mask) {
                v.push(Glyph { ch, mask });
            }
        };
        add('█', FULL);
        add('▀', mask_of(|_, y| y < 0.5));
        add('▄', mask_of(|_, y| y >= 0.5));
        add('▌', mask_of(|x, _| x < 0.5));
        add('▐', mask_of(|x, _| x >= 0.5));
        // Thin bars from the classic block elements, for one-sample stripes:
        // lower and upper eighths, left and right eighths (those that cover
        // samples the halves and sextants do not already)
        for (i, ch) in "▁▂▃▄▅▆▇".chars().enumerate() {
            let t = 1.0 - (i + 1) as f64 / 8.0;
            add(ch, mask_of(|_, y| y >= t));
        }
        add('▔', mask_of(|_, y| y < 0.125));
        for (i, ch) in "▏▎▍▌▋▊▉".chars().enumerate() {
            let t = (i + 1) as f64 / 8.0;
            add(ch, mask_of(|x, _| x < t));
        }
        add('▕', mask_of(|x, _| x >= 0.875));
        // Quadrants: bit 0 upper left, 1 upper right, 2 lower left, 3 lower right.
        const QUAD: [char; 16] = [' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛',
                                  '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█'];
        for (q, &ch) in QUAD.iter().enumerate().skip(1) {
            add(ch, mask_of(|x, y| {
                let bit = (y >= 0.5) as usize * 2 + (x >= 0.5) as usize;
                q & (1 << bit) != 0
            }));
        }
        // Sextants: bit 0 top left, 1 top right, 2 middle left, ... 5 bottom right.
        for s in 1..63usize {
            let ch = match s {
                21 => '▌',
                42 => '▐',
                m => {
                    let skip = (m > 21) as u32 + (m > 42) as u32;
                    char::from_u32(0x1FB00 + m as u32 - 1 - skip).unwrap()
                }
            };
            add(ch, mask_of(|x, y| {
                let bit = ((y * 3.0) as usize).min(2) * 2 + (x >= 0.5) as usize;
                s & (1 << bit) != 0
            }));
        }
        // Wedges: the side of the line holding the named corner is filled.
        for (i, (corner, a, b)) in WEDGES.iter().enumerate() {
            let (k, a, b) = (point(corner), point(a), point(b));
            let want = side(a, b, k).signum();
            let ch = char::from_u32(0x1FB3C + i as u32).unwrap();
            add(ch, mask_of(|x, y| side(a, b, (x, y)) * want > 0.0));
        }
        // U+1FB6C to U+1FB6F: one quarter triangles meeting at the centre
        // (left, upper, right, lower); their three-quarter partners are the
        // same split with the colours swapped.
        let m = (0.5, 0.5);
        let tri = [((0.0, 0.0), (0.0, 1.0)), ((0.0, 0.0), (1.0, 0.0)),
                   ((1.0, 0.0), (1.0, 1.0)), ((0.0, 1.0), (1.0, 1.0))];
        for (i, (a, b)) in tri.iter().enumerate() {
            let ch = char::from_u32(0x1FB6C + i as u32).unwrap();
            add(ch, mask_of(|x, y| in_triangle((x, y), *a, *b, m)));
        }
        v
    })
}

/// Whether point (x, y) of a cell (both 0 to 1, y down) is in the
/// foreground of `ch`, by the character's own geometry: for drawing frames
/// as a terminal shows them.
pub fn covers(ch: char, x: f64, y: f64) -> bool {
    let c = ch as u32;
    match ch {
        ' ' => false,
        '█' => true,
        '▀' => y < 0.5,
        '▔' => y < 0.125,
        '▕' => x >= 0.875,
        '\u{2581}'..='\u{2588}' => y >= 1.0 - (c - 0x2580) as f64 / 8.0,
        '\u{2589}'..='\u{258F}' => x < (0x2590 - c) as f64 / 8.0,
        '▐' => x >= 0.5,
        '\u{2596}'..='\u{259F}' => {
            const Q: [u8; 10] = [4, 8, 1, 13, 9, 7, 11, 2, 6, 14];
            Q[(c - 0x2596) as usize] & (1 << ((y >= 0.5) as u8 * 2 + (x >= 0.5) as u8)) != 0
        }
        '\u{1FB00}'..='\u{1FB3B}' => {
            let mut m = c - 0x1FB00 + 1;
            if m >= 21 { m += 1; }
            if m >= 42 { m += 1; }
            let bit = ((y * 3.0) as u32).min(2) * 2 + (x >= 0.5) as u32;
            m & (1 << bit) != 0
        }
        '\u{1FB3C}'..='\u{1FB67}' => {
            let (corner, a, b) = WEDGES[(c - 0x1FB3C) as usize];
            let (k, a, b) = (point(corner), point(a), point(b));
            side(a, b, (x, y)) * side(a, b, k).signum() > 0.0
        }
        '\u{1FB6C}'..='\u{1FB6F}' => {
            let tri = [((0.0, 0.0), (0.0, 1.0)), ((0.0, 0.0), (1.0, 0.0)),
                       ((1.0, 0.0), (1.0, 1.0)), ((0.0, 1.0), (1.0, 1.0))];
            let (a, b) = tri[(c - 0x1FB6C) as usize];
            in_triangle((x, y), a, b, (0.5, 0.5))
        }
        _ => false,
    }
}

/// The best character and its two colours for a fully covered cell, samples
/// row by row. Each split of the samples is scored by how far they lie from
/// the mean colour of their own side (least squares); the lower, the better.
pub fn best(s: &[(u8, u8, u8); N]) -> (char, (u8, u8, u8), (u8, u8, u8)) {
    let f: [[f32; 3]; N] = std::array::from_fn(|i| [s[i].0 as f32, s[i].1 as f32, s[i].2 as f32]);
    let mut total = [0f32; 3];
    for c in &f { for k in 0..3 { total[k] += c[k]; } }
    let mean = |sum: [f32; 3], n: f32| -> (u8, u8, u8) {
        ((sum[0] / n).round() as u8, (sum[1] / n).round() as u8, (sum[2] / n).round() as u8)
    };
    let flat = mean(total, N as f32);
    // A cell this even is a full block: no split could beat the threshold.
    let energy: f32 = f.iter().map(|c| c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sum();
    if energy - (total[0] * total[0] + total[1] * total[1] + total[2] * total[2]) / N as f32 <= 400.0 {
        return ('█', flat, flat);
    }
    // Plain shapes (blocks, quadrants, sextants) and slanted ones (wedges,
    // triangles) are scored apart: a slant has to fit clearly better than
    // the best plain shape, else dithering and thin stripes come out as a
    // zigzag of wedges where a plain stripe reads truer.
    let mut best_gain = 0f32;
    let mut out = ('█', flat, flat);
    let mut slant_gain = 0f32;
    let mut slant = out;
    let base = (total[0] * total[0] + total[1] * total[1] + total[2] * total[2]) / N as f32;
    for g in glyphs() {
        let n1 = g.mask.count_ones() as usize;
        if n1 == 0 || n1 == N { continue; }
        let mut s1 = [0f32; 3];
        let mut bits = g.mask;
        while bits != 0 {
            let i = bits.trailing_zeros() as usize;
            for k in 0..3 { s1[k] += f[i][k]; }
            bits &= bits - 1;
        }
        let s0 = [total[0] - s1[0], total[1] - s1[1], total[2] - s1[2]];
        let n0 = (N - n1) as f32;
        let gain = (s1[0] * s1[0] + s1[1] * s1[1] + s1[2] * s1[2]) / n1 as f32
                 + (s0[0] * s0[0] + s0[1] * s0[1] + s0[2] * s0[2]) / n0
                 - base;
        // Only worth a shape when it explains a visible difference.
        if gain <= 400.0 { continue; }
        let is_slant = ('\u{1FB3C}'..='\u{1FB6F}').contains(&g.ch);
        if is_slant {
            if gain > slant_gain {
                slant_gain = gain;
                slant = (g.ch, mean(s1, n1 as f32), mean(s0, n0));
            }
        } else if gain > best_gain {
            best_gain = gain;
            out = (g.ch, mean(s1, n1 as f32), mean(s0, n0));
        }
    }
    // the slant must remove a third of what the plain shape leaves unexplained
    let spread = energy - base;
    if slant_gain > best_gain && spread - slant_gain < (spread - best_gain) * SLANT_KEEP {
        return slant;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_shapes_match_their_samples() {
        // every glyph's geometry, sampled at the sample centres, is its mask
        for g in glyphs() {
            let mut m = 0u32;
            for r in 0..SY {
                for c in 0..SX {
                    let (x, y) = ((c as f64 + 0.5) / SX as f64, (r as f64 + 0.5) / SY as f64);
                    if covers(g.ch, x, y) { m |= 1 << (r * SX + c); }
                }
            }
            let diff = (m ^ g.mask).count_ones();
            assert!(diff <= 2, "{} {:024b} vs {:024b}", g.ch, m, g.mask);
        }
    }

    #[test]
    fn every_shape_is_distinct_and_known() {
        let g = glyphs();
        // full block, halves, quadrants, sextants, 44 wedges and 4 triangles,
        // less the ones that cover the same samples
        assert!(g.len() > 100, "{} glyphs", g.len());
        for (i, a) in g.iter().enumerate() {
            for b in &g[i + 1..] { assert_ne!(a.mask, b.mask, "{} {}", a.ch, b.ch); }
        }
    }

    #[test]
    fn wedges_fill_the_named_corner() {
        // U+1FB3C, lower left block, lower middle left to lower centre:
        // the bottom left sample is in, the top right is out
        let g = glyphs().iter().find(|g| g.ch == '\u{1FB3C}').unwrap();
        assert!(g.mask & (1 << ((SY - 1) * SX)) != 0);
        assert!(g.mask & (1 << (SX - 1)) == 0);
    }

    #[test]
    fn a_diagonal_edge_picks_a_wedge() {
        // dark above the line from the left middle to the bottom right, light below
        let mut s = [(0u8, 0u8, 0u8); N];
        for r in 0..SY {
            for c in 0..SX {
                let (x, y) = ((c as f64 + 0.5) / SX as f64, (r as f64 + 0.5) / SY as f64);
                let below = y > 0.5 + 0.5 * x;
                s[r * SX + c] = if below { (200, 180, 120) } else { (10, 20, 60) };
            }
        }
        let (ch, fg, bg) = best(&s);
        assert!(('\u{1FB3C}'..='\u{1FB6F}').contains(&ch), "{ch:?}");
        let lum = |c: (u8, u8, u8)| c.0 as u32 + c.1 as u32 + c.2 as u32;
        assert!(lum(fg) != lum(bg));
    }

    #[test]
    fn a_flat_cell_is_a_full_block() {
        let s = [(90u8, 120u8, 200u8); N];
        assert_eq!(best(&s).0, '█');
    }
}

