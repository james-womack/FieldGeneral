"""Run asset-src/<id>/scripts/build.py and save art/<id>.blend, which overwrites the editable source.

blender -b --factory-startup -P asset-src/kit/run.py -- <id>
"""
import runpy
import sys
from pathlib import Path

import bpy

here = Path(__file__).resolve().parent
ident = sys.argv[sys.argv.index('--') + 1]
folder = here.parent / ident
sys.path.insert(0, str(here))
# Units with a detailed reference model keep it and get a second blend for the game.
game = folder / 'scripts' / 'build_game.py'
runpy.run_path(str(game if game.exists() else folder / 'scripts' / 'build.py'))
(folder / 'art').mkdir(exist_ok=True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(folder / 'art' / (f'{ident}-game.blend' if game.exists() else f'{ident}.blend')), compress=True)
