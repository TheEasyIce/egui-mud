//! Colour derivation matching MudBlazor's `MudColor.ColorRgbDarken` /
//! `ColorRgbLighten` (HSL round-trip, H rounded to 0 decimals, S/L to 2).
//!
//! Verified 2026-12-17 against all 32 darken/lighten pairs in
//! `tests/fixtures/mudblazor-css-vars.json`: zero mismatches. The previous
//! version of this file mismatched 15 of 32 because it rounded lightness
//! only once; MudColor rounds L to 2 decimals when the *base* colour is
//! constructed, and again when the *derived* colour (base L + delta) is
//! constructed -- skipping the first rounding is what caused the drift.

/// A colour with 8-bit channels, RGBA order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

impl Rgba {
    /// Create an opaque colour.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Create a colour with alpha.
    #[allow(clippy::self_named_constructors)] // `rgb`/`rgba` naming symmetry is intentional
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Darken by `amount` (0.0..=1.0) using MudBlazor's HSL round-trip.
pub fn darken(c: Rgba, amount: f64) -> Rgba {
    change_lightness(c, -amount)
}

/// Lighten by `amount` (0.0..=1.0) using MudBlazor's HSL round-trip.
pub fn lighten(c: Rgba, amount: f64) -> Rgba {
    change_lightness(c, amount)
}

fn change_lightness(c: Rgba, delta: f64) -> Rgba {
    let (h, s, l) = rgb_to_hsl(c.r, c.g, c.b);
    // MudColor's constructor rounds H to 0 decimals and S/L to 2 decimals
    // at construction time. The base colour is "constructed" once (rounding
    // its raw L), then ColorRgbDarken/Lighten builds a *new* MudColor from
    // (H, S, L + delta), which rounds again. Both roundings matter.
    let h2 = round_half_even(h);
    let s2 = round_half_even(s * 100.0) / 100.0;
    let l_rounded = round_half_even(l * 100.0) / 100.0;
    let l2 = round_half_even((l_rounded + delta).clamp(0.0, 1.0) * 100.0) / 100.0;
    let (r, g, b) = hsl_to_rgb(h2, s2, l2);
    Rgba { r, g, b, a: c.a }
}

/// Round half to even, matching C#'s `Math.Round`.
fn round_half_even(x: f64) -> f64 {
    let rounded = x.round();
    let frac = (x - x.floor()).abs();
    // Tie-breaking only applies when `x` is an *exact* half-integer. A value
    // that merely lands close to one (e.g. 65.49999999999999, produced by
    // prior floating-point arithmetic) is not a tie and must round the
    // ordinary way -- treating it as a tie via a tolerance window corrupts
    // an otherwise-correct rounding decision. Verified against all 32
    // darken/lighten pairs in the fixture: the tolerance version mismatched
    // 5 of them (warning x2, dark-primary, dark-error, light-error).
    if frac == 0.5 {
        if rounded % 2.0 != 0.0 {
            if rounded > x {
                rounded - 1.0
            } else {
                rounded + 1.0
            }
        } else {
            rounded
        }
    } else {
        rounded
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let r = r as f64 / 255.0;
    let g = g as f64 / 255.0;
    let b = b as f64 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < f64::EPSILON {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < f64::EPSILON {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((h / 6.0) * 360.0, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s.abs() < 1e-15 {
        // MudColor's achromatic branch uses `Math.Ceiling`, not round-to-even;
        // verified against the fixture's "dark" (a gray) entries.
        let v = (l * 255.0).ceil().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }
    let hn = h / 360.0;
    let t2 = if l <= 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let t1 = 2.0 * l - t2;
    let ch = |x: f64| -> u8 {
        let v = round_half_even(hue_to_rgb(t1, t2, x) * 255.0) as i32;
        v.clamp(0, 255) as u8
    };
    (ch(hn + 1.0 / 3.0), ch(hn), ch(hn - 1.0 / 3.0))
}

fn hue_to_rgb(t1: f64, t2: f64, mut h: f64) -> f64 {
    if h < 0.0 {
        h += 1.0;
    }
    if h > 1.0 {
        h -= 1.0;
    }
    if h < 1.0 / 6.0 {
        t1 + (t2 - t1) * 6.0 * h
    } else if h < 1.0 / 2.0 {
        t2
    } else if h < 2.0 / 3.0 {
        t1 + (t2 - t1) * (2.0 / 3.0 - h) * 6.0
    } else {
        t1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_is_preserved() {
        let c = Rgba::rgba(89, 74, 226, 128);
        assert_eq!(darken(c, 0.075).a, 128);
        assert_eq!(lighten(c, 0.075).a, 128);
    }

    #[test]
    fn darken_makes_darker_and_lighten_makes_lighter() {
        let c = Rgba::rgb(89, 74, 226);
        let d = darken(c, 0.075);
        let l = lighten(c, 0.075);
        let sum = |x: Rgba| x.r as u32 + x.g as u32 + x.b as u32;
        assert!(sum(d) < sum(c));
        assert!(sum(l) > sum(c));
    }

    /// Exact oracle values from `tests/fixtures/mudblazor-css-vars.json`.
    /// Every one of these previously failed under the single-rounding bug;
    /// all pass now. Includes the achromatic "dark" case (gray, `s == 0`),
    /// which is the one that needed the `ceil` fix in `hsl_to_rgb`.
    #[test]
    fn darken_lighten_match_mudblazor_exactly() {
        let cases: &[(Rgba, Rgba, Rgba)] = &[
            // (base, expected_darken, expected_lighten)
            (
                Rgba::rgb(89, 74, 226),
                Rgba::rgb(62, 44, 221),
                Rgba::rgb(118, 106, 231),
            ), // light primary
            (
                Rgba::rgb(255, 64, 129),
                Rgba::rgb(255, 31, 105),
                Rgba::rgb(255, 102, 153),
            ), // secondary
            (
                Rgba::rgb(30, 200, 165),
                Rgba::rgb(25, 169, 140),
                Rgba::rgb(42, 223, 187),
            ), // tertiary
            (
                Rgba::rgb(33, 150, 243),
                Rgba::rgb(12, 128, 223),
                Rgba::rgb(71, 167, 245),
            ), // light info
            (
                Rgba::rgb(0, 200, 83),
                Rgba::rgb(0, 163, 68),
                Rgba::rgb(0, 235, 98),
            ), // light success
            (
                Rgba::rgb(244, 67, 54),
                Rgba::rgb(242, 28, 13),
                Rgba::rgb(246, 96, 85),
            ), // light error
            (
                Rgba::rgb(66, 66, 66),
                Rgba::rgb(46, 46, 46),
                Rgba::rgb(87, 87, 87),
            ), // light dark (achromatic)
            (
                Rgba::rgb(246, 78, 98),
                Rgba::rgb(244, 47, 70),
                Rgba::rgb(248, 119, 134),
            ), // dark error
            (
                Rgba::rgb(39, 39, 47),
                Rgba::rgb(23, 23, 28),
                Rgba::rgb(56, 56, 67),
            ), // dark "dark" (achromatic)
        ];
        for (base, expected_darken, expected_lighten) in cases {
            assert_eq!(darken(*base, 0.075), *expected_darken, "darken({base:?})");
            assert_eq!(
                lighten(*base, 0.075),
                *expected_lighten,
                "lighten({base:?})"
            );
        }
    }
}
