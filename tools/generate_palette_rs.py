#!/usr/bin/env python3
"""Generate hard-coded Palette values from tests/fixtures/mudblazor-css-vars.json.

Default mode: print Rust `Self { ... }` blocks for light and dark (as originally
specified).

--write mode: splice fixture values into crates/egui-mud-core/src/theme/palette.rs.
Only `field: <expr>,` lines inside Palette::light() / Palette::dark() whose field
is a Palette field present (and parseable) in the fixture are replaced; shorthand
fields (`primary,`), `let` bindings and all other lines are left untouched. If no
`darken(` / `lighten(` calls remain, the unused import is trimmed.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURE = ROOT / "tests" / "fixtures" / "mudblazor-css-vars.json"
PALETTE_RS = ROOT / "crates" / "egui-mud-core" / "src" / "theme" / "palette.rs"

SKIP_KEYS = ("border-opacity", "ripple-opacity", "ripple-opacity-secondary")


def parse_color(s):
    s = s.strip()
    if s.startswith("#"):
        h = s[1:]
        if len(h) == 6:
            return int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), 255
        raise ValueError(s)
    m = re.match(r"rgba?\(([^)]+)\)", s)
    if not m:
        raise ValueError(s)
    parts = [p.strip() for p in m.group(1).split(",")]
    r, g, b = int(parts[0]), int(parts[1]), int(parts[2])
    a = round(float(parts[3]) * 255) if len(parts) == 4 else 255
    return r, g, b, a


def rust_value(r, g, b, a):
    if a == 255:
        return f"Rgba::rgb({r}, {g}, {b})"
    return f"Rgba::rgba({r}, {g}, {b}, {a})"


def load_mode(mode):
    data = json.load(open(FIXTURE))[mode]
    out = {}
    for key, value in data.items():
        if key.endswith("-rgb") or key in SKIP_KEYS or not isinstance(value, str):
            continue
        try:
            out[key.replace("-", "_")] = parse_color(value)
        except Exception:
            continue
    return out


def emit(mode):
    print(f"// Palette::{mode}() — generated from fixture, do not hand-edit")
    print("Self {")
    for field, rgba in sorted(load_mode(mode).items()):
        print(f"    {field}: {rust_value(*rgba)},")
    print("}")


def splice(text, mode):
    values = load_mode(mode)
    start = text.index(f"pub fn {mode}() -> Self {{")
    end = text.index("\n    }\n", start)
    body = text[start:end]
    out, changed = [], 0
    for line in body.split("\n"):
        m = re.match(r"^(\s+)(\w+): (.*)$", line)
        if m and m.group(2) in values:
            indent, field = m.group(1), m.group(2)
            new = f"{indent}{field}: {rust_value(*values[field])}, // fixture"
            if new != line:
                changed += 1
            out.append(new)
        else:
            out.append(line)
    print(f"{mode}: {changed} field(s) replaced from fixture")
    return text[:start] + "\n".join(out) + text[end:]


def write():
    text = PALETTE_RS.read_text()
    text = splice(text, "light")
    text = splice(text, "dark")
    code_lines = [l for l in text.split("\n") if not l.lstrip().startswith("use ")]
    if "darken(" not in "\n".join(code_lines) and "lighten(" not in "\n".join(code_lines):
        text = text.replace("use super::derive::{darken, lighten, Rgba};",
                            "use super::derive::Rgba;")
    PALETTE_RS.write_text(text)


if __name__ == "__main__":
    if "--write" in sys.argv:
        write()
    else:
        emit("light")
        print()
        emit("dark")
