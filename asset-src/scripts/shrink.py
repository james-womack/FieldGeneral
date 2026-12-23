"""Store pictures with 256 colors, which is plenty for flat paint and a third of the size."""
import sys

from PIL import Image

for path in sys.argv[1:]:
    image = Image.open(path)
    if image.mode != 'P':
        image.convert('RGB').quantize(256, dither=Image.Dither.NONE).save(path, optimize=True)
