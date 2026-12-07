# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools"]
# ///
import pathlib
import re
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

OUT = pathlib.Path(__file__).parent
ROOT = OUT.parents[2]
sys.path.insert(0, str(OUT.parent / 'round-2'))
from gen import kern  # noqa: E402

DIR = pathlib.Path.home() / 'Documents/fonts/graphicore Bitmap Font'
CREAM, TERRA, MUTED = '#f2ead3', '#e36140', '#a3a199'
PIXEL = 125
TOP, BOTTOM = -10 * PIXEL, 2 * PIXEL

LOGOTYPES = [
    ('30-square', '0-Medium', '0-Medium'),
    ('31-square-dotted', '0-Medium', '0-Light'),
    ('32-dot-matrix', '0-Light', '0-Light'),
    ('33-tiles', '3-Regular', '3-Regular'),
    ('34-halftone', '1-Regular', '1-Regular'),
    ('35-solid', '5-Medium', '5-Medium'),
    ('36-soft', '4-Medium', '4-Medium'),
    ('37-bold', '0-Bold', '0-Bold'),
]


def font(weight):
    f = TTFont(DIR / f'graphicoreBitmapFont{weight}.otf')
    return f, f.getGlyphSet(), f.getBestCmap()


def logotype(name, spam, live):
    fonts = {w: font(w) for w in {spam, live}}
    text = 'SPAM.live'
    f, glyphs, cmap = fonts[spam]
    names = [cmap[ord(c)] for c in text]
    x, placed = 0, []
    for i, g in enumerate(names):
        placed.append(x)
        x += glyphs[g].width + (kern(f, g, names[i + 1]) if i + 1 < len(names) else 0)
    right = 0
    parts = []
    for color, start, end, weight in ((CREAM, 0, 4, spam), (TERRA, 4, 5, spam), (MUTED, 5, 9, live)):
        _, gs, _ = fonts[weight]
        pen = SVGPathPen(gs, ntos=lambda v: f'{v:g}')
        bounds = BoundsPen(gs)
        for g, at in zip(names[start:end], placed[start:end]):
            gs[g].draw(TransformPen(pen, (1, 0, 0, -1, at, 0)))
            gs[g].draw(TransformPen(bounds, (1, 0, 0, 1, at, 0)))
        right = max(right, bounds.bounds[2])
        parts.append(f'<path fill="{color}" d="{pen.getCommands()}"/>')
    width = -(-int(right) // PIXEL) * PIXEL
    (OUT / f'{name}.svg').write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {TOP} {width} {BOTTOM - TOP}">{"".join(parts)}</svg>\n')


def from_app():
    logo = (ROOT / 'packages/ui/src/components/Logo.svelte').read_text()
    boxes = re.findall(r'viewBox="([^"]+)"', logo)
    paths = re.findall(r'fill="([^"]+)"\s+d="([^"]+)"', logo)
    colors = {'currentColor': CREAM, 'var(--terra)': TERRA, 'var(--muted-foreground)': MUTED}
    body = ''.join(f'<path fill="{colors[c]}" d="{d}"/>' for c, d in paths[:3])
    (OUT / 'fraunces.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{boxes[0]}">{body}</svg>\n')
    c, d = paths[3]
    (OUT / 'mark.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{boxes[1]}"><path fill="{colors[c]}" d="{d}"/></svg>\n')


if __name__ == '__main__':
    for args in LOGOTYPES:
        logotype(*args)
    from_app()
