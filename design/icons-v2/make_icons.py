#!/usr/bin/env python3
"""Generates the 30 dark-themed DietRx icon concepts (v2): SVGs + gallery HTML.

Run from anywhere:  python3 design/icons-v2/make_icons.py
Every icon is a full-bleed 100x100 square (Android adaptive-icon friendly: the
artwork stays inside the central ~66% safe zone) built around the detailed carrot.
"""
import math, random, pathlib

OUT = pathlib.Path(__file__).resolve().parent

# ---------------------------------------------------------------- palettes
def pal(b, l, rd, bg, glow, acc):
    return dict(b=b, l=l, rd=rd, bg=bg, glow=glow, acc=acc)

ICE    = pal(("#B4E2FF", "#2F6BFF"), ("#6CEBFF", "#17A9E6"), "#0B1F5C", ("#152A52", "#050A16"), "#38D5F5", "#5AB0FF")
NEON   = pal(("#7DF3FF", "#1E7BFF"), ("#7CFFC8", "#14B89A"), "#04122E", ("#0A1630", "#02050D"), "#2FF3FF", "#2FF3FF")
EMBER  = pal(("#FFC27A", "#F26A1B"), ("#7BE88F", "#1F9E5A"), "#6A2306", ("#2A1A14", "#0A0605"), "#FF8A3D", "#FF9F5A")
VIOLET = pal(("#E2B8FF", "#7A4DFF"), ("#7CF5D6", "#18B7A0"), "#2A0F66", ("#21124A", "#07030F"), "#B07CFF", "#B98CFF")
MINT   = pal(("#B8FFD9", "#10B981"), ("#E6FF9E", "#6FCB3B"), "#033D2B", ("#0C2B26", "#030B0A"), "#34F0B0", "#3EE8B3")
GOLD   = pal(("#FFE9A8", "#D79A1F"), ("#FFF3C4", "#C9A24A"), "#4A3306", ("#221C10", "#070604"), "#F5C451", "#E8B64A")
MONO   = pal(("#FFFFFF", "#9BA6BC"), ("#E6ECF7", "#7E8BA6"), "#1B2230", ("#161A22", "#050608"), "#C9D4EA", "#C9D4EA")
ROSE   = pal(("#FFC4D6", "#F0447C"), ("#9CF7E0", "#22B5A0"), "#5A0F30", ("#2C1020", "#0A0408"), "#FF6FA0", "#FF7FAA")

# ---------------------------------------------------------------- helpers
def lg(i, c0, c1, x1=0, y1=0, x2=1, y2=1, units=None):
    u = f' gradientUnits="{units}"' if units else ""
    return (f'<linearGradient id="{i}"{u} x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">'
            f'<stop offset="0" stop-color="{c0}"/><stop offset="1" stop-color="{c1}"/></linearGradient>')

def rg(i, c0, c1, cx=.5, cy=.5, r=.5, o0=1, o1=0):
    return (f'<radialGradient id="{i}" cx="{cx}" cy="{cy}" r="{r}">'
            f'<stop offset="0" stop-color="{c0}" stop-opacity="{o0}"/>'
            f'<stop offset="1" stop-color="{c1}" stop-opacity="{o1}"/></radialGradient>')

def glow_filter(i, s=2.2):
    return (f'<filter id="{i}" x="-40%" y="-40%" width="180%" height="180%">'
            f'<feGaussianBlur stdDeviation="{s}" result="b"/>'
            f'<feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>')

def blur_filter(i, s=10):
    return (f'<filter id="{i}" x="-50%" y="-50%" width="200%" height="200%">'
            f'<feGaussianBlur stdDeviation="{s}"/></filter>')

def place(inner, rot=35, scale=.8, cx=50, cy=50, pivot=(50, 47)):
    return (f'<g transform="translate({cx} {cy}) rotate({rot}) scale({scale}) '
            f'translate({-pivot[0]} {-pivot[1]})">{inner}</g>')

def f2(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")

# ---------------------------------------------------------------- the carrot
BODY  = "M37 40C37 35 42 32 50 32C58 32 63 35 63 40C61 62 56 78 50 91C44 78 39 62 37 40Z"
RIGHT = "M50 32C58 32 63 35 63 40C61 62 56 78 50 91Z"

def leaf_path(n, w):
    return (f"M0 0C{f2(w)} {f2(-n*.25)} {f2(w)} {f2(-n*.75)} 0 {f2(-n)}"
            f"C{f2(-w)} {f2(-n*.75)} {f2(-w)} {f2(-n*.25)} 0 0Z")

def frond(ang, n, w, fill, base=(50, 35), vein="#000", vop=.28, hi=True, hop=.22,
          stroke=None, sw=1, op=1, filt=None):
    s = f' stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"' if stroke else ""
    fl = f' filter="url(#{filt})"' if filt else ""
    out = f'<g transform="translate({base[0]} {base[1]}) rotate({ang})"{fl}>'
    out += f'<path d="{leaf_path(n, w)}" fill="{fill}" opacity="{op}"{s}/>'
    if hi:
        out += (f'<path d="M0 0C{f2(w)} {f2(-n*.25)} {f2(w)} {f2(-n*.75)} 0 {f2(-n)}Z" '
                f'fill="#fff" opacity="{hop}"/>')
    if vein:
        out += f'<path d="M0 -1.5L0 {f2(-n*.86)}" stroke="{vein}" stroke-opacity="{vop}" stroke-width=".7" stroke-linecap="round" fill="none"/>'
        for t in (.3, .5, .7):
            y0, y1 = -n * t, -n * (t + .1)
            out += (f'<path d="M0 {f2(y0)}L{f2(w*.55)} {f2(y1)}M0 {f2(y0)}L{f2(-w*.55)} {f2(y1)}" '
                    f'stroke="{vein}" stroke-opacity="{vop*.8}" stroke-width=".5" stroke-linecap="round" fill="none"/>')
    return out + "</g>"

RIDGES = [(46, -1), (55, 1), (64, -1), (73, 1)]

def carrot(u, P, mode="solid", fronds=5, glow=None, ridges=True):
    """Upright carrot (tip down), local box ~ x 25..75, y 3..91. Returns (defs, markup)."""
    defs = (lg(f"{u}cb", P["b"][0], P["b"][1], .1, 0, .6, 1) +
            lg(f"{u}cl", P["l"][0], P["l"][1], 0, 0, 0, 1) +
            f'<clipPath id="{u}cc"><path d="{BODY}"/></clipPath>')
    back = [(-58, 18, 3.6), (58, 18, 3.6)]
    mid = [(-34, 25, 4.2), (34, 25, 4.2)]
    front = [(-12, 29, 4.6), (12, 29, 4.6), (0, 33, 5.2)]
    if fronds == 3:
        back, mid, front = [], [(-30, 27, 4.4), (30, 27, 4.4)], [(0, 33, 5.2)]
    elif fronds == 7:
        back = [(-70, 15, 3.2), (70, 15, 3.2), (-52, 22, 3.6), (52, 22, 3.6)]
    m = []
    gf = f"{u}gl"
    if mode in ("neon", "glass"):
        c = P["glow"]
        if mode == "neon":
            defs += glow_filter(gf, 1.6)
        fl = f' filter="url(#{gf})"' if mode == "neon" else ""
        gb = f"{u}ns"
        defs += lg(gb, P["b"][0], P["b"][1], 0, 0, 0, 1)
        m.append(f"<g{fl}>")
        for a, n, w in back + mid + front:
            fill = "none" if mode == "neon" else P["l"][0]
            op = ' fill-opacity=".14"' if mode == "glass" else ""
            m.append(f'<g transform="translate(50 35) rotate({a})"><path d="{leaf_path(n, w)}" fill="{fill}"{op} '
                     f'stroke="{P["l"][0]}" stroke-width="1.1" stroke-linejoin="round"/>'
                     f'<path d="M0 -2L0 {f2(-n*.85)}" stroke="{P["l"][0]}" stroke-opacity=".6" stroke-width=".6" stroke-linecap="round"/></g>')
        bf = "#ffffff" if mode == "glass" else P["b"][1]
        bo = ".10" if mode == "glass" else ".16"
        m.append(f'<path d="{BODY}" fill="{bf}" fill-opacity="{bo}" stroke="url(#{gb})" stroke-width="1.6" stroke-linejoin="round"/>')
        if ridges:
            for i, (y, s) in enumerate(RIDGES):
                hw = 13 * ((91 - y) / 51) ** .9
                x0 = 50 + s * (hw - 3)
                x1 = x0 - s * (7 - i * .9)
                m.append(f'<path d="M{f2(x0)} {y}L{f2(x1)} {y+2.2}" stroke="{P["b"][0]}" stroke-width="1.5" stroke-linecap="round"/>')
        if mode == "glass":
            m.append(f'<path d="M41.5 43C42.5 58 46 72 49.2 83" stroke="#fff" stroke-opacity=".55" stroke-width="1.6" stroke-linecap="round" fill="none"/>')
        m.append(f'<ellipse cx="50" cy="34.5" rx="11" ry="3.4" fill="none" stroke="{P["l"][0]}" stroke-width="1"/>')
        m.append("</g>")
        return defs, "".join(m)

    flat = mode == "flat"
    facet = mode == "facet"
    lf = P["l"][0] if flat else f"url(#{u}cl)"
    vein = P["rd"] if not flat else P["rd"]
    for a, n, w in back:
        m.append(frond(a, n, w, P["l"][1] if not flat else P["l"][1], vein=vein, vop=.3, hop=0, op=.8))
    for a, n, w in mid:
        m.append(frond(a, n, w, lf, vein=vein, hi=not flat, hop=.18))
    for a, n, w in front:
        m.append(frond(a, n, w, lf, vein=vein, hi=not flat, hop=.25))
    bfill = P["b"][0] if flat else f"url(#{u}cb)"
    m.append(f'<path d="{BODY}" fill="{bfill}" stroke="{bfill}" stroke-width=".6" stroke-linejoin="round"/>')
    if not flat:
        m.append(f'<g clip-path="url(#{u}cc)">')
        if facet:
            m.append('<path d="M50 32L63 40L50 91Z" fill="#000" opacity=".26"/>'
                     '<path d="M50 32L37 40L45 72Z" fill="#fff" opacity=".2"/>'
                     '<path d="M50 32L45 72L50 91Z" fill="#fff" opacity=".06"/>'
                     '<path d="M50 32L63 40L56 60Z" fill="#000" opacity=".1"/>'
                     '<path d="M37 40L45 72L40 58Z" fill="#fff" opacity=".1"/>')
        else:
            m.append(f'<path d="{RIGHT}" fill="#000" opacity=".2"/>')
            m.append(f'<path d="M41.5 43C42.5 58 46 72 49.2 83" stroke="#fff" stroke-opacity=".38" stroke-width="1.8" stroke-linecap="round" fill="none"/>')
        m.append("</g>")
    if ridges:
        for i, (y, s) in enumerate(RIDGES):
            hw = 13 * ((91 - y) / 51) ** .9
            x0 = 50 + s * (hw - 3)
            x1 = x0 - s * (7.5 - i * 1.0)
            m.append(f'<path d="M{f2(x0)} {y}L{f2(x1)} {y+2.6}" stroke="{P["rd"]}" stroke-opacity=".85" stroke-width="2.3" stroke-linecap="round"/>')
    cap = P["l"][1] if not flat else P["l"][1]
    m.append(f'<ellipse cx="50" cy="34.3" rx="11.6" ry="3.6" fill="{cap}"/>'
             f'<ellipse cx="50" cy="34" rx="8.5" ry="2" fill="{P["rd"]}" opacity=".45"/>')
    return defs, "".join(m)

# ---------------------------------------------------------------- backgrounds
def bg_linear(u, P, a=(0, 0, 1, 1)):
    return lg(f"{u}bg", P["bg"][0], P["bg"][1], *a), f'<rect width="100" height="100" fill="url(#{u}bg)"/>'

def bg_radial(u, P, c0=None, cx=50, cy=48, r=58, o=.55):
    c0 = c0 or P["glow"]
    d = lg(f"{u}bg", P["bg"][0], P["bg"][1], 0, 0, 1, 1) + rg(f"{u}gl", c0, c0, .5, .5, .5, o, 0)
    return d, (f'<rect width="100" height="100" fill="url(#{u}bg)"/>'
               f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{u}gl)"/>')

def grid(color, op=.13, step=10):
    s = "".join(f'<path d="M{i} 0V100M0 {i}H100"/>' for i in range(step, 100, step))
    return f'<g stroke="{color}" stroke-opacity="{op}" stroke-width=".35" fill="none">{s}</g>'

def rings(cx, cy, color, rs, op=.2, w=.5):
    return "".join(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="{color}" stroke-opacity="{op*(1-i*.11):.3f}" stroke-width="{w}"/>'
                   for i, r in enumerate(rs))

def rays(cx, cy, color, n=24, op=.09):
    out = []
    for i in range(0, n, 2):
        a0, a1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        out.append(f'M{cx} {cy}L{f2(cx+140*math.cos(a0))} {f2(cy+140*math.sin(a0))}L{f2(cx+140*math.cos(a1))} {f2(cy+140*math.sin(a1))}Z')
    return f'<path d="{"".join(out)}" fill="{color}" fill-opacity="{op}"/>'

def topo(cx, cy, color, n=9, op=.22):
    out = []
    for k in range(n):
        r0 = 8 + k * 7.5
        pts = []
        for j in range(0, 361, 6):
            t = math.radians(j)
            r = r0 * (1 + .09 * math.sin(3 * t + k * .4) + .05 * math.sin(5 * t - k * .3))
            pts.append((cx + r * math.cos(t), cy + r * .86 * math.sin(t)))
        out.append("M" + "L".join(f"{f2(x)} {f2(y)}" for x, y in pts) + "Z")
    return f'<path d="{"".join(out)}" fill="none" stroke="{color}" stroke-opacity="{op}" stroke-width=".45"/>'

def hexdots(color, op=.28, r=.9, step=7):
    out = []
    y, row = 0, 0
    while y < 104:
        x = -(step / 2 if row % 2 else 0)
        while x < 104:
            out.append(f'<circle cx="{f2(x)}" cy="{f2(y)}" r="{r}"/>')
            x += step
        y += step * .866
        row += 1
    return f'<g fill="{color}" fill-opacity="{op}">{"".join(out)}</g>'

def stripes(color, op=.07, step=7):
    s = "".join(f'<path d="M{i-110} 110L{i} 0"/>' for i in range(0, 220, step))
    return f'<g stroke="{color}" stroke-opacity="{op}" stroke-width="2.2">{s}</g>'

def stars(color, n=46, seed=3):
    rnd = random.Random(seed)
    out = "".join(f'<circle cx="{f2(rnd.uniform(2,98))}" cy="{f2(rnd.uniform(2,98))}" r="{f2(rnd.choice([.3,.4,.5,.8,1.1]))}" fill-opacity="{f2(rnd.uniform(.2,.8))}"/>' for _ in range(n))
    return f'<g fill="{color}">{out}</g>'

def halftone(cx, cy, color, step=5):
    out = []
    for i in range(0, 21):
        for j in range(0, 21):
            x, y = i * step, j * step
            d = math.hypot(x - cx, y - cy) / 90
            r = max(0, 1.9 * (1 - d))
            if r > .15:
                out.append(f'<circle cx="{x}" cy="{y}" r="{f2(r)}"/>')
    return f'<g fill="{color}" fill-opacity=".5">{"".join(out)}</g>'

def vignette(u, strength=.55):
    return (f'<radialGradient id="{u}vg" cx=".5" cy=".5" r=".75"><stop offset=".55" stop-color="#000" stop-opacity="0"/>'
            f'<stop offset="1" stop-color="#000" stop-opacity="{strength}"/></radialGradient>',
            f'<rect width="100" height="100" fill="url(#{u}vg)"/>')

def tiny_leaf(x, y, rot, n, w, fill, op=1):
    return frond(rot, n, w, fill, base=(x, y), vein="#000", vop=.25, hop=.2, op=op)

# ---------------------------------------------------------------- icons
ICONS = []
def icon(name, blurb):
    def deco(fn):
        ICONS.append((name, blurb, fn))
        return fn
    return deco

def U(n):
    return f"i{n:02d}"

@icon("Midnight", "Your carrot, refined: richer shading, veined fronds, deeper midnight tile.")
def i1():
    u = U(1); P = ICE
    d, bg = bg_linear(u, P, (0, 0, .8, 1))
    gd, g = rg(f"{u}h", P["glow"], P["glow"], .5, .5, .5, .35, 0), ""
    cd, c = carrot(u, P)
    return d + gd + cd, bg + f'<circle cx="50" cy="50" r="42" fill="url(#{u}h)"/>' + place(c, 35, .82)

@icon("Halo", "Soft cyan halo and a hairline ring behind a lifted carrot.")
def i2():
    u = U(2); P = ICE
    d, bg = bg_radial(u, P, cy=46, r=48, o=.7)
    cd, c = carrot(u, P)
    ring = f'<circle cx="50" cy="50" r="35" fill="none" stroke="{P["glow"]}" stroke-opacity=".45" stroke-width=".7"/><circle cx="50" cy="50" r="40" fill="none" stroke="{P["glow"]}" stroke-opacity=".18" stroke-width=".5"/>'
    return d + cd, bg + ring + place(c, 35, .72)

@icon("Blueprint", "Neon line-art carrot on an engineering grid with registration ticks.")
def i3():
    u = U(3); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P, "neon")
    ticks = f'<g stroke="{P["glow"]}" stroke-opacity=".6" stroke-width=".8" stroke-linecap="round"><path d="M14 20H22M20 14V22M86 80H78M80 86V78"/></g>'
    return d + cd, bg + grid(P["glow"]) + ticks + place(c, 35, .8)

@icon("Orbit", "Concentric orbits with nutrient dots circling the carrot.")
def i4():
    u = U(4); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    dots = ""
    for r, a, col, s in [(26, -50, P["glow"], 2.2), (36, 40, P["acc"], 1.8), (31, 170, "#fff", 1.2), (41, 118, P["glow"], 1.4)]:
        x, y = 50 + r * math.cos(math.radians(a)), 50 + r * math.sin(math.radians(a))
        dots += f'<circle cx="{f2(x)}" cy="{f2(y)}" r="{s}" fill="{col}"/>'
    return d + cd, bg + rings(50, 50, P["glow"], [20, 27, 34, 41, 48], .32) + dots + place(c, 35, .6)

@icon("Sunburst", "Radiating rays from the carrot's crown, flat two-tone carrot.")
def i5():
    u = U(5); P = ICE
    d, bg = bg_linear(u, P, (0, 0, 0, 1))
    cd, c = carrot(u, P, "flat", ridges=True)
    return d + cd, bg + rays(58, 36, P["acc"], 28, .11) + place(c, 35, .8)

@icon("Contour", "Topographic contour lines — terrain of ingredients — under a solid carrot.")
def i6():
    u = U(6); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    return d + cd, bg + topo(56, 40, P["acc"], 9, .3) + place(c, 35, .78)

@icon("Hex Lab", "Hex-dot lattice and a faceted, low-poly carrot.")
def i7():
    u = U(7); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P, "facet")
    vd, v = vignette(u, .6)
    return d + cd + vd, bg + hexdots(P["glow"], .3) + v + place(c, 35, .8)

@icon("Aurora", "Blurred aurora blobs behind a frosted-glass carrot.")
def i8():
    u = U(8); P = VIOLET
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, ICE, "glass")
    d += blur_filter(f"{u}bl", 9)
    blobs = (f'<g filter="url(#{u}bl)"><circle cx="30" cy="70" r="24" fill="#2DE0C8" fill-opacity=".55"/>'
             f'<circle cx="72" cy="34" r="26" fill="#7A4DFF" fill-opacity=".7"/>'
             f'<circle cx="62" cy="76" r="16" fill="#3C8CFF" fill-opacity=".55"/></g>')
    return d + cd, bg + blobs + place(c, 35, .8)

@icon("Circuit", "PCB traces and solder nodes feeding a neon carrot — the engine under the app.")
def i9():
    u = U(9); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P, "neon")
    paths = ["M0 28H18L26 36V46", "M0 62H12L20 70H30", "M100 34H84L76 42V52", "M100 70H88L80 78V88", "M26 0V12L34 20", "M70 100V90L62 82"]
    tr = "".join(f'<path d="{p}"/>' for p in paths)
    nodes = "".join(f'<circle cx="{x}" cy="{y}" r="1.7"/>' for x, y in [(26, 46), (30, 70), (76, 52), (80, 88), (34, 20), (62, 82)])
    return d + cd, bg + (f'<g stroke="{P["glow"]}" stroke-opacity=".4" stroke-width=".8" fill="none" stroke-linejoin="round">{tr}</g>'
                         f'<g fill="none" stroke="{P["glow"]}" stroke-opacity=".7" stroke-width=".8">{nodes}</g>') + place(c, 35, .72)

@icon("Ember", "The classic orange carrot, but at midnight — warm glow on charcoal.")
def i10():
    u = U(10); P = EMBER
    d, bg = bg_radial(u, P, "#FF7A2A", 50, 54, 52, .5)
    cd, c = carrot(u, P)
    return d + cd, bg + stars("#FFB070", 30, 7) + place(c, 35, .82)

@icon("Violet Hour", "Violet gradient carrot with mint fronds and a faint starfield.")
def i11():
    u = U(11); P = VIOLET
    d, bg = bg_radial(u, P, "#8A5CFF", 50, 52, 50, .5)
    cd, c = carrot(u, P)
    return d + cd, bg + stars("#D9C4FF", 40, 11) + place(c, 35, .82)

@icon("Mint Frost", "Cool green-teal carrot on deep forest black — fresh and calm.")
def i12():
    u = U(12); P = MINT
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    return d + cd, bg + rings(50, 50, P["glow"], [22, 32, 42, 52], .22) + place(c, 35, .82)

@icon("Gilded", "Black and gold with a fine double ring — premium and quiet.")
def i13():
    u = U(13); P = GOLD
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    ring = (f'<circle cx="50" cy="50" r="40" fill="none" stroke="{P["glow"]}" stroke-opacity=".7" stroke-width=".7"/>'
            f'<circle cx="50" cy="50" r="37" fill="none" stroke="{P["glow"]}" stroke-opacity=".3" stroke-width=".4"/>')
    return d + cd, bg + ring + place(c, 35, .7)

@icon("Graphite", "Monochrome — silver carrot on graphite; the stealth option.")
def i14():
    u = U(14); P = MONO
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    return d + cd, bg + stripes("#fff", .045) + place(c, 35, .82)

@icon("Slice", "A carrot cross-section coin — growth rings, radial fibres — with a frond sprig.")
def i15():
    u = U(15); P = ICE
    d, bg = bg_linear(u, P)
    d += lg(f"{u}s", P["b"][0], P["b"][1], .1, 0, .7, 1) + lg(f"{u}l", P["l"][0], P["l"][1], 0, 0, 0, 1)
    cx, cy, r = 50, 62, 26
    rad = "".join(f'<path d="M{f2(cx+9*math.cos(math.radians(a)))} {f2(cy+9*math.sin(math.radians(a)))}L{f2(cx+19.5*math.cos(math.radians(a)))} {f2(cy+19.5*math.sin(math.radians(a)))}"/>' for a in range(0, 360, 45))
    coin = (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{u}s)"/>'
            f'<circle cx="{cx}" cy="{cy}" r="{r-3}" fill="{P["rd"]}" fill-opacity=".28"/>'
            f'<circle cx="{cx}" cy="{cy}" r="{r-4}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width=".6"/>'
            f'<g stroke="#fff" stroke-opacity=".4" stroke-width=".9" stroke-linecap="round">{rad}</g>'
            f'<circle cx="{cx}" cy="{cy}" r="8" fill="{P["b"][0]}"/><circle cx="{cx}" cy="{cy}" r="5" fill="#fff" fill-opacity=".5"/>')
    sprig = "".join(frond(a, n, w, f"url(#{u}l)", base=(50, 38)) for a, n, w in [(-50, 17, 3.2), (50, 17, 3.2), (-24, 23, 4), (24, 23, 4), (0, 26, 4.4)])
    return d, bg + sprig.replace('translate(50 38)','translate(50 40)') + coin

@icon("Pulse", "A heartbeat line threading behind the carrot — health, tracked.")
def i16():
    u = U(16); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, ICE)
    d += glow_filter(f"{u}g", 1.6) + lg(f"{u}p", "#2FF3FF", "#5A8CFF", 0, 0, 1, 0)
    line = (f'<path d="M4 62H28L35 46L44 78L54 40L62 62H96" fill="none" stroke="url(#{u}p)" stroke-width="2" '
            f'stroke-linecap="round" stroke-linejoin="round" filter="url(#{u}g)"/>')
    return d + cd, bg + grid(P["glow"], .08) + line + place(c, 35, .6, 50, 44)

@icon("Rx", "The ℞ glyph with a carrot as its tail — name and mission in one mark.")
def i17():
    u = U(17); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, ICE)
    d += glow_filter(f"{u}g", 1.4) + lg(f"{u}r", "#7DF3FF", "#3C8CFF", 0, 0, 0, 1)
    r = (f'<path d="M30 80V22H52C64 22 70 30 70 40C70 50 64 57 52 57H38" fill="none" stroke="url(#{u}r)" '
         f'stroke-width="7" stroke-linecap="round" stroke-linejoin="round" filter="url(#{u}g)"/>')
    return d + cd, bg + r + place(c, -35, .5, 61, 68)

@icon("Shield", "Carrot inside a shield — it guards you from trigger foods.")
def i18():
    u = U(18); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    d += lg(f"{u}sh", "#1B3D86", "#08122C", 0, 0, 0, 1) + lg(f"{u}se", "#8ACDFF", "#2F6BFF", 0, 0, 1, 1)
    sh = (f'<path d="M50 12L82 24V50C82 70 68 83 50 90C32 83 18 70 18 50V24Z" fill="url(#{u}sh)" stroke="url(#{u}se)" stroke-width="2" stroke-linejoin="round"/>'
          f'<path d="M50 18L76 27.5V50C76 66 65 77 50 83C35 77 24 66 24 50V27.5Z" fill="none" stroke="#fff" stroke-opacity=".12" stroke-width=".8"/>')
    return d + cd, bg + sh + place(c, 35, .52, 50, 52)

@icon("Capsule", "A pill with a sprouting seedling at the seam — plant-based Rx.")
def i19():
    u = U(19); P = ICE
    d, bg = bg_linear(u, P)
    d += lg(f"{u}cp", P["b"][0], P["b"][1], 0, 0, 0, 1) + lg(f"{u}cd", "#1C3566", "#0A1530", 0, 0, 0, 1) + lg(f"{u}l", P["l"][0], P["l"][1], 0, 0, 0, 1)
    d += f'<clipPath id="{u}k"><rect x="16" y="41" width="68" height="26" rx="13"/></clipPath>'
    cap = (f'<g transform="rotate(-38 50 54)"><rect x="16" y="41" width="68" height="26" rx="13" fill="url(#{u}cd)"/>'
           f'<g clip-path="url(#{u}k)"><rect x="16" y="41" width="36" height="26" fill="url(#{u}cp)"/>'
           f'<rect x="16" y="43" width="68" height="3" fill="#fff" fill-opacity=".28"/>'
           f'<path d="M24 52H33M28 58H38" stroke="{P["rd"]}" stroke-width="2.4" stroke-linecap="round" opacity=".85"/></g>'
           f'<rect x="16" y="41" width="68" height="26" rx="13" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width=".8"/>'
           f'<path d="M52 41V67" stroke="#000" stroke-opacity=".3" stroke-width="1"/></g>')
    sprig = "".join(frond(a, n, w, f"url(#{u}l)", base=(48, 42)) for a, n, w in [(-42, 13, 3), (42, 13, 3), (0, 18, 3.6)])
    return d, bg + cap + sprig

@icon("Plate", "A place setting from above; the carrot lies across the plate.")
def i20():
    u = U(20); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    d += lg(f"{u}pl", "#1F3C78", "#0B1632", 0, 0, 1, 1)
    plate = (f'<circle cx="50" cy="50" r="38" fill="url(#{u}pl)" stroke="{P["acc"]}" stroke-opacity=".7" stroke-width="1.4"/>'
             f'<circle cx="50" cy="50" r="30" fill="none" stroke="#fff" stroke-opacity=".14" stroke-width=".8"/>'
             f'<circle cx="50" cy="50" r="24" fill="#000" fill-opacity=".2"/>')
    return d + cd, bg + plate + place(c, 58, .62)

@icon("Crossed", "Two carrots crossed like a coat of arms — ice and cyan.")
def i21():
    u = U(21); P = ICE
    d, bg = bg_linear(u, P)
    c1d, c1 = carrot(u + "a", ICE)
    c2d, c2 = carrot(u + "b", NEON)
    return d + c1d + c2d, bg + rings(50, 50, P["acc"], [30, 40], .2) + place(c2, -38, .66, 50, 50) + place(c1, 38, .66, 50, 50)

@icon("Approved", "Carrot with a check badge — a safe meal.")
def i22():
    u = U(22); P = ICE
    d, bg = bg_radial(u, P, cy=44, r=50, o=.4)
    cd, c = carrot(u, P)
    d += lg(f"{u}ok", "#7CF5C8", "#12B886", 0, 0, 1, 1)
    badge = (f'<circle cx="70" cy="70" r="14.5" fill="#06101F"/><circle cx="70" cy="70" r="12.5" fill="url(#{u}ok)"/>'
             f'<path d="M63.5 70.5L68.3 75L77 65.5" fill="none" stroke="#04281E" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>')
    return d + cd, bg + place(c, 35, .74, 46, 46) + badge

@icon("Scan", "Scanner brackets and a laser line — for reading a menu in one tap.")
def i23():
    u = U(23); P = NEON
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, ICE)
    d += glow_filter(f"{u}g", 1.6) + lg(f"{u}ln", "#2FF3FF00", "#2FF3FF", 0, 0, .5, 0)
    d += f'<linearGradient id="{u}lz" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#2FF3FF" stop-opacity="0"/><stop offset=".5" stop-color="#2FF3FF"/><stop offset="1" stop-color="#2FF3FF" stop-opacity="0"/></linearGradient>'
    br = (f'<g fill="none" stroke="{P["glow"]}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" filter="url(#{u}g)">'
          f'<path d="M16 30V20Q16 16 20 16H30M70 16H80Q84 16 84 20V30M84 70V80Q84 84 80 84H70M30 84H20Q16 84 16 80V70"/></g>')
    scan = f'<rect x="12" y="49" width="76" height="2.2" rx="1" fill="url(#{u}lz)" filter="url(#{u}g)"/>'
    return d + cd, bg + grid(P["glow"], .06) + place(c, 35, .56) + br + scan

@icon("Medallion", "Watch-dial medallion: minute ticks around a carrot — Evolve-style bezel.")
def i24():
    u = U(24); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P)
    d += lg(f"{u}bz", "#9ED8FF", "#2F6BFF", 0, 0, 1, 1) + lg(f"{u}dk", "#16284F", "#060C1C", 0, 0, 1, 1)
    ticks = ""
    for i in range(60):
        a = math.radians(i * 6)
        r0, r1 = (35, 38.5) if i % 5 == 0 else (36.5, 38.5)
        ticks += f'<path d="M{f2(50+r0*math.cos(a))} {f2(50+r0*math.sin(a))}L{f2(50+r1*math.cos(a))} {f2(50+r1*math.sin(a))}" stroke-width="{1.1 if i%5==0 else .6}"/>'
    med = (f'<circle cx="50" cy="50" r="42" fill="none" stroke="url(#{u}bz)" stroke-width="1.6"/>'
           f'<circle cx="50" cy="50" r="40.5" fill="url(#{u}dk)"/>'
           f'<g stroke="{P["acc"]}" stroke-opacity=".8" stroke-linecap="round">{ticks}</g>')
    return d + cd, bg + med + place(c, 35, .56)

@icon("Upright", "Carrot standing tall under a spotlight — a bold, simple silhouette.")
def i25():
    u = U(25); P = ICE
    d, bg = bg_linear(u, P, (0, 0, 0, 1))
    cd, c = carrot(u, P, fronds=7)
    d += rg(f"{u}sp", "#9ED8FF", "#9ED8FF", .5, 0, .6, .5, 0)
    beam = f'<path d="M36 0H64L88 100H12Z" fill="url(#{u}sp)" opacity=".5"/>'
    floor = f'<ellipse cx="50" cy="86" rx="22" ry="3.4" fill="{P["glow"]}" fill-opacity=".35"/>'
    return d + cd, bg + beam + floor + place(c, 0, .86, 50, 48)

@icon("Mirror", "Carrot on a glossy horizon with a faded reflection.")
def i26():
    u = U(26); P = NEON
    d, bg = bg_linear(u, P, (0, 0, 0, 1))
    cd, c = carrot(u, ICE)
    d += f'<linearGradient id="{u}fd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".5"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
    d += f'<mask id="{u}mk"><rect x="0" y="64" width="100" height="36" fill="url(#{u}fd)"/></mask>'
    d += lg(f"{u}hz", "#2FF3FF00", "#2FF3FF", 0, 0, 1, 0)
    d += f'<linearGradient id="{u}hl" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#2FF3FF" stop-opacity="0"/><stop offset=".5" stop-color="#2FF3FF"/><stop offset="1" stop-color="#2FF3FF" stop-opacity="0"/></linearGradient>'
    main = place(c, 20, .74, 50, 34)
    refl = f'<g mask="url(#{u}mk)"><g transform="translate(0 128) scale(1 -1)">{main}</g></g>'
    return d + cd, bg + main + refl + f'<rect x="10" y="63.5" width="80" height="1.2" fill="url(#{u}hl)"/>'

@icon("Duo", "Split-tone tile cut on the diagonal; the carrot straddles the seam.")
def i27():
    u = U(27); P = ICE
    d = lg(f"{u}a", "#16316E", "#0B1A3E", 0, 0, 1, 1) + lg(f"{u}b", "#0A0F22", "#04060F", 0, 0, 1, 1) + lg(f"{u}s", "#2FF3FF00", "#2FF3FF", 0, 0, 1, 1)
    cd, c = carrot(u, P)
    bg = (f'<rect width="100" height="100" fill="url(#{u}b)"/><path d="M0 0H100L0 100Z" fill="url(#{u}a)"/>'
          f'<path d="M100 0L0 100" stroke="{P["glow"]}" stroke-opacity=".7" stroke-width=".8"/>'
          f'<path d="M100 8L8 100" stroke="{P["glow"]}" stroke-opacity=".25" stroke-width=".5"/>')
    return d + cd, bg + place(c, 35, .82)

@icon("Laurel", "A leaf wreath around the carrot — a seal of approval.")
def i28():
    u = U(28); P = MINT
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, ICE)
    d += lg(f"{u}lf", "#8CFFD0", "#0FA882", 0, 0, 0, 1)
    wr = ""
    for side in (1, -1):
        for i in range(8):
            phi = 105 + i * 20
            ang = (phi + 180 + (18 if i % 2 else -2)) % 360
            x = 50 + side * 33 * math.cos(math.radians(phi))
            y = 52 + 33 * math.sin(math.radians(phi))
            a = ang if side == 1 else -ang
            wr += frond(a, 11, 3.2, f"url(#{u}lf)", base=(f2(x), f2(y)), vein=P["rd"], vop=.35)
    return d + cd, bg + rings(50, 52, P["glow"], [22], .25) + wr + place(c, 35, .5, 50, 52)

@icon("Bowl", "Carrot poking out of a meal bowl — straight to the point.")
def i29():
    u = U(29); P = ICE
    d, bg = bg_radial(u, P, cy=40, r=45, o=.4)
    cd, c = carrot(u, P, fronds=7)
    d += lg(f"{u}bw", "#2C55B8", "#0A1A48", 0, 0, 0, 1) + lg(f"{u}br", "#9ED8FF", "#3C7CFF", 0, 0, 1, 0)
    bowl = (f'<path d="M14 58H86C86 76 71 88 50 88C29 88 14 76 14 58Z" fill="url(#{u}bw)"/>'
            f'<path d="M20 64C24 74 34 82 50 83" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width="1.6" stroke-linecap="round"/>'
            f'<ellipse cx="50" cy="58" rx="36" ry="5" fill="#0A1A48" stroke="url(#{u}br)" stroke-width="1.6"/>'
            f'<rect x="38" y="87" width="24" height="3" rx="1.5" fill="{P["acc"]}" fill-opacity=".5"/>')
    return d + cd, bg + place(c, 14, .9, 50, 40) + bowl

@icon("Halftone", "Retro halftone dots fading across the tile; flat carrot with an offset shadow.")
def i30():
    u = U(30); P = ICE
    d, bg = bg_linear(u, P)
    cd, c = carrot(u, P, "flat")
    sh = f'<g opacity=".28" style="filter:none" fill="#000">{place(c, 35, .8, 54, 54)}</g>'
    return d + cd, bg + halftone(88, 88, P["acc"]) + sh + place(c, 35, .8)

# ---------------------------------------------------------------- output
def svg(defs, body, size=1024):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="{size}" height="{size}">'
            f'<defs>{defs}</defs>{body}</svg>')

def slug(n):
    return n.lower().replace(" ", "-")

def build():
    cards, files = [], []
    for k, (name, blurb, fn) in enumerate(ICONS, 1):
        defs, body = fn()
        s = svg(defs, body)
        fname = f"{k:02d}-{slug(name)}.svg"
        (OUT / fname).write_text(s)
        files.append(fname)
        inline = s.replace('width="1024" height="1024"', 'width="100%" height="100%"')
        cards.append((k, name, blurb, inline))
    return cards, files

GALLERY = """<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>DietRx Icon Concepts v2</title>
<style>
:root{--bg:#05080F;--panel:#0B1426;--line:#18284A;--fg:#E8F2FF;--muted:#8296BD;--accent:#5AB0FF;color-scheme:dark}
*{box-sizing:border-box}
body{background:var(--bg);color:var(--fg);font-family:system-ui,-apple-system,"Segoe UI",sans-serif;margin:0;padding:40px max(16px,env(safe-area-inset-right)) 56px max(16px,env(safe-area-inset-left))}
.wrap{max-width:1160px;margin:0 auto}
.mark{font-weight:700;font-size:13px;letter-spacing:.16em;text-transform:uppercase;color:var(--accent)}
h1{font-size:clamp(28px,5vw,44px);line-height:1.05;margin:8px 0 10px}
header p{color:var(--muted);max-width:64ch;line-height:1.55;margin:0 0 30px;font-size:15px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:16px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:18px;padding:14px;display:flex;flex-direction:column;gap:12px}
.tile{aspect-ratio:1;border-radius:22%;overflow:hidden;box-shadow:0 8px 26px #0008, inset 0 0 0 1px #ffffff14}
.row{display:flex;align-items:center;gap:10px}
.sm{width:44px;height:44px;border-radius:50%;overflow:hidden;flex:none;box-shadow:inset 0 0 0 1px #ffffff14}
.sq{width:30px;height:30px;border-radius:22%;overflow:hidden;flex:none}
.n{font-size:11px;color:var(--accent);font-weight:700;letter-spacing:.1em}
h2{font-size:15px;margin:0}
p.b{margin:0;color:var(--muted);font-size:12.5px;line-height:1.45}
</style></head><body><div class="wrap">
<header><div class="mark">DietRx</div><h1>Icon concepts v2 — 30 dark variations</h1>
<p>The same carrot you know, redrawn with veined fronds, ridged and shaded skin, a cap and a highlight, then set across 30 dark tiles: new backdrops, treatments (solid, neon line, glass, facet, flat), palettes and compositions. Each tile also shows the round and small launcher previews.</p></header>
<div class="grid">
%CARDS%
</div></div></body></html>"""

CARD = """<div class="card"><div class="tile">{svg}</div>
<div class="row"><div class="sm">{svg}</div><div class="sq">{svg}</div><div><div class="n">{num:02d}</div><h2>{name}</h2></div></div>
<p class="b">{blurb}</p></div>"""

def main():
    cards, files = build()
    out = []
    for k, name, blurb, inline in cards:
        card = CARD.format(num=k, name=name, blurb=blurb, svg="@@")
        for j in range(3):  # tile, round, small: give each copy its own gradient ids
            copy = inline.replace('id="', f'id="p{j}_').replace('url(#', f'url(#p{j}_')
            card = card.replace("@@", copy, 1)
        out.append(card)
    (OUT.parent / "icon-concepts-v2.html").write_text(GALLERY.replace("%CARDS%", "\n".join(out)))
    print(f"wrote {len(files)} svgs + gallery")

if __name__ == "__main__":
    main()
