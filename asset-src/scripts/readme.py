"""Write the README of each generated model from its game version and the notes in scripts/build.py.

The first docstring of build.py describes the model. An optional second string, assigned to nothing at
the end of the file, holds extra notes. Abrams, Howitzer and Raptor keep their own READMEs.
"""
import ast
import sys
from pathlib import Path

from manifest import MODELS, ROOT, read

NAMES = dict(sam='SAM', l2l_rockets='L2L Rockets', long_range_l2l_rockets='Long-range L2L Rockets', awacs='AWACS', hq='HQ',
             anti_air_machine_gunner='Anti-Air Machine Gunner')
WHAT = dict(clip='moved by clips', state='kept between clips', aim='turned by the game', fixed='marker')


def tree(doc, info, i=0, depth=0):
    node = doc['nodes'][i]
    name = node['name']
    kind = 'drawn mesh' if 'skin' in node else 'root, on the ground' if i == 0 else WHAT[info['roles'][name]] if name in info['roles'] else ''
    lines = [f"{'    ' * depth}{name:<{max(1, 28 - 4 * depth)}}{kind}".rstrip()]
    for c in node.get('children', []):
        lines += tree(doc, info, c, depth + 1)
    return lines


def write(ident):
    folder = ROOT / 'asset-src' / ident
    doc, _ = read(MODELS / f'{ident}.glb')
    info = doc['nodes'][0]['extras']['unit']
    source = ast.parse((folder / 'scripts' / 'build.py').read_text())
    texts = [n.value.value for n in source.body if isinstance(n, ast.Expr) and isinstance(n.value, ast.Constant) and isinstance(n.value.value, str)]
    title = NAMES.get(ident, ident.replace('_', ' ').capitalize())
    about = texts[0].split(':', 1)[1].strip() if ':' in texts[0] else texts[0]
    about = ' '.join(about.split())
    out = [f'# {title}', '', about[0].upper() + about[1:], '',
           f'![{title} in Bevy](art/{ident}-bevy.png)', '',
           f'[Editable Blender source](art/{ident}.blend) · [Game version](assets/models/{ident}.glb) · [Frames of every clip](art/{ident}-clips.png)', '',
           f'Drawn at scale {info["scale"]} on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the '
           + ('waterline' if info['domain'] == 'sea' else 'ground') + ' at zero.', '', '## Clips', '',
           '| Clip | Seconds | Loops | Notes |', '| --- | ---: | --- | --- |']
    lengths = {a['name']: max(doc['accessors'][s['input']]['max'][0] for s in a['samplers']) for a in doc['animations']}
    for c in info['clips']:
        notes = []
        if c.get('distance'):
            notes.append(f'{c["distance"]:g} model units per cycle')
        if c.get('shots') or c.get('shot'):
            notes.append('shots leave at ' + ', '.join(f'{s:g}' for s in c.get('shots', [c.get('shot')])) + ' s')
        if c.get('then'):
            notes.append(f'then loop `{c["then"]}`')
        out.append(f'| `{c["name"]}` | {lengths[c["name"]]:.2f} | {"yes" if c["loop"] else "no"} | {", ".join(notes)} |')
    out += ['', '## Nodes', '', '```text', *tree(doc, info), '```', '']
    if len(texts) > 1:
        out += [line.strip() for line in texts[1].strip().split('\n')] + ['']
    out += ['Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh ' + ident + '`. '
            '`asset-src/scripts/build.sh ' + ident + '` generates the blend again and overwrites changes made by hand. '
            'Shared conventions and the viewer are in the [asset notes](../README.md).', '']
    (folder / 'README.md').write_text('\n'.join(out))


for ident in sys.argv[1:]:
    write(ident)
