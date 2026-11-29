#!/usr/bin/env python3
"""Generates 10 detailed DietRx icon concepts (v3): SVGs + gallery HTML.

Run from anywhere:  python3 design/icons-v3/make_icons.py
Differences from v2: a more detailed carrot (stalks, double-veined fronds, curved
growth rings that are a soft tone of the skin instead of near-black strokes, rim
light, speckle, root hair) and ten different shades of blue.
"""
import sys, math, random, pathlib

OUT = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(OUT.parent / "icons-v2"))
import make_icons as v2
from make_icons import (lg, rg, glow_filter, blur_filter, place, f2, BODY, RIGHT, frond,
                        leaf_path, bg_linear, bg_radial, grid, rings, rays, topo, stars,
                        vignette, hexdots, svg, slug)

def pal(b, l, tone, bg, glow):
    return dict(b=b, l=l, tone=tone, bg=bg, glow=glow)

COBALT   = pal(("#A9CBFF", "#4A7DFF"), ("#6BE6FF", "#1AA3E0"), "#2A4FC0", ("#1D44C4", "#07123A"), "#4D8DFF")
DEEPSEA  = pal(("#9CE8F2", "#25B0CC"), ("#A8F5D8", "#1CB394"), "#1D8AA2", ("#0B4560", "#03121C"), "#2FD3D0")
PERI     = pal(("#DADCFF", "#8A92FF"), ("#C0D0FF", "#6E8EF5"), "#5A62D0", ("#2E3486", "#0C0E2E"), "#929AFF")
STEEL    = pal(("#DCE6F3", "#8AA6CE"), ("#A9C8EA", "#5382B4"), "#566F94", ("#26303F", "#0A0E15"), "#A5BDDC")
AZURE    = pal(("#C4EEFF", "#2EA6FF"), ("#E6FCFF", "#4CD0F5"), "#1B74D8", ("#0B52C2", "#031238"), "#2EC4FF")
ICE      = pal(("#FFFFFF", "#8FB8E8"), ("#E2F6FF", "#80CAF2"), "#7F9FCC", ("#13264A", "#050A16"), "#B9E4FF")
INDIGO   = pal(("#C2B6FF", "#6A58F2"), ("#7AB8FF", "#2E6FE0"), "#4636B8", ("#1E1860", "#06041A"), "#7F70FF")
LAGOON   = pal(("#BDFFF3", "#22D3D0"), ("#96EBFF", "#1190D8"), "#12939C", ("#08606E", "#021A1F"), "#22E4D2")
SAPPHIRE = pal(("#B0CDFF", "#3E72F2"), ("#80DCFF", "#2A8FE8"), "#2D55C8", ("#0F2E80", "#040C28"), "#5B93FF")
TWILIGHT = pal(("#CADFFF", "#7C98FF"), ("#A6E3FF", "#5CAAF2"), "#4E68C4", ("#3F55BC", "#0A1033"), "#92B3FF")

# ---------------------------------------------------------------- the detailed carrot
def hw_at(y):
    return 13 * ((91 - y) / 51) ** .9

def carrot3(u, P, lean=0):
    """Upright carrot, tip down, local box x 25..75, y 3..91."""
    t = P["tone"]
    defs = (lg(f"{u}cb", P["b"][0], P["b"][1], .15, 0, .55, 1) +
            lg(f"{u}cl", P["l"][0], P["l"][1], 0, 0, 0, 1) +
            f'<clipPath id="{u}cc"><path d="{BODY}"/></clipPath>')
    m = []
    leaf_dk = P["l"][1]
    vein = t
    # back fronds (dimmer, smaller), then mid, then front -- each on a thin stalk
    layers = [
        [(-64, 17, 3.4), (64, 17, 3.4), (-47, 22, 3.7), (47, 22, 3.7)],
        [(-30, 27, 4.4), (30, 27, 4.4), (-17, 30, 4.4), (17, 30, 4.4)],
        [(-6, 33, 5.0), (7, 31, 4.6), (0, 35, 5.4)],
    ]
    for li, layer in enumerate(layers):
        for a, n, w in layer:
            stalk_len = n * .35
            m.append(f'<g transform="translate(50 36) rotate({a})"><path d="M0 0L0 {f2(-stalk_len)}" stroke="{leaf_dk}" stroke-width="1.1" stroke-linecap="round" opacity="{.7 + li*.15:.2f}"/></g>')
            fill = leaf_dk if li == 0 else f"url(#{u}cl)"
            op = .78 if li == 0 else 1
            m.append(frond(a, n * .68, w * .86, fill, base=(50 + math.sin(math.radians(a)) * stalk_len * 1.0,
                                                           36 - math.cos(math.radians(a)) * stalk_len),
                           vein=vein, vop=.4, hop=.0 if li == 0 else .24, op=op))
    # body
    m.append(f'<path d="{BODY}" fill="url(#{u}cb)" stroke="url(#{u}cb)" stroke-width=".6" stroke-linejoin="round"/>')
    m.append(f'<g clip-path="url(#{u}cc)">')
    # soft form shadow on the right half and toward the tip (tonal, never black)
    m.append(f'<path d="{RIGHT}" fill="{t}" opacity=".30"/>')
    m.append(f'<path d="M37 40C39 62 44 78 50 91L56 91L60 60L50 32Z" fill="{t}" opacity=".10"/>')
    # rim light on the left edge + a soft specular band
    m.append(f'<path d="M39.2 41C40.4 60 45 75 49.4 86" stroke="#fff" stroke-opacity=".42" stroke-width="1.7" stroke-linecap="round" fill="none"/>')
    m.append(f'<path d="M43 40C44 54 47 66 49.5 74" stroke="#fff" stroke-opacity=".16" stroke-width="3.2" stroke-linecap="round" fill="none"/>')
    # curved growth ridges: a soft tone line with a light lip just under it
    rid = [(44, -1, .9), (52, 1, .85), (60, -1, .8), (68, 1, .75), (76, -1, .65), (83, 1, .55)]
    for y, s, k in rid:
        w = hw_at(y)
        x0 = 50 + s * (w + 1)                      # starts just outside the edge (clipped)
        x1 = 50 - s * w * (.25 + .15 * (y % 3) / 3)  # ends partway across
        cy = y + 2.4
        d = f"M{f2(x0)} {f2(y)}Q{f2((x0+x1)/2)} {f2(cy+1.6)} {f2(x1)} {f2(cy)}"
        m.append(f'<path d="{d}" stroke="{t}" stroke-opacity="{.55*k+.1:.2f}" stroke-width="1.5" stroke-linecap="round" fill="none"/>')
        d2 = f"M{f2(x0)} {f2(y+1.4)}Q{f2((x0+x1)/2)} {f2(cy+3)} {f2(x1)} {f2(cy+1.4)}"
        m.append(f'<path d="{d2}" stroke="#fff" stroke-opacity="{.22*k:.2f}" stroke-width=".8" stroke-linecap="round" fill="none"/>')
    # fine speckle texture
    rnd = random.Random(7)
    for _ in range(26):
        y = rnd.uniform(40, 86); w = hw_at(y)
        x = 50 + rnd.uniform(-w * .7, w * .7)
        m.append(f'<circle cx="{f2(x)}" cy="{f2(y)}" r="{f2(rnd.choice([.22,.3,.4]))}" fill="{t}" fill-opacity="{rnd.choice([.3,.4,.5]):.2f}"/>')
    m.append("</g>")
    # root hair at the tip
    m.append(f'<path d="M50 90.5C50.5 93 49.4 95 50.6 97.4" stroke="{P["b"][1]}" stroke-width="1" stroke-linecap="round" fill="none" opacity=".85"/>')
    m.append(f'<path d="M49.6 92.5C48 93.5 47.5 94.6 47 95.6" stroke="{P["b"][1]}" stroke-width=".6" stroke-linecap="round" fill="none" opacity=".7"/>')
    # crown cap
    m.append(f'<ellipse cx="50" cy="34.6" rx="12" ry="3.8" fill="{leaf_dk}"/>'
             f'<ellipse cx="50" cy="34.2" rx="9" ry="2.3" fill="{t}" opacity=".55"/>'
             f'<ellipse cx="48" cy="33.6" rx="4.5" ry="1" fill="#fff" opacity=".28"/>')
    return defs, "".join(m)

def sparkle(x, y, r, color, op=.9):
    d = f"M{x} {y-r}Q{x} {y} {x+r} {y}Q{x} {y} {x} {y+r}Q{x} {y} {x-r} {y}Q{x} {y} {x} {y-r}Z"
    return f'<path d="{d}" fill="{color}" fill-opacity="{op}"/>'

def wave(y, amp, color, op, ph=0, base=100):
    pts = [f"M-5 {y}"]
    for i in range(0, 5):
        x = -5 + i * 28 + ph
        pts.append(f"Q{x+7} {y-amp} {x+14} {y}T{x+28} {y}")
    pts.append(f"L105 {base}L-5 {base}Z")
    return f'<path d="{" ".join(pts)}" fill="{color}" fill-opacity="{op}"/>'

ICONS = []
def icon(name, blurb):
    def deco(fn):
        ICONS.append((name, blurb, fn)); return fn
    return deco

@icon("Cobalt Dusk", "Rich cobalt tile, a warm blue glow behind the carrot, soft tonal ridges.")
def i1():
    u, P = "k01", COBALT
    d, bg = bg_radial(u, P, cy=46, r=52, o=.5)
    vd, v = vignette(u, .5)
    cd, c = carrot3(u, P)
    return d + vd + cd, bg + v + place(c, 35, .92)

@icon("Deep Sea", "Teal-leaning blue with drifting bubbles and sea-glass fronds.")
def i2():
    u, P = "k02", DEEPSEA
    d, bg = bg_linear(u, P, (.2, 0, .8, 1))
    rnd = random.Random(11); b = []
    for _ in range(22):
        r = rnd.choice([1, 1.4, 2, 2.8, 3.6]); x, y = rnd.uniform(6, 94), rnd.uniform(6, 94)
        b.append(f'<circle cx="{f2(x)}" cy="{f2(y)}" r="{r}" fill="none" stroke="{P["glow"]}" stroke-opacity="{rnd.uniform(.18,.5):.2f}" stroke-width=".5"/>'
                 f'<circle cx="{f2(x-r*.35)}" cy="{f2(y-r*.35)}" r="{f2(r*.22)}" fill="#fff" fill-opacity=".5"/>')
    gd = rg("k02g", P["glow"], P["glow"], .5, .5, .5, .35, 0)
    cd, c = carrot3(u, P)
    return d + gd + cd, bg + '<circle cx="50" cy="50" r="46" fill="url(#k02g)"/>' + "".join(b) + place(c, 28, .9)

@icon("Periwinkle Night", "Soft periwinkle carrot under a scatter of stars, leaning the other way.")
def i3():
    u, P = "k03", PERI
    d, bg = bg_radial(u, P, cx=50, cy=52, r=50, o=.38)
    cd, c = carrot3(u, P)
    sp = sparkle(80, 22, 5, "#fff", .9) + sparkle(18, 70, 3.4, P["glow"], .85) + sparkle(84, 74, 2.4, "#fff", .7)
    return d + cd, bg + stars("#DDE2FF", 52, 5) + sp + place(c, -32, .9)

@icon("Steel Contour", "Desaturated steel blue on graphite with fine topographic contours.")
def i4():
    u, P = "k04", STEEL
    d, bg = bg_linear(u, P, (0, 0, 1, 1))
    cd, c = carrot3(u, P)
    gd = rg("k04g", "#8FB0DC", "#8FB0DC", .5, .5, .5, .28, 0)
    return d + gd + cd, bg + '<circle cx="50" cy="48" r="46" fill="url(#k04g)"/>' + topo(50, 50, P["glow"], 10, .3) + place(c, 35, .9)

@icon("Electric Azure", "Vivid azure, a faint blueprint grid and light rays for a clinical, bright feel.")
def i5():
    u, P = "k05", AZURE
    d, bg = bg_radial(u, P, cy=44, r=56, o=.55)
    cd, c = carrot3(u, P)
    return d + cd, bg + rays(50, 46, "#fff", 20, .07) + grid("#9ADCFF", .14, 10) + place(c, 35, .92)

@icon("Ice Crystal", "Pale ice-white carrot on a faceted midnight tile, frost dots and sparkles.")
def i6():
    u, P = "k06", ICE
    d, bg = bg_linear(u, P, (0, 0, .7, 1))
    facets = ("".join(f'<path d="{p}" fill="#fff" fill-opacity="{o}"/>' for p, o in [
        ("M0 0L55 0L22 38Z", .05), ("M55 0L100 0L100 35L60 30Z", .04), ("M0 38L22 38L0 90Z", .035),
        ("M100 35L100 100L62 100Z", .045), ("M0 90L40 100L0 100Z", .05), ("M22 38L60 30L45 70Z", .03)]))
    cd, c = carrot3(u, P)
    gd = rg("k06g", P["glow"], P["glow"], .5, .5, .5, .22, 0)
    sp = sparkle(78, 24, 4.4, "#fff", .95) + sparkle(22, 76, 3, P["glow"], .9) + sparkle(24, 24, 2.2, "#fff", .7)
    return d + gd + cd, bg + facets + '<circle cx="50" cy="50" r="44" fill="url(#k06g)"/>' + hexdots(P["glow"], .12, .5, 8) + sp + place(c, 35, .9)

@icon("Indigo Moon", "Deep indigo night with a pale moon disc and a blue-violet carrot.")
def i7():
    u, P = "k07", INDIGO
    d, bg = bg_linear(u, P, (.3, 0, .7, 1))
    md = lg("k07m", "#8E86FF", "#3426A8", .2, 0, .8, 1)
    cd, c = carrot3(u, P)
    moon = (f'<circle cx="50" cy="50" r="33" fill="url(#k07m)" fill-opacity=".55"/>'
            f'<circle cx="50" cy="50" r="33" fill="none" stroke="#B9B2FF" stroke-opacity=".4" stroke-width=".6"/>'
            '<circle cx="36" cy="38" r="4.5" fill="#fff" fill-opacity=".07"/><circle cx="64" cy="62" r="6" fill="#fff" fill-opacity=".06"/>')
    return d + md + cd, bg + stars("#CFC8FF", 44, 9) + moon + place(c, 25, .78)

@icon("Cyan Lagoon", "Bright cyan-teal skin over layered waves — a fresh, watery blue.")
def i8():
    u, P = "k08", LAGOON
    d, bg = bg_linear(u, P, (0, 0, .5, 1))
    cd, c = carrot3(u, P)
    gd = rg("k08g", P["glow"], P["glow"], .5, .4, .5, .3, 0)
    waves = wave(78, 5, "#22E4D2", .13, 0) + wave(84, 4.5, "#1190D8", .2, 10) + wave(91, 4, "#04323C", .6, 4)
    return d + gd + cd, bg + '<circle cx="50" cy="44" r="42" fill="url(#k08g)"/>' + waves + place(c, 18, .78, cy=47)

@icon("Sapphire Medallion", "A sapphire seal: ringed medallion with tick marks and radiating light.")
def i9():
    u, P = "k09", SAPPHIRE
    d, bg = bg_radial(u, P, cy=50, r=54, o=.4)
    cd, c = carrot3(u, P)
    ticks = "".join(f'<path d="M50 {14 if i%3 else 12}L50 18" stroke="{P["glow"]}" stroke-opacity=".6" stroke-width=".6" transform="rotate({i*7.5} 50 50)"/>' for i in range(48))
    disc = rg("k09d", "#2B56D8", "#0A1D5C", .5, .4, .6, 1, 1)
    medal = (f'<circle cx="50" cy="50" r="34" fill="url(#k09d)" fill-opacity=".85"/>'
             f'<circle cx="50" cy="50" r="34" fill="none" stroke="{P["glow"]}" stroke-width="1" stroke-opacity=".8"/>'
             f'<circle cx="50" cy="50" r="29.5" fill="none" stroke="#fff" stroke-opacity=".18" stroke-width=".5"/>')
    return d + disc + cd, bg + rays(50, 50, "#fff", 24, .05) + ticks + medal + place(c, 35, .6, cy=51)

@icon("Twilight Orbit", "Periwinkle-to-navy twilight, a thin orbit and halo, carrot standing tall.")
def i10():
    u, P = "k10", TWILIGHT
    d, bg = bg_linear(u, P, (.1, 0, .6, 1))
    cd, c = carrot3(u, P)
    orb = (f'<ellipse cx="50" cy="52" rx="42" ry="14" transform="rotate(-24 50 52)" fill="none" stroke="{P["glow"]}" stroke-opacity=".4" stroke-width=".6"/>'
           f'<circle cx="50" cy="48" r="32" fill="none" stroke="#fff" stroke-opacity=".12" stroke-width="5"/>'
           f'<circle cx="50" cy="48" r="32" fill="none" stroke="{P["glow"]}" stroke-opacity=".35" stroke-width=".6"/>')
    gd = rg("k10g", P["glow"], P["glow"], .5, .5, .5, .35, 0)
    sp = sparkle(81, 40, 3.6, "#fff", .95) + sparkle(15, 60, 2.6, P["glow"], .9) + sparkle(70, 82, 2, "#fff", .7)
    return d + gd + cd, bg + '<circle cx="50" cy="48" r="44" fill="url(#k10g)"/>' + stars("#DCE8FF", 30, 21) + orb + sp + place(c, 12, .9)

def build():
    cards = []
    for k, (name, blurb, fn) in enumerate(ICONS, 1):
        defs, body = fn()
        s = svg(defs, body)
        (OUT / f"{k:02d}-{slug(name)}.svg").write_text(s)
        cards.append((k, name, blurb, s.replace('width="1024" height="1024"', 'width="100%" height="100%"')))
    return cards

def main():
    g = v2.GALLERY.replace("Icon concepts v2", "Icon concepts v3").replace("30 dark variations", "10 detailed blues")
    g = g.replace("<p>The same carrot you know, redrawn with veined fronds, ridged and shaded skin, a cap and a highlight, then set across 30 dark tiles: new backdrops, treatments (solid, neon line, glass, facet, flat), palettes and compositions. Each tile also shows the round and small launcher previews.</p>",
                  "<p>A more detailed carrot: stalked, veined fronds, curved growth rings in a soft tone of the skin (no more near-black dashes), rim light, speckle and a root hair, set in ten different shades of blue. Each tile also shows the round and small launcher previews.</p>")
    out = []
    for k, name, blurb, inline in build():
        card = v2.CARD.format(num=k, name=name, blurb=blurb, svg="@@")
        for j in range(3):
            copy = inline.replace('id="', f'id="p{j}_').replace('url(#', f'url(#p{j}_')
            card = card.replace("@@", copy, 1)
        out.append(card)
    (OUT.parent / "icon-concepts-v3.html").write_text(g.replace("%CARDS%", "\n".join(out)))
    print(f"wrote {len(ICONS)} svgs + gallery")

if __name__ == "__main__":
    main()
