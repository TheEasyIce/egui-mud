//! Colour derivation matching MudBlazor's `MudColor.ColorRgbDarken` /
//! `ColorRgbLighten` (HSL round-trip, H rounded to 0 decimals, S/L to 2).
//!
//! The algorithm is a direct port of `MudColor.ColorDarken(0.075)` and
//! `ColorLighten(0.075)` as used by `PaletteLight` / `PaletteDark`.

/// A colour with 8-bit channels, RGBA order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// Create an opaque colour.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Create a colour with alpha.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Darken by `amount` (0.0..=1.0) using MudBlazor's HSL round-trip.
///
/// Mirrors `MudColor.ColorRgbDarken` → `ColorDarken(0.075)`.
pub fn darken(c: Rgba, amount: f64) -> Rgba {
    change_lightness(c, -amount)
}

/// Lighten by `amount` (0.0..=1.0) using MudBlazor's HSL round-trip.
///
/// Mirrors `MudColor.ColorRgbLighten` → `ColorLighten(0.075)`.
pub fn lighten(c: Rgba, amount: f64) -> Rgba {
    change_lightness(c, amount)
}

fn change_lightness(c: Rgba, delta: f64) -> Rgba {
    let (h, s, l) = rgb_to_hsl(c.r, c.g, c.b);
    // MudColor constructor rounds H to 0 decimals, S/L to 2 decimals.
    let h = h.round();
    let s = (s * 100.0).round() / 100.0;
    let l = (l * 100.0).round() / 100.0;
    let l2 = ((l + delta).clamp(0.0, 1.0) * 100.0).round() / 100.0;
    let (r, g, b) = hsl_to_rgb(h, s, l2);
    Rgba { r, g, b, a: c.a }
}

/// Convert RGB (0..=255) to HSL (H 0..=360, S/L 0..=1).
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

/// Convert HSL (H 0..=360, S/L 0..=1) to RGB (0..=255).
fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s.abs() < 1e-15 {
        let v = (l * 255.0).ceil() as u8;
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
        let v = (hue_to_rgb(t1, t2, x) * 255.0).round() as i32;
        v.clamp(0, 255) as u8
    };
    (
        ch(hn + 1.0 / 3.0),
        ch(hn),
        ch(hn - 1.0 / 3.0),
    )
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
    fn darken_primary_matches_mudblazor() {
        // light primary rgba(89,74,226,1) -> darken rgb(62,44,221)
        let c = Rgba::rgb(89, 74, 226);
        let d = darken(c, 0.075);
        assert_eq!((d.r, d.g, d.b), (62, 44, 221));
    }

    #[test]
    fn lighten_primary_matches_mudblazor() {
        // light primary rgba(89,74,226,1) -> lighten rgb(118,106,231)
        let c = Rgba::rgb(89, 74, 226);
        let l = lighten(c, 0.075);
        assert_eq!((l.r, l.g, l.b), (118, 106, 231));
    }

    #[test]
    fn darken_secondary_matches_mudblazor() {
        // light secondary rgba(255,64,129,1) -> darken rgb(255,31,105)
        let c = Rgba::rgb(255, 64, 129);
        let d = darken(c, 0.075);
        assert_eq!((d.r, d.g, d.b), (255, 31, 105));
    }

    #[test]
    fn darken_dark_primary_matches_mudblazor() {
        // dark primary rgba(119,107,231,1) -> darken rgb(90,75,226)
        let c = Rgba::rgb(119, 107, 231);
        let d = darken(c, 0.075);
        assert_eq!((d.r, d.g, d.b), (90, 75, 226));
    }

    #[test]
    fn alpha_is_preserved() {
        let c = Rgba::rgba(89, 74, 226, 128);
        assert_eq!(darken(c, 0.075).a, 128);
        assert_eq!(lighten(c, 0.075).a, 128);
    }
}
