#!/usr/bin/env python3
"""Generate tests/fixtures/mudblazor-css-vars.json.

Light values are copied verbatim from MudBlazor's own unit test
ThemeProviderTests.DifferentCultures (expected CSS lines) -- an independent
oracle. Dark base values are transcribed from PaletteDark.cs at commit
44356bb6. Derived (darken/lighten) values are computed with the exact HSL
algorithm from MudColor.cs: H rounded to 0 decimals, S/L rounded to 2
decimals, HslToRgb uses banker's rounding.

Sources (pinned 2026-12-16):
  Palette.cs             5b83c97b612acacaa107502114e756e9a7515d4d
  PaletteDark.cs         44356bb6cb85a483cf3f8903e0741211d4d20b07
  MudColor.cs            7557b5b70cd938332793fb8664d5cf9cd44375e4
  ThemeProviderTests.cs  5b83c97b612acacaa107502114e756e9a7515d4d
"""

import json
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "tests" / "fixtures" / "mudblazor-css-vars.json"

# Exact expected lines from ThemeProviderTests.DifferentCultures, palette only.
LIGHT_LINES = """
--mud-palette-black: rgba(39,44,52,1);
--mud-palette-white: rgba(255,255,255,1);
--mud-palette-primary: rgba(89,74,226,1);
--mud-palette-primary-rgb: 89,74,226;
--mud-palette-primary-text: rgba(255,255,255,1);
--mud-palette-primary-darken: rgb(62,44,221);
--mud-palette-primary-lighten: rgb(118,106,231);
--mud-palette-primary-hover: rgba(89,74,226,0.058823529411764705);
--mud-palette-secondary: rgba(255,64,129,1);
--mud-palette-secondary-rgb: 255,64,129;
--mud-palette-secondary-text: rgba(255,255,255,1);
--mud-palette-secondary-darken: rgb(255,31,105);
--mud-palette-secondary-lighten: rgb(255,102,153);
--mud-palette-secondary-hover: rgba(255,64,129,0.058823529411764705);
--mud-palette-tertiary: rgba(30,200,165,1);
--mud-palette-tertiary-rgb: 30,200,165;
--mud-palette-tertiary-text: rgba(255,255,255,1);
--mud-palette-tertiary-darken: rgb(25,169,140);
--mud-palette-tertiary-lighten: rgb(42,223,187);
--mud-palette-tertiary-hover: rgba(30,200,165,0.058823529411764705);
--mud-palette-info: rgba(33,150,243,1);
--mud-palette-info-rgb: 33,150,243;
--mud-palette-info-text: rgba(255,255,255,1);
--mud-palette-info-darken: rgb(12,128,223);
--mud-palette-info-lighten: rgb(71,167,245);
--mud-palette-info-hover: rgba(33,150,243,0.058823529411764705);
--mud-palette-success: rgba(0,200,83,1);
--mud-palette-success-rgb: 0,200,83;
--mud-palette-success-text: rgba(255,255,255,1);
--mud-palette-success-darken: rgb(0,163,68);
--mud-palette-success-lighten: rgb(0,235,98);
--mud-palette-success-hover: rgba(0,200,83,0.058823529411764705);
--mud-palette-warning: rgba(255,152,0,1);
--mud-palette-warning-rgb: 255,152,0;
--mud-palette-warning-text: rgba(255,255,255,1);
--mud-palette-warning-darken: rgb(214,129,0);
--mud-palette-warning-lighten: rgb(255,167,36);
--mud-palette-warning-hover: rgba(255,152,0,0.058823529411764705);
--mud-palette-error: rgba(244,67,54,1);
--mud-palette-error-rgb: 244,67,54;
--mud-palette-error-text: rgba(255,255,255,1);
--mud-palette-error-darken: rgb(242,28,13);
--mud-palette-error-lighten: rgb(246,96,85);
--mud-palette-error-hover: rgba(244,67,54,0.058823529411764705);
--mud-palette-dark: rgba(66,66,66,1);
--mud-palette-dark-rgb: 66,66,66;
--mud-palette-dark-text: rgba(255,255,255,1);
--mud-palette-dark-darken: rgb(46,46,46);
--mud-palette-dark-lighten: rgb(87,87,87);
--mud-palette-dark-hover: rgba(66,66,66,0.058823529411764705);
--mud-palette-text-primary: rgba(66,66,66,1);
--mud-palette-text-primary-rgb: 66,66,66;
--mud-palette-text-secondary: rgba(0,0,0,0.5372549019607843);
--mud-palette-text-secondary-rgb: 0,0,0;
--mud-palette-text-disabled: rgba(0,0,0,0.3764705882352941);
--mud-palette-text-disabled-rgb: 0,0,0;
--mud-palette-action-default: rgba(0,0,0,0.5372549019607843);
--mud-palette-action-default-hover: rgba(0,0,0,0.058823529411764705);
--mud-palette-action-disabled: rgba(0,0,0,0.25882352941176473);
--mud-palette-action-disabled-background: rgba(0,0,0,0.11764705882352941);
--mud-palette-surface: rgba(255,255,255,1);
--mud-palette-surface-rgb: 255,255,255;
--mud-palette-background: rgba(255,255,255,1);
--mud-palette-background-gray: rgba(245,245,245,1);
--mud-palette-drawer-background: rgba(255,255,255,1);
--mud-palette-drawer-text: rgba(66,66,66,1);
--mud-palette-drawer-icon: rgba(97,97,97,1);
--mud-palette-appbar-background: rgba(89,74,226,1);
--mud-palette-appbar-text: rgba(255,255,255,1);
--mud-palette-lines-default: rgba(0,0,0,0.11764705882352941);
--mud-palette-lines-inputs: rgba(189,189,189,1);
--mud-palette-table-lines: rgba(224,224,224,1);
--mud-palette-table-striped: rgba(0,0,0,0.0196078431372549);
--mud-palette-table-hover: rgba(0,0,0,0.0392156862745098);
--mud-palette-divider: rgba(224,224,224,1);
--mud-palette-divider-rgb: 224,224,224;
--mud-palette-divider-light: rgba(0,0,0,0.058823529411764705);
--mud-palette-skeleton: rgba(0,0,0,0.10980392156862745);
--mud-palette-gray-default: #9E9E9E;
--mud-palette-gray-light: #BDBDBD;
--mud-palette-gray-lighter: #E0E0E0;
--mud-palette-gray-dark: #757575;
--mud-palette-gray-darker: #616161;
--mud-palette-overlay-dark: rgba(33,33,33,0.4980392156862745);
--mud-palette-overlay-light: rgba(255,255,255,0.4980392156862745);
--mud-palette-border-opacity: 1;
--mud-ripple-opacity: 0.1;
--mud-ripple-opacity-secondary: 0.2;
"""

# PaletteDark.cs overrides at commit 44356bb6. Everything else is inherited
# from Palette (light).
DARK_OVERRIDES = {
    "black": "#27272f",
    "primary": "#776be7",
    "info": "#3299ff",
    "success": "#0bba83",
    "warning": "#ffa800",
    "error": "#f64e62",
    "dark": "#27272f",
    "text-primary": "rgba(255,255,255,0.70)",
    "text-secondary": "rgba(255,255,255,0.50)",
    "text-disabled": "rgba(255,255,255,0.2)",
    "action-default": "#adadb1",
    "action-disabled": "rgba(255,255,255,0.26)",
    "action-disabled-background": "rgba(255,255,255,0.12)",
    "background": "#32333d",
    "background-gray": "#27272f",
    "surface": "#373740",
    "drawer-background": "#27272f",
    "drawer-text": "rgba(255,255,255,0.50)",
    "drawer-icon": "rgba(255,255,255,0.50)",
    "appbar-background": "#27272f",
    "appbar-text": "rgba(255,255,255,0.70)",
    "lines-default": "rgba(255,255,255,0.12)",
    "lines-inputs": "rgba(255,255,255,0.3)",
    "table-lines": "rgba(255,255,255,0.12)",
    "table-striped": "rgba(255,255,255,0.2)",
    "table-hover": "rgba(255,255,255,0.04)",
    "divider": "rgba(255,255,255,0.12)",
    "divider-light": "rgba(255,255,255,0.06)",
    "skeleton": "rgba(255,255,255,0.11)",
}

DERIVED = ["primary", "secondary", "tertiary", "info", "success", "warning", "error", "dark"]
RGB_KEYS = DERIVED + ["text-primary", "text-secondary", "text-disabled", "surface", "divider"]
HOVER_KEYS = DERIVED + ["action-default"]


def parse_color(s):
    s = s.strip()
    if s.startswith("#"):
        h = s[1:]
        if len(h) == 6:
            return int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), 255
        raise ValueError(s)
    m = re.match(r"rgba?\(([^)]+)\)", s)
    parts = [p.strip() for p in m.group(1).split(",")]
    r, g, b = int(parts[0]), int(parts[1]), int(parts[2])
    if len(parts) == 4:
        a = int(float(parts[3]) * 255)  # C# (byte)(alpha * 255) truncates
    else:
        a = 255
    return r, g, b, a


def rgb_to_hsl(r, g, b):
    r, g, b = r / 255.0, g / 255.0, b / 255.0
    mx, mn = max(r, g, b), min(r, g, b)
    l = (mx + mn) / 2.0
    if mx == mn:
        h = s = 0.0
    else:
        d = mx - mn
        s = d / (2.0 - mx - mn) if l > 0.5 else d / (mx + mn)
        if mx == r:
            h = (g - b) / d + (6.0 if g < b else 0.0)
        elif mx == g:
            h = (b - r) / d + 2.0
        else:
            h = (r - g) / d + 4.0
        h /= 6.0
    # MudColor constructor rounds H to 0 decimals, S/L to 2 decimals.
    # NOTE: C# Math.Round scales by 100 then rounds half-to-even; Python's
    # round(x, 2) uses the exact decimal value, so emulate the C# way.
    return round(h * 360.0), round(s * 100.0) / 100.0, round(l * 100.0) / 100.0


def hue_to_rgb(t1, t2, h):
    if h < 0.0:
        h += 1.0
    if h > 1.0:
        h -= 1.0
    if h < 1.0 / 6.0:
        return t1 + (t2 - t1) * 6.0 * h
    if h < 1.0 / 2.0:
        return t2
    if h < 2.0 / 3.0:
        return t1 + (t2 - t1) * (2.0 / 3.0 - h) * 6.0
    return t1


def hsl_to_rgb(h, s, l):
    if abs(s) < 1e-15:
        g = max(0, min(255, math.ceil(l * 255.0)))
        return g, g, g
    hn = h / 360.0
    t2 = l * (1.0 + s) if l <= 0.5 else l + s - l * s
    t1 = 2.0 * l - t2
    def ch(x):
        v = int(round(hue_to_rgb(t1, t2, x) * 255.0))  # banker's rounding
        return max(0, min(255, v))
    return ch(hn + 1.0 / 3.0), ch(hn), ch(hn - 1.0 / 3.0)


def derive(base, delta):
    r, g, b, _ = parse_color(base)
    h, s, l = rgb_to_hsl(r, g, b)
    l2 = round(max(0.0, min(1.0, l + delta)) * 100.0) / 100.0  # constructor rounds L again
    rr, gg, bb = hsl_to_rgb(h, s, l2)
    return f"rgb({rr},{gg},{bb})"


def rgba(r, g, b, a=255):
    return f"rgba({r},{g},{b},{a / 255.0})"


def normalize(s):
    """Render a base colour the way MudColor.ToString(RGBA) does."""
    r, g, b, a = parse_color(s)
    if a == 255:
        return f"rgba({r},{g},{b},1)"
    return rgba(r, g, b, a)


def build_light():
    d = {}
    for line in LIGHT_LINES.strip().splitlines():
        line = line.strip()
        if not line or not line.startswith("--mud-palette-"):
            continue
        name, value = line[len("--mud-palette-"):].rstrip(";").split(": ", 1)
        d[name] = value
    return d


def verify_derived(d):
    for key in DERIVED:
        base = d[key]
        exp_dark = d[f"{key}-darken"]
        exp_light = d[f"{key}-lighten"]
        got_dark = derive(base, -0.075)
        got_light = derive(base, +0.075)
        if got_dark != exp_dark or got_light != exp_light:
            raise SystemExit(
                f"DERIVATION MISMATCH for {key}: base={base}\n"
                f"  darken  expected {exp_dark}, got {got_dark}\n"
                f"  lighten expected {exp_light}, got {got_light}"
            )
    print("derivation verified against MudBlazor ThemeProviderTests: OK")


def build_dark(light):
    d = dict(light)
    d.update(DARK_OVERRIDES)
    for key in DERIVED:
        d[f"{key}-darken"] = derive(d[key], -0.075)
        d[f"{key}-lighten"] = derive(d[key], +0.075)
    for key in RGB_KEYS:
        r, g, b, _ = parse_color(d[key])
        d[f"{key}-rgb"] = f"{r},{g},{b}"
    for key in HOVER_KEYS:
        r, g, b, _ = parse_color(d[key])
        d[f"{key}-hover"] = rgba(r, g, b, 15)  # 0.06 * 255 truncated = 15
    # Normalize base colour strings to MudColor's RGBA rendering.
    for key in list(d):
        if not key.endswith(("-rgb", "-hover", "-darken", "-lighten")) and key not in (
            "border-opacity", "ripple-opacity", "ripple-opacity-secondary",
        ):
            d[key] = normalize(d[key])
    return d


def main():
    light = build_light()
    verify_derived(light)
    dark = build_dark(light)
    fixture = {
        "provenance": {
            "generated_by": "tools/palette_fixture.py",
            "date": "2026-12-16",
            "mudblazor_palette_commit": "5b83c97b612acacaa107502114e756e9a7515d4d",
            "mudblazor_palettedark_commit": "44356bb6cb85a483cf3f8903e0741211d4d20b07",
            "mudblazor_mudcolor_commit": "7557b5b70cd938332793fb8664d5cf9cd44375e4",
            "light_oracle": "ThemeProviderTests.DifferentCultures expected CSS lines",
            "dark_oracle": "PaletteDark.cs defaults + MudColor.ColorRgbDarken/ColorRgbLighten",
        },
        "light": light,
        "dark": dark,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(fixture, indent=2, sort_keys=True) + "\n")
    print(f"wrote {OUT} ({len(light)} light keys, {len(dark)} dark keys)")


if __name__ == "__main__":
    main()
