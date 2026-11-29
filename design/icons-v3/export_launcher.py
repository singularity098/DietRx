#!/usr/bin/env python3
"""Exports concept 01 (Cobalt Dusk) as the DietRx launcher icon.

Writes the layered SVGs to design/brand/icon/ and assets/, and the Android
adaptive-icon layers' source SVGs to a temp dir given as argv[1] (rendered to
PNG by render_launcher.js). Run from anywhere:
    python3 design/icons-v3/export_launcher.py <svg-out-dir>
"""
import sys, pathlib
sys.dont_write_bytecode = True
import importlib.util
_s = importlib.util.spec_from_file_location("icons_v3", pathlib.Path(__file__).resolve().parent / "make_icons.py")
m = importlib.util.module_from_spec(_s); _s.loader.exec_module(m)
carrot3, place, svg, bg_radial, vignette = m.carrot3, m.place, m.svg, m.bg_radial, m.vignette

ROOT = m.OUT.parent.parent
P = m.COBALT

def parts(scale):
    u = "k01"
    d, bg = bg_radial(u, P, cy=46, r=52, o=.5)
    vd, v = vignette(u, .5)
    cd, c = carrot3(u, P)
    return d + vd, bg + v, cd, place(c, 35, scale)

def main():
    out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    brand = ROOT / "design/brand/icon"
    # full icon (as concept 01) and the adaptive layers (carrot smaller: launchers mask the outer ~third)
    bd, bb, cd, cb = parts(.9)
    full = svg(bd + cd, bb + cb)
    (brand / "dietrx-icon.svg").write_text(full)
    (ROOT / "assets/dietrx-icon.svg").write_text(full)
    bd, bb, cd, cb = parts(.64)
    (brand / "dietrx-icon-background.svg").write_text(svg(bd, bb))
    fg = svg(cd, cb)
    (brand / "dietrx-icon-foreground.svg").write_text(fg)
    (out / "foreground.svg").write_text(fg)
    (out / "background.svg").write_text(svg(bd, bb))
    # themed icon: the whole carrot as a flat white silhouette (alpha kept)
    mono = fg.replace("<defs>", '<defs><filter id="w" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" '
                      'values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 1 0"/></filter>', 1)
    mono = mono.replace("</defs>", '</defs><g filter="url(#w)">', 1).replace("</svg>", "</g></svg>")
    (out / "monochrome.svg").write_text(mono)

main()
