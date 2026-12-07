# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy", "contourpy", "fonttools", "pillow"]
# ///
import pathlib
import subprocess
import tempfile

import contourpy
import numpy as np
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from PIL import Image
from scipy import ndimage

OUT = pathlib.Path(__file__).parent
HOME = pathlib.Path.home() / '.local/share/fonts'
GF = pathlib.Path('/usr/share/fonts/TTF/ttf-google-fonts-typewolf')

BG, CARD, CREAM, MUTED = '#171715', '#1d1d1a', '#f2ead3', '#a3a199'
PLUM, TERRA, STRAW, SLATE, MOSS = '#543b78', '#e36140', '#edc966', '#4585b3', '#6b9e5e'

FONTS = {
    'fraunces': (GF / 'Fraunces[SOFT,WONK,opsz,wght].ttf', dict(opsz=144, wght=800, SOFT=100, WONK=1)),
    'vg5000': (HOME / 'vg5000/VG5000-Regular.otf', None),
    'departure': (HOME / 'departure-mono/DepartureMono-Regular.otf', None),
    'funnel': (HOME / 'funnel-display/FunnelDisplay%5Bwght%5D.ttf', dict(wght=800)),
    'syne': (GF / 'Syne[wght].ttf', dict(wght=800)),
}
_fonts = {}


def load(name):
    if name not in _fonts:
        path, axes = FONTS[name]
        font = TTFont(path)
        _fonts[name] = (font, font.getGlyphSet(location=axes) if axes else font.getGlyphSet())
    return _fonts[name]


def kern(font, a, b):
    if 'GPOS' not in font:
        return 0
    table = font['GPOS'].table
    if not table.FeatureList:
        return 0
    lookups = sorted({i for r in table.FeatureList.FeatureRecord if r.FeatureTag == 'kern' for i in r.Feature.LookupListIndex})
    for i in lookups:
        lookup = table.LookupList.Lookup[i]
        for sub in lookup.SubTable:
            if lookup.LookupType == 9:
                sub = sub.ExtSubTable
            if getattr(sub, 'LookupType', 2) != 2 or a not in sub.Coverage.glyphs:
                continue
            if sub.Format == 1:
                for r in sub.PairSet[sub.Coverage.glyphs.index(a)].PairValueRecord:
                    if r.SecondGlyph == b:
                        return getattr(r.Value1, 'XAdvance', 0) or 0
            else:
                c1 = sub.ClassDef1.classDefs.get(a, 0)
                c2 = sub.ClassDef2.classDefs.get(b, 0)
                return getattr(sub.Class1Record[c1].Class2Record[c2].Value1, 'XAdvance', 0) or 0
    return 0


def layout(name, text, track=0):
    font, glyphs = load(name)
    cmap = font.getBestCmap()
    names = [cmap[ord(c)] for c in text]
    x, placed = 0, []
    for i, g in enumerate(names):
        placed.append((g, x))
        x += glyphs[g].width + track * font['head'].unitsPerEm
        if i + 1 < len(names):
            x += kern(font, g, names[i + 1])
    return glyphs, placed


def bounds(name, text, track=0):
    glyphs, placed = layout(name, text, track)
    pen = BoundsPen(glyphs)
    for g, x in placed:
        glyphs[g].draw(TransformPen(pen, (1, 0, 0, 1, x, 0)))
    return pen.bounds


def outline(name, text, scale, x0, y0, track=0):
    glyphs, placed = layout(name, text, track)
    pen = SVGPathPen(glyphs, ntos=lambda v: f'{v:.2f}'.rstrip('0').rstrip('.'))
    for g, x in placed:
        glyphs[g].draw(TransformPen(pen, (scale, 0, 0, -scale, x0 + x * scale, y0)))
    return pen.getCommands()


def fit(name, text, cx, cy, height, track=0):
    x1, y1, x2, y2 = bounds(name, text, track)
    s = height / (y2 - y1)
    return outline(name, text, s, cx - (x1 + x2) / 2 * s, cy + (y1 + y2) / 2 * s, track)


def cap(name):
    font, _ = load(name)
    return font['OS/2'].sCapHeight


def raster(d, view, n):
    x0, y0, w, h = view
    with tempfile.TemporaryDirectory() as tmp:
        src, png = pathlib.Path(tmp) / 'm.svg', pathlib.Path(tmp) / 'm.png'
        src.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0} {y0} {w} {h}" width="{n[0]}" height="{n[1]}"><path d="{d}"/></svg>')
        subprocess.run(['resvg', str(src), str(png)], check=True)
        return np.asarray(Image.open(png))[..., 3] / 255


def fract(v):
    return v - np.floor(v)


def h(x, y):
    return fract(np.sin(x * 127.1 + y * 311.7) * 43758.5453)


def value(x, y, quintic):
    ix, iy = np.floor(x), np.floor(y)
    fx, fy = x - ix, y - iy
    ease = (lambda f: f ** 3 * (f * (f * 6 - 15) + 10)) if quintic else (lambda f: f * f * (3 - 2 * f))
    ux, uy = ease(fx), ease(fy)
    a, b, c, d = h(ix, iy), h(ix + 1, iy), h(ix, iy + 1), h(ix + 1, iy + 1)
    top = a + (b - a) * ux
    return top + (c + (d - c) * ux - top) * uy


def octaves(x, y, count, start, quintic):
    v, a = start, 0.5
    for _ in range(count):
        v = v + a * value(x, y, quintic)
        x, y, a = x * 2.03 + 1.7, y * 2.03 + 9.2, a * 0.5
    return v


def soft(x, y):
    return octaves(x, y, 3, 0.0625, True)


def fbm(x, y):
    return octaves(x, y, 5, 0, False)


def relief(x, y):
    a = 1.4
    qx, qy = soft(x, y), soft(x + 5.2, y + 1.3)
    wx, wy = soft(x + a * qx + 1.7, y + a * qy + 9.2), soft(x + a * qx + 8.3, y + a * qy + 2.8)
    return (soft(x + a * 1.15 * wx, y + a * 1.15 * wy) - 0.5) * 1.8 + 0.5


def warp(x, y):
    qx, qy = fbm(x, y), fbm(x + 5.2, y + 1.3)
    wx, wy = fbm(x + 2.8 * qx + 1.7, y + 2.8 * qy + 9.2), fbm(x + 2.8 * qx + 8.3, y + 2.8 * qy + 2.8)
    return fbm(x + 3.2 * wx, y + 3.2 * wy), (qx, qy), (wx, wy)


def bayer(x, y):
    x, y = x.astype(int), y.astype(int)
    v, k = np.zeros(x.shape), 16
    for _ in range(3):
        bx, by = x % 2, y % 2
        v += (2 * np.abs(bx - by) + by) * k
        x, y, k = x // 2, y // 2, k / 4
    return (v + 0.5) / 64


def smooth(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def grid(n, lo=0, hi=64):
    step = (hi - lo) / n
    c = lo + (np.arange(n) + 0.5) * step
    return np.meshgrid(c, c)


def lines(z, levels, lo=-4, hi=68, step=0.45, xs=None):
    c = np.linspace(lo, hi, z.shape[0])
    gen = contourpy.contour_generator(np.linspace(lo, hi, z.shape[1]) if xs is None else xs, c, z, line_type='Separate')
    out = []
    for level in levels:
        parts = []
        for seg in gen.lines(level):
            keep = [seg[0]]
            for p in seg[1:-1]:
                if np.hypot(*(p - keep[-1])) >= step:
                    keep.append(p)
            keep.append(seg[-1])
            if len(keep) < 3:
                continue
            closed = np.allclose(seg[0], seg[-1])
            pts = ' '.join(f'{x:.2f} {y:.2f}' for x, y in (keep[:-1] if closed else keep))
            parts.append(f'M{pts}' + ('Z' if closed else ''))
        out.append(''.join(parts))
    return out


def cells(color, n, size=64):
    return cells_rect(color, n, n, size / n)


def svg(body, w=64, h=64):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">{body}</svg>\n'


TILE = f'<rect width="64" height="64" rx="4" fill="{BG}"/>'
CLIP = '<clipPath id="t"><rect width="64" height="64" rx="4"/></clipPath>'


def save(name, body, w=64, h=64):
    (OUT / f'{name}.svg').write_text(svg(body, w, h))


def field(n, span, seed, lo=-4, hi=68):
    c = np.linspace(lo, hi, n)
    x, y = np.meshgrid(c, c)
    return relief(x / 64 * span + seed[0], y / 64 * span + seed[1]), x, y


def signed(d, n=576, lo=-4, hi=68):
    m = raster(d, (lo, lo, hi - lo, hi - lo), (n, n)) > 0.5
    unit = n / (hi - lo)
    return (ndimage.distance_transform_edt(~m) - ndimage.distance_transform_edt(m)) / unit


def strokes(paths, color, index_every=4, first=0):
    out = []
    for i, d in enumerate(paths):
        if not d:
            continue
        major = (i + first) % index_every == 0
        out.append(f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{1.6 if major else 0.9}" stroke-linejoin="round" opacity="{1 if major else 0.5}"/>')
    return ''.join(out)


def relief_s():
    s = fit('fraunces', 'S', 32, 32.5, 38)
    sd = signed(s)
    n = sd.shape[0]
    noise, _, _ = field(n, 1.4, (3.1, 7.4))
    z = -sd + np.clip(sd, 0, None) ** 1.1 * (noise - 0.5) * 0.7
    rings = lines(z, [-2.6 - 3.8 * i for i in range(9)])
    body = f'<defs>{CLIP}</defs>{TILE}<g clip-path="url(#t)">{strokes(rings, CREAM)}</g><path d="{s}" fill="{TERRA}"/>'
    save('16-relief-s', body)
    save('16-relief-s-flat', f'{TILE}<path d="{s}" fill="{TERRA}"/>')
    return s, sd, rings


def contour_card():
    z, _, _ = field(433, 1.25, (6.3, 2.2))
    levels = np.linspace(0.08, 0.92, 15)
    rings = lines(z, levels)
    card = '<rect x="15.5" y="8" width="33" height="48" rx="3"/>'
    c = np.linspace(-4, 68, 433)
    inside = np.ix_((c > 19) & (c < 52), (c > 19) & (c < 45))
    top = lines(z, [z[inside].max() - 0.05])[0]
    outside = ''.join(f'<path d="{d}" fill="none" stroke="{CREAM}" stroke-width="0.9" opacity="0.35"/>' for i, d in enumerate(rings) if d and i % 4 == 2)
    body = (f'<defs>{CLIP}<clipPath id="c">{card}</clipPath></defs>{TILE}'
            f'<g clip-path="url(#t)">{outside}</g>'
            f'{card.replace("/>", f" fill=\"{CREAM}\"/>")}'
            f'<g clip-path="url(#c)">{strokes(rings, BG, first=2)}<path d="{top}" fill="{TERRA}"/></g>')
    save('17-contour-card', body)
    save('17-contour-card-flat', f'<defs><clipPath id="c">{card}</clipPath></defs>{TILE}{card.replace("/>", f" fill=\"{CREAM}\"/>")}<g clip-path="url(#c)"><path d="{top}" fill="{TERRA}"/></g>')


def dither_tile(n, seed, levels=3):
    x, y = grid(n)
    kx, ky = np.meshgrid(np.arange(n), np.arange(n))
    f, _, (_, vy) = warp(x / 64 * 0.8 + seed[0], y / 64 * 0.8 + seed[1])
    b = bayer(kx, ky)
    tone = smooth(0.17, 0.88, f + smooth(0.54, 0.8, vy) * 0.16) * (levels - 0.2)
    k = np.clip(np.floor(tone + b), 0, levels)
    ramp = [None, PLUM, TERRA, STRAW]
    return [[ramp[int(k[j, i])] for i in range(n)] for j in range(n)]


def dither_field_s(s):
    n = 32
    color = dither_tile(n, (1.7, 4.2))
    m = raster(s, (0, 0, 64, 64), (n, n))
    inside = m > 0.5
    halo = ndimage.binary_dilation(inside, iterations=1) & ~inside
    for j in range(n):
        for i in range(n):
            if inside[j, i]:
                color[j][i] = CREAM
            elif halo[j, i]:
                color[j][i] = None
    save('18-dither-field', f'<defs>{CLIP}</defs>{TILE}<g clip-path="url(#t)" shape-rendering="crispEdges">{cells(color, n)}</g>')
    save('18-dither-field-flat', f'<rect width="64" height="64" rx="4" fill="{PLUM}"/><path d="{s}" fill="{CREAM}" stroke="{BG}" stroke-width="5" paint-order="stroke"/>')


def dissolve_s():
    n = 32
    s = fit('funnel', 'S', 32, 32, 46)
    m = raster(s, (0, 0, 64, 64), (n, n))
    kx, ky = np.meshgrid(np.arange(n), np.arange(n))
    x, y = grid(n)
    noise = relief(x / 64 * 1.4 + 2.0, y / 64 * 1.4 + 5.0)
    density = 1 - smooth(0.45, 0.92, y / 64 + (noise - 0.5) * 0.3)
    b = bayer(kx, ky)
    color = [[(TERRA if density[j, i] > b[j, i] else (PLUM if density[j, i] > b[j, i] * 0.35 else None)) if m[j, i] > 0.5 else None for i in range(n)] for j in range(n)]
    save('19-dissolve-s', f'{TILE}<g shape-rendering="crispEdges">{cells(color, n)}</g>')
    save('19-dissolve-s-flat', f'{TILE}<path d="{s}" fill="{TERRA}"/>')


def pixel_s():
    n = 16
    unit = 50
    x1, y1, x2, y2 = bounds('departure', 'S')
    sc = 64 / n / unit * 1.5
    w, hgt = (x2 - x1) * sc, (y2 - y1) * sc
    ox = round((64 - w) / 2 / 4) * 4 - x1 * sc
    oy = round((64 - hgt) / 2 / 4) * 4 + y2 * sc
    s = outline('departure', 'S', sc, ox, oy)
    m = raster(s, (0, 0, 64, 64), (n, n)) > 0.5
    shadow = np.zeros_like(m)
    shadow[1:, 1:] = m[:-1, :-1]
    shadow &= ~m
    color = [[CREAM if m[j, i] else (TERRA if shadow[j, i] else None) for i in range(n)] for j in range(n)]
    save('20-pixel-s', f'{TILE}<g shape-rendering="crispEdges">{cells(color, n)}</g>')


def hypsometric():
    n = 32
    levels = 7
    x, y = grid(n)
    span, seed = 1.0, (4.6, 1.9)
    f = relief(x / 64 * span + seed[0], y / 64 * span + seed[1])
    kx, ky = np.meshgrid(np.arange(n), np.arange(n))
    b = bayer(kx, ky)
    band = np.clip(np.floor(f * levels), 0, levels - 1).astype(int)
    density = [0, 0, 0.125, 0.25, 0.5, 0.75, 1]
    ramp = [None, None, PLUM, PLUM, TERRA, TERRA, STRAW]
    color = [[ramp[band[j, i]] if density[band[j, i]] > b[j, i] else None for i in range(n)] for j in range(n)]
    z, _, _ = field(433, span, seed)
    rings = lines(z, [(i + 1) / levels for i in range(1, levels - 1)])
    body = f'<defs>{CLIP}</defs>{TILE}<g clip-path="url(#t)"><g shape-rendering="crispEdges">{cells(color, n)}</g>{strokes(rings, CREAM, first=1, index_every=3)}</g>'
    save('21-hypsometric', body)
    fn = 8
    xf, yf = grid(fn)
    ff = np.clip(np.floor(relief(xf / 64 * span + seed[0], yf / 64 * span + seed[1]) * 3), 0, 2)
    flat = [[[None, TERRA, STRAW][int(ff[j, i])] for i in range(fn)] for j in range(fn)]
    save('21-hypsometric-flat', f'<defs>{CLIP}</defs>{TILE}<g clip-path="url(#t)" shape-rendering="crispEdges">{cells(flat, fn)}</g>')


def summit_s(s, rings):
    n = 32
    m = raster(s, (0, 0, 64, 64), (n, n))
    x, y = grid(n)
    kx, ky = np.meshgrid(np.arange(n), np.arange(n))
    tone = 1 - smooth(10, 50, y)
    b = bayer(kx, ky)
    color = [[(STRAW if tone[j, i] > b[j, i] else TERRA) if m[j, i] > 0.5 else None for i in range(n)] for j in range(n)]
    body = f'<defs>{CLIP}</defs>{TILE}<g clip-path="url(#t)">{strokes(rings, CREAM)}</g><g shape-rendering="crispEdges">{cells(color, n)}</g>'
    save('22-summit-s', body)
    save('22-summit-s-flat', f'{TILE}<path d="{s}" fill="{TERRA}"/>')


def wordmark(name, key, track=0, live=MUTED, period=TERRA, height=34):
    font, _ = load(key)
    x1, y1, x2, y2 = bounds(key, 'SPAM.live', track)
    c = cap(key)
    s = height / c
    w = (x2 - x1) * s
    pad = 10
    ox, oy = pad - x1 * s, 32 + c * s / 2
    glyphs, placed = layout(key, 'SPAM.live', track)
    parts = []
    for color, span in ((CREAM, 'SPAM'), (period, '.'), (live, 'live')):
        start = 'SPAM.live'.index(span)
        pen = SVGPathPen(glyphs, ntos=lambda v: f'{v:.2f}'.rstrip('0').rstrip('.'))
        for g, x in placed[start:start + len(span)]:
            glyphs[g].draw(TransformPen(pen, (s, 0, 0, -s, ox + x * s, oy)))
        parts.append(f'<path d="{pen.getCommands()}" fill="{color}"/>')
    width = round(w + 2 * pad)
    save(name, ''.join(parts), width, 64)
    return width, ox, oy, s


def engraved(key='fraunces'):
    x1, y1, x2, y2 = bounds(key, 'SPAM')
    c = cap(key)
    s = 44 / c
    pad = 8
    width = round((x2 - x1) * s + 2 * pad)
    letters = outline(key, 'SPAM', s, pad - x1 * s, 32 + c * s / 2)
    xs = np.linspace(-4, width + 4, (width + 8) * 5)
    ys = np.linspace(-4, 68, 72 * 5)
    xx, yy = np.meshgrid(xs, ys)
    z = relief(xx / 64 * 0.9 + 2.4, yy / 64 * 0.9 + 6.6)
    gen = lines(z, np.linspace(0.15, 0.85, 8), -4, 68, 0.5, xs)
    hair = ''.join(f'<path d="{d}" fill="none" stroke="{BG}" stroke-width="{1 if i % 4 == 0 else 0.55}"/>' for i, d in enumerate(gen) if d)
    body = f'<defs><clipPath id="w"><path d="{letters}"/></clipPath></defs><path d="{letters}" fill="{CREAM}"/><g clip-path="url(#w)">{hair}</g>'
    save('28-engraved', body, width, 64)


def pixel_wordmark():
    key = 'departure'
    unit = 50
    c = cap(key)
    px = 4
    s = px / unit
    x1, _, x2, _ = bounds(key, 'SPAM.live')
    pad = 8
    width = round((x2 - x1) * s + 2 * pad)
    ox, oy = pad - x1 * s, 32 + c * s / 2
    d = outline(key, 'SPAM.live', s, ox, oy)
    cols, rows = int(np.ceil(width / px)) + 1, 16
    m = raster(d, (0, 0, cols * px, rows * px), (cols, rows)) > 0.5
    _, placed = layout(key, 'SPAM.live')
    dot, live = (round((ox + placed[i][1] * s) / px) for i in (4, 5))
    shadow = np.zeros_like(m)
    shadow[1:, 1:] = m[:-1, :-1]
    shadow &= ~m
    color = [[None] * cols for _ in range(rows)]
    for j in range(rows):
        for i in range(cols):
            if m[j, i]:
                color[j][i] = CREAM if i < dot else (TERRA if i < live else MUTED)
            elif shadow[j, i] and i <= dot:
                color[j][i] = TERRA
    body = f'<g shape-rendering="crispEdges">{cells_rect(color, cols, rows, px)}</g>'
    save('29-pixel-wordmark', body, cols * px, rows * px)


def cells_rect(color, cols, rows, s):
    out = {}
    for j in range(rows):
        i = 0
        while i < cols:
            c = color[j][i]
            if c is None:
                i += 1
                continue
            k = i
            while k + 1 < cols and color[j][k + 1] == c:
                k += 1
            out.setdefault(c, []).append(f'M{i * s:g} {j * s:g}h{(k - i + 1) * s:g}v{s:g}h{-(k - i + 1) * s:g}z')
            i = k + 1
    return ''.join(f'<path d="{"".join(p)}" fill="{c}"/>' for c, p in out.items())


if __name__ == '__main__':
    s, sd, rings = relief_s()
    contour_card()
    dither_field_s(s)
    dissolve_s()
    pixel_s()
    hypsometric()
    summit_s(s, rings)
    wordmark('23-fraunces', 'fraunces')
    wordmark('24-vg5000', 'vg5000')
    wordmark('25-departure', 'departure')
    wordmark('26-funnel', 'funnel')
    wordmark('27-syne', 'syne')
    engraved()
    pixel_wordmark()
