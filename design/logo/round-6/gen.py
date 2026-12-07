# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy", "contourpy", "fonttools", "pillow"]
# ///
import importlib.util
import json
import pathlib

OUT = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location('r5', OUT.parent / 'round-5/gen.py')
r5 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r5)
r5.OUT = OUT

DOCS = pathlib.Path.home() / 'Documents/fonts'
TUNERA = 'Ariel Martín Pérez, Tunera. SIL OFL 1.1.'
FONTS = [
    ('61-kobata', 'Kobata, Bold', DOCS / 'Kobata/Kobata-Bold.otf', TUNERA,
     'Only rectangles and circles on a 50-unit grid: a glitch look, near the pixel and dither textures.'),
    ('62-pescante', 'Pescante', DOCS / 'Pescante/Pescante-Normal.otf', TUNERA,
     'No curves. Flat-brush lettering from a warehouse, with dents in the inner angles.'),
    ('63-tanklager', 'Tanklager, Original', DOCS / 'Tanklager/Tanklager-Original.otf', TUNERA,
     'DIN and grotesk from a hand-painted oil-tank sign: industrial, with imperfections.'),
    ('64-tanklager-kompakt', 'Tanklager, Kompakt', DOCS / 'Tanklager/Tanklager-Kompakt.otf', TUNERA,
     'The narrow cut of Tanklager.'),
    ('65-format-1452', 'Format 1452', DOCS / 'Format 1452/Format_1452.otf', 'Frank Adebiaye, Velvetyne. SIL OFL 1.1.',
     'A modular DIN-like font with no optical corrections: a raw workbench look.'),
    ('66-steps-mono', 'Steps Mono', DOCS / 'Steps Mono/Steps-Mono.otf', 'Jean-Baptiste Morizot, Raphaël Bastide, Velvetyne. SIL OFL 1.1.',
     'A condensed monospace with no curves, only straight lines.'),
    ('67-sligoil', 'Sligoil Micro, Bold', DOCS / 'Sligoil/Sligoil-MicroBold.otf', 'Ariel Martín Pérez, Velvetyne. SIL OFL 1.1.',
     'A monospace with large ink traps, made for the interface of a video game.'),
    ('68-compagnon', 'Compagnon, Medium', DOCS / 'Compagnon/Compagnon-Medium.otf', 'Duhé, Pradine, Papon, Lozano, Riollier, Velvetyne. SIL OFL 1.1.',
     'A typewriter family: mechanical, with organic irregularity.'),
    ('69-necto-mono', 'Necto Mono', DOCS / 'Necto Mono/NectoMono-Regular.otf', 'Marco Condello, Collletttivo. SIL OFL 1.1.',
     'A low-contrast monospace with slanted terminals.'),
    ('70-reglo', 'Reglo, Bold', DOCS / 'Reglo/Reglo-Bold.otf', 'Sébastien Sanfilippo, Open Foundry. SIL OFL 1.1.',
     'A geometric bold sans, made for the Radio Panik identity.'),
]

if __name__ == '__main__':
    data = []
    for key, title, path, license, note in FONTS:
        lower = r5.logotype(path, 'spam.live', f'{key}-lower')
        upper = r5.logotype(path, 'SPAM.live', f'{key}-upper')
        data.append(dict(key=key, title=title, status='ofl', license=license, note=note, lower=lower, upper=upper))
    (OUT / 'data.js').write_text(f'const fonts = {json.dumps(data, ensure_ascii=False, indent=1)};\n')
