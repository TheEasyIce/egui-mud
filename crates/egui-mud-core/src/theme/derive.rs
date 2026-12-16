//! Colour derivation matching MudBlazor's `MudColor.ColorRgbDarken` /
//! `ColorRgbLighten` (HSL round-trip, H rounded to 0 decimals, S/L to 2).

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
    // MudColor constructor rounds H to 0 decimals, S/L to 2 decimals, and
    // applies delta before rounding L. Banker's rounding matches C# Math.Round.
    let h2 = round_half_even(h);
    let s2 = round_half_even(s * 100.0) / 100.0;
    let l2 = round_half_even((l + delta).clamp(0.0, 1.0) * 100.0) / 100.0;
    let (r, g, b) = hsl_to_rgb(h2, s2, l2);
    Rgba { r, g, b, a: c.a }
}

/// Round half to even, matching C#'s `Math.Round`.
fn round_half_even(x: f64) -> f64 {
    let rounded = x.round();
    let frac = (x - x.floor()).abs();
    if (frac - 0.5).abs() < 1e-10 {
        if rounded % 2.0 != 0.0 {
            if rounded > x { rounded - 1.0 } else { rounded + 1.0 }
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
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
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
        let v = round_half_even(l * 255.0) as u8;
        return (v, v, v);
    }
    let hn = h / 360.0;
    let t2 = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let t1 = 2.0 * l - t2;
    let ch = |x: f64| -> u8 {
        let v = round_half_even(hue_to_rgb(t1, t2, x) * 255.0) as i32;
        v.clamp(0, 255) as u8
    };
    (ch(hn + 1.0 / 3.0), ch(hn), ch(hn - 1.0 / 3.0))
}

fn hue_to_rgb(t1: f64, t2: f64, mut h: f64) -> f64 {
    if h < 0.0 { h += 1.0; }
    if h > 1.0 { h -= 1.0; }
    if h < 1.0 / 6.0 { t1 + (t2 - t1) * 6.0 * h }
    else if h < 1.0 / 2.0 { t2 }
    else if h < 2.0 / 3.0 { t1 + (t2 - t1) * (2.0 / 3.0 - h) * 6.0 }
    else { t1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darken_primary_matches_mudblazor() {
        let c = Rgba::rgb(89, 74, 226);
        let d = darken(c, 0.075);
        assert_eq!((d.r, d.g, d.b), (62, 44, 221));
    }

    #[test]
    fn lighten_primary_matches_mudblazor() {
        let c = Rgba::rgb(89, 74, 226);
        let l = lighten(c, 0.075);
        assert_eq!((l.r, l.g, l.b), (118, 106, 231));
    }

    #[test]
    fn darken_secondary_matches_mudblazor() {
        let c = Rgba::rgb(255, 64, 129);
        let d = darken(c, 0.075);
        assert_eq!((d.r, d.g, d.b), (255, 31, 105));
    }

    #[test]
    fn darken_dark_primary_matches_mudblazor() {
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
