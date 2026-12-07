# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools"]
# ///
import pathlib
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

OUT = pathlib.Path(__file__).parent
sys.path.insert(0, str(OUT.parent / 'round-2'))
import gen  # noqa: E402

DIR = pathlib.Path.home() / 'Documents/fonts/graphicore Bitmap Font'
CREAM, TERRA, MUTED = '#f2ead3', '#e36140', '#a3a199'
PIXEL = 125
TOP, BOTTOM = -9 * PIXEL, 3 * PIXEL
TEXT = 'spam.live'
SPANS = ((CREAM, 0, 4), (TERRA, 4, 5), (MUTED, 5, 9))

LOGOTYPES = [
    ('40-solid', '5-Medium', '5-Medium'),
    ('41-square-dotted', '0-Medium', '0-Light'),
    ('42-square', '0-Medium', '0-Medium'),
    ('43-bold', '0-Bold', '0-Bold'),
    ('44-bevel', '7-Medium', '7-Medium'),
    ('45-soft', '4-Medium', '4-Medium'),
]


def font(weight):
    f = TTFont(DIR / f'graphicoreBitmapFont{weight}.otf')
    return f, f.getGlyphSet(), f.getBestCmap()


def bitmap(name, spam, live):
    fonts = {w: font(w) for w in {spam, live}}
    f, glyphs, cmap = fonts[spam]
    names = [cmap[ord(c)] for c in TEXT]
    x, placed = 0, []
    for i, g in enumerate(names):
        placed.append(x)
        x += glyphs[g].width + (gen.kern(f, g, names[i + 1]) if i + 1 < len(names) else 0)
    parts, box = [], [0, 0, 0, 0]
    for (color, start, end), weight in zip(SPANS, (spam, spam, live)):
        _, gs, _ = fonts[weight]
        pen = SVGPathPen(gs, ntos=lambda v: f'{v:g}')
        bounds = BoundsPen(gs)
        for g, at in zip(names[start:end], placed[start:end]):
            gs[g].draw(TransformPen(pen, (1, 0, 0, -1, at, 0)))
            gs[g].draw(TransformPen(bounds, (1, 0, 0, 1, at, 0)))
        box = [min(box[0], bounds.bounds[0]), min(box[1], bounds.bounds[1]), max(box[2], bounds.bounds[2]), max(box[3], bounds.bounds[3])]
        parts.append(f'<path fill="{color}" d="{pen.getCommands()}"/>')
    assert box[0] >= -40 and -box[3] >= TOP - 40 and -box[1] <= BOTTOM + 40, (name, box)
    width = -(-int(box[2]) // PIXEL) * PIXEL
    (OUT / f'{name}.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {TOP} {width} {BOTTOM - TOP}">{"".join(parts)}</svg>\n')


def fraunces():
    s = 40 / gen.cap('fraunces')
    x1, y1, x2, y2 = gen.bounds('fraunces', TEXT)
    glyphs, placed = gen.layout('fraunces', TEXT)
    parts = []
    for color, start, end in SPANS:
        pen = SVGPathPen(glyphs, ntos=lambda v: f'{v:.1f}'.rstrip('0').rstrip('.'))
        for g, x in placed[start:end]:
            glyphs[g].draw(TransformPen(pen, (s, 0, 0, -s, (x - x1) * s, 0)))
        parts.append(f'<path fill="{color}" d="{pen.getCommands()}"/>')
    box = f'0 {-y2 * s:.1f} {(x2 - x1) * s:.1f} {(y2 - y1) * s:.1f}'
    (OUT / '46-fraunces.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}">{"".join(parts)}</svg>\n')
    print('46-fraunces box', box)


if __name__ == '__main__':
    for args in LOGOTYPES:
        bitmap(*args)
    fraunces()
