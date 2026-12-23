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
runpy.run_path(str(folder / 'scripts' / 'build.py'))
(folder / 'art').mkdir(exist_ok=True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(folder / 'art' / f'{ident}.blend'), compress=True)
