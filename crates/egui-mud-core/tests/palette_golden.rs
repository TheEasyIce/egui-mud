//! Golden test: every key in `tests/fixtures/mudblazor-css-vars.json` must
//! match the `Palette` values within ±1/255 per channel.
//!
//! Run with `cargo test -p egui-mud-core --test palette_golden`.

#[cfg(test)]
mod golden {
    use egui_mud_core::theme::derive::Rgba;
    use egui_mud_core::theme::palette::Palette;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::fs;

    fn load_fixture() -> Value {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/mudblazor-css-vars.json"
        );
        let text = fs::read_to_string(path).expect("read palette fixture");
        serde_json::from_str(&text).expect("parse palette fixture")
    }

    fn parse_css_color(s: &str) -> Option<Rgba> {
        if let Some(hex) = s.strip_prefix('#') {
            let h = hex.trim();
            if h.len() == 6 {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                return Some(Rgba::rgb(r, g, b));
            }
            return None;
        }
        let inner = s
            .strip_prefix("rgb(")
            .or_else(|| s.strip_prefix("rgba("))?
            .strip_suffix(')')?;
        let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();
        if parts.len() < 3 {
            return None;
        }
        let r: u8 = parts[0].parse().ok()?;
        let g: u8 = parts[1].parse().ok()?;
        let b: u8 = parts[2].parse().ok()?;
        let a = if parts.len() >= 4 {
            let af: f64 = parts[3].parse().ok()?;
            (af * 255.0).round() as u8
        } else {
            255
        };
        Some(Rgba::rgba(r, g, b, a))
    }

    fn palette_to_map(p: &Palette) -> HashMap<&'static str, Rgba> {
        let mut m = HashMap::new();
        m.insert("primary", p.primary);
        m.insert("primary-darken", p.primary_darken);
        m.insert("primary-lighten", p.primary_lighten);
        m.insert("secondary", p.secondary);
        m.insert("secondary-darken", p.secondary_darken);
        m.insert("secondary-lighten", p.secondary_lighten);
        m.insert("tertiary", p.tertiary);
        m.insert("tertiary-darken", p.tertiary_darken);
        m.insert("tertiary-lighten", p.tertiary_lighten);
        m.insert("info", p.info);
        m.insert("info-darken", p.info_darken);
        m.insert("info-lighten", p.info_lighten);
        m.insert("success", p.success);
        m.insert("success-darken", p.success_darken);
        m.insert("success-lighten", p.success_lighten);
        m.insert("warning", p.warning);
        m.insert("warning-darken", p.warning_darken);
        m.insert("warning-lighten", p.warning_lighten);
        m.insert("error", p.error);
        m.insert("error-darken", p.error_darken);
        m.insert("error-lighten", p.error_lighten);
        m.insert("dark", p.dark);
        m.insert("dark-darken", p.dark_darken);
        m.insert("dark-lighten", p.dark_lighten);
        m.insert("text-primary", p.text_primary);
        m.insert("text-secondary", p.text_secondary);
        m.insert("text-disabled", p.text_disabled);
        m.insert("action-default", p.action_default);
        m.insert("action-disabled", p.action_disabled);
        m.insert("action-disabled-background", p.action_disabled_background);
        m.insert("background", p.background);
        m.insert("background-gray", p.background_gray);
        m.insert("surface", p.surface);
        m.insert("drawer-background", p.drawer_background);
        m.insert("drawer-text", p.drawer_text);
        m.insert("drawer-icon", p.drawer_icon);
        m.insert("appbar-background", p.appbar_background);
        m.insert("appbar-text", p.appbar_text);
        m.insert("lines-default", p.lines_default);
        m.insert("lines-inputs", p.lines_inputs);
        m.insert("table-lines", p.table_lines);
        m.insert("table-striped", p.table_striped);
        m.insert("table-hover", p.table_hover);
        m.insert("divider", p.divider);
        m.insert("divider-light", p.divider_light);
        m.insert("skeleton", p.skeleton);
        m.insert("gray-default", p.gray_default);
        m.insert("gray-light", p.gray_light);
        m.insert("gray-lighter", p.gray_lighter);
        m.insert("gray-dark", p.gray_dark);
        m.insert("gray-darker", p.gray_darker);
        m.insert("overlay-dark", p.overlay_dark);
        m.insert("overlay-light", p.overlay_light);
        m.insert("black", p.black);
        m.insert("white", p.white);
        m
    }

    fn assert_close(key: &str, got: Rgba, expected: Rgba) {
        let tol = 1u8;
        let ok = got.r.abs_diff(expected.r) <= tol
            && got.g.abs_diff(expected.g) <= tol
            && got.b.abs_diff(expected.b) <= tol
            && got.a.abs_diff(expected.a) <= tol;
        assert!(
            ok,
            "palette key `{key}`: got {got:?}, expected {expected:?} (tolerance ±{tol})"
        );
    }

    #[test]
    fn light_palette_matches_fixture() {
        let fixture = load_fixture();
        let light = fixture["light"].as_object().expect("light object");
        let map = palette_to_map(&Palette::light());
        let mut checked = 0usize;
        for (key, value) in light {
            if key.ends_with("-rgb") || key.ends_with("-hover") {
                continue;
            }
            let Some(css) = value.as_str() else { continue };
            let Some(expected) = parse_css_color(css) else {
                continue;
            };
            let Some(&got) = map.get(key.as_str()) else {
                // Keys like `border-opacity` are not colours.
                continue;
            };
            assert_close(key, got, expected);
            checked += 1;
        }
        assert!(
            checked >= 50,
            "expected to check at least 50 light keys, got {checked}"
        );
    }

    #[test]
    fn dark_palette_matches_fixture() {
        let fixture = load_fixture();
        let dark = fixture["dark"].as_object().expect("dark object");
        let map = palette_to_map(&Palette::dark());
        let mut checked = 0usize;
        for (key, value) in dark {
            if key.ends_with("-rgb") || key.ends_with("-hover") {
                continue;
            }
            let Some(css) = value.as_str() else { continue };
            let Some(expected) = parse_css_color(css) else {
                continue;
            };
            let Some(&got) = map.get(key.as_str()) else {
                continue;
            };
            assert_close(key, got, expected);
            checked += 1;
        }
        assert!(
            checked >= 50,
            "expected to check at least 50 dark keys, got {checked}"
        );
    }
}
