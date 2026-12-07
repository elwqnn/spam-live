# /// script
# requires-python = ">=3.11"
# dependencies = ["fonttools"]
# ///
import json
import pathlib
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

OUT = pathlib.Path(__file__).parent
sys.path.insert(0, str(OUT.parent / 'round-2'))
from gen import kern  # noqa: E402

HOME = pathlib.Path.home()
DOCS, LOCAL = HOME / 'Documents/fonts', HOME / '.local/share/fonts'
FK = DOCS / 'FK Trials'
CREAM, TERRA, MUTED = '#f2ead3', '#e36140', '#a3a199'
CAP = 40

OFL, TRIAL, PERSONAL = 'ofl', 'trial', 'personal'
FONTS = [
    ('50-flor', 'Flor de Ruina, Flor', DOCS / 'flor-des-ruina-main/fonts/otf/FlorDeRuina-Flor.otf', OFL,
     'Felipe Sanzana, Velvetyne. SIL OFL 1.1.', 'Each glyph is cut by cracks and growths: a texture inside the letters.'),
    ('51-semilla', 'Flor de Ruina, Semilla', DOCS / 'flor-des-ruina-main/fonts/otf/FlorDeRuina-Semilla.otf', OFL,
     'Felipe Sanzana, Velvetyne. SIL OFL 1.1.', 'The "seed" stage: a lighter, calmer texture.'),
    ('52-terminal', 'Terminal Grotesque', LOCAL / 'terminal-grotesque/terminal-grotesque.otf', OFL,
     'Raphaël Bastide, Velvetyne. SIL OFL 1.1, Reserved Font Name.', 'A raw pixel grotesque, drawn by hand.'),
    ('53-vg5000', 'VG5000', LOCAL / 'vg5000/VG5000-Regular.otf', OFL,
     'Justin Bihan, Velvetyne. SIL OFL 1.1.', 'Clean curves with pixel notches.'),
    ('54-raster-grotesk', 'FK Raster Grotesk, Blended', FK / 'FK Raster Grotesk Trial/FKRasterGroteskTrial-Blended.otf', TRIAL,
     'Florian Karsten Typefaces. Trial EULA (fonts.floriankarsten.com/eula): a paid license to ship.', 'A bitmap grotesque with smoothed steps: the dither, made type.'),
    ('55-raster-roman', 'FK Raster Roman Compact, Sharp', FK / 'FK Raster Roman Compact Trial/FKRasterRomanCompactTrial-Sharp.otf', TRIAL,
     'Florian Karsten Typefaces. Trial EULA: a paid license to ship.', 'A pixel serif, compact. Serif headings in bitmap form.'),
    ('56-roman-standard', 'FK Roman Standard, Bold', FK / 'FK Roman Standard Trial/FKRomanStandardTrial-Bold.otf', TRIAL,
     'Florian Karsten Typefaces. Trial EULA: a paid license to ship.', 'A sturdy serif with a slightly rough, organic cut.'),
    ('57-serrif-mono', 'Serrif Mono, Bold', DOCS / 'Serrif/Serrif Mono/SerrifMono-TRIAL-Bold.otf', TRIAL,
     'Displaay Type Foundry. Trial license (displaay.net/about/licenses): a paid license to ship.', 'A monospaced serif: workbench and typewriter.'),
    ('58-azeret-mono', 'Azeret Mono, Bold', DOCS / 'Azeret/Azeret Mono/AzeretMono-TRIAL-Bold.otf', TRIAL,
     'Displaay Type Foundry. Trial license: a paid license to ship.', 'A technical mono grotesque with a strong weight.'),
    ('59-mondwest', 'PP Mondwest', DOCS / 'Bitmap Font Pack - Free for Personal Use/PPMondwest-Regular.otf', PERSONAL,
     'Pangram Pangram Foundry. Free for personal use EULA (May 2021): a paid license to ship.', 'A bitmap serif with soft pixel curves.'),
    ('60-neuebit', 'PP NeueBit, Bold', DOCS / 'Bitmap Font Pack - Free for Personal Use/PPNeueBit-Bold.otf', PERSONAL,
     'Pangram Pangram Foundry. Free for personal use EULA: a paid license to ship.', 'A bold bitmap grotesque, very readable.'),
]


def cap_height(font, glyphs, cmap):
    pen = BoundsPen(glyphs)
    glyphs[cmap[ord('H')]].draw(pen)
    return pen.bounds[3]


def logotype(path, text, name):
    font = TTFont(path)
    glyphs, cmap = font.getGlyphSet(), font.getBestCmap()
    s = CAP / cap_height(font, glyphs, cmap)
    names = [cmap[ord(c)] for c in text]
    x, placed = 0, []
    for i, g in enumerate(names):
        placed.append(x)
        x += glyphs[g].width + (kern(font, g, names[i + 1]) if i + 1 < len(names) else 0)
    bounds = BoundsPen(glyphs)
    for g, at in zip(names, placed):
        glyphs[g].draw(TransformPen(bounds, (s, 0, 0, s, at * s, 0)))
    x1, y1, x2, y2 = bounds.bounds
    parts = []
    for color, start, end in ((CREAM, 0, 4), (TERRA, 4, 5), (MUTED, 5, 9)):
        pen = SVGPathPen(glyphs, ntos=lambda v: f'{v:.1f}'.rstrip('0').rstrip('.'))
        for g, at in zip(names[start:end], placed[start:end]):
            glyphs[g].draw(TransformPen(pen, (s, 0, 0, -s, at * s - x1, 0)))
        parts.append(f'<path fill="{color}" d="{pen.getCommands()}"/>')
    box = f'0 {-y2:.1f} {x2 - x1:.1f} {y2 - y1:.1f}'
    (OUT / f'{name}.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}">{"".join(parts)}</svg>\n')
    return round(y2 - y1, 1)


if __name__ == '__main__':
    data = []
    for key, title, path, status, license, note in FONTS:
        lower = logotype(path, 'spam.live', f'{key}-lower')
        upper = logotype(path, 'SPAM.live', f'{key}-upper')
        data.append(dict(key=key, title=title, status=status, license=license, note=note, lower=lower, upper=upper))
    (OUT / 'data.js').write_text(f'const fonts = {json.dumps(data, ensure_ascii=False, indent=1)};\n')
