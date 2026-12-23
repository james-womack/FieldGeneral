"""Everything that bangs, clatters, hums and clicks, worked out from noise and tones."""
import sys

import numpy as np

from common import RATE, save

odd = np.random.default_rng(7)


def span(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def noise(seconds):
    return odd.normal(0, 1, int(seconds * RATE))


def band(sound, low, high):
    """Keeps what lies between two frequencies, with soft edges."""
    parts, at = np.fft.rfft(sound), np.fft.rfftfreq(len(sound), 1 / RATE)
    keep = 1 / (1 + (low / np.maximum(at, 1e-3)) ** 4) / (1 + (at / high) ** 4)
    return np.fft.irfft(parts * keep, len(sound))


def fall(seconds, half, attack=0.001):
    at = span(seconds)
    return np.minimum(at / attack, 1) * 0.5 ** (at / half)


def slide(seconds, start, end, half):
    """A tone that falls from one pitch to another."""
    at = span(seconds)
    return np.sin(2 * np.pi * np.cumsum(end + (start - end) * 0.5 ** (at / half)) / RATE)


def warm(sound, drive):
    return np.tanh(sound / np.abs(sound).max() * drive)


def mix(length, *parts):
    out = np.zeros(int(length * RATE))
    for at, loud, sound in parts:
        start = int(at * RATE)
        sound = sound[:max(0, len(out) - start)]
        out[start:start + len(sound)] += loud * sound / max(np.abs(sound).max(), 1e-9)
    out[-600:] *= np.linspace(1, 0, 600)
    return out


def room(sound, length=0.35, loud=0.25):
    tail = band(noise(length), 200, 4000) * fall(length, length / 6)
    size = len(sound) + len(tail)
    wet = np.fft.irfft(np.fft.rfft(sound, size) * np.fft.rfft(tail, size), size)
    dry = np.pad(sound, (0, len(tail)))
    return dry + wet / np.abs(wet).max() * np.abs(sound).max() * loud


def crack(low=300, high=7000, half=0.018, body=110):
    return mix(0.35, (0, 1, band(noise(0.3), low, high) * fall(0.3, half)),
               (0, 0.6, slide(0.2, body * 2.4, body, 0.02) * fall(0.2, 0.03)))


def burst(count, gap, **kind):
    shots = [(index * gap + odd.normal(0, 0.004) * (index > 0), 0.85 + 0.15 * odd.random(), crack(**kind))
             for index in range(count)]
    return room(mix(count * gap + 0.4, *shots))


def boom(seconds, deep, half):
    thump = slide(seconds, deep * 3.2, deep, 0.06) * fall(seconds, half * 1.3)
    blast = band(noise(seconds), 40, 1400) * fall(seconds, half)
    snap = band(noise(0.2), 600, 9000) * fall(0.2, 0.02)
    rumble = band(noise(seconds), 25, 190) * fall(seconds, half * 2.4, 0.08)
    return warm(mix(seconds, (0, 1, thump), (0, 0.8, blast), (0, 0.7, snap), (0.03, 0.8, rumble)), 2.2)


def ring(pitches, seconds, half):
    at = span(seconds)
    parts = [np.sin(2 * np.pi * pitch * at + odd.random() * 6) * fall(seconds, half * (0.5 + odd.random())) / (1 + index * 0.4)
             for index, pitch in enumerate(pitches)]
    return np.sum(parts, axis=0)


def clang(base, half=0.09):
    return ring([base * step for step in (1, 1.47, 2.09, 2.56, 3.83, 5.1)], 0.7, half)


def clatter(count, base):
    at, parts = 0.35, []
    for index in range(count):
        parts.append((at, 0.9 * 0.86 ** index, clang(base * odd.uniform(0.7, 1.5), 0.05)))
        parts.append((at, 0.4 * 0.86 ** index, band(noise(0.1), 100, 900) * fall(0.1, 0.02)))
        at += odd.uniform(0.06, 0.24)
    return room(mix(at + 0.7, *parts), loud=0.15)


def dirt():
    hits = [(index * 0.07, 1 - 0.08 * index, band(noise(0.16), 180, 1900) * fall(0.16, 0.022)) for index in range(6)]
    whine = slide(0.5, 2900, 1200, 0.2) * fall(0.5, 0.09, 0.01)
    return mix(0.95, *hits, (0.36, 0.22, whine))


def loop(seconds, low, high):
    """Noise that repeats without a seam."""
    size = int(seconds * RATE)
    at = np.fft.rfftfreq(size, 1 / RATE)
    out = np.fft.irfft(np.fft.rfft(noise(seconds)) * (at > low) * (at < high), size)
    return out / np.abs(out).max()


def turn(rate, sharp=1):
    """Two seconds of beating; `rate` in whole halves repeats without a seam."""
    return (0.5 + 0.5 * np.sin(2 * np.pi * rate * span(2))) ** sharp


def motor(base, rough):
    at = span(2)
    return warm(sum(np.sin(2 * np.pi * base * step * at + step * step) / step ** rough for step in range(1, 15)), 1.6)


def tracks(n):
    base = 31 - 4 * n
    out = motor(base, 0.8) * (0.65 + 0.35 * np.sin(np.pi * base * span(2))) + 0.35 * loop(2, 40, 900)
    for index in range(18 - 4 * n):
        tick = band(noise(0.05), 900, 5000) * fall(0.05, 0.008)
        out += np.roll(np.pad(tick, (0, len(out) - len(tick))), int(index / (9 - 2 * n) * RATE)) * 0.35
    return out


def wheels(n):
    return motor(52 + 9 * n, 1.1) * (0.8 + 0.2 * turn(13)) + 0.3 * loop(2, 300, 2600)


def jet(n):
    return loop(2, 180, 3800 - 900 * n) + 0.5 * loop(2, 60, 300) + 0.1 * np.sin(2 * np.pi * (1900 - 500 * n) * span(2))


def rotor(n):
    return (loop(2, 60, 700) + 0.4 * loop(2, 700, 3000)) * turn(11 - 2 * n, 3) + 0.25 * motor(88 - 15 * n, 1.2)


def ship(n):
    return motor(19 + 3 * n, 1) * (0.7 + 0.3 * turn(3)) * 0.7 + loop(2, 250, 2400) * (0.4 + 0.3 * turn(1))


def steps(n):
    out = np.zeros(2 * RATE)
    for index in range(5):
        for foot in range(3):
            step = band(noise(0.12), 120 + 60 * n, 1500 + 700 * n) * fall(0.12, 0.018, 0.004)
            start = int((index * 0.4 + 0.02 * foot + odd.uniform(0, 0.012)) * RATE)
            out[start:start + len(step)] += step * odd.uniform(0.6, 1)
    return out


def whoosh(low=300, high=5200):
    at = span(1.1)
    loud = np.minimum(at / 0.04, 1) * np.exp(-at * 3)
    return room(mix(1.1, (0, 1, band(noise(1.1), low, high) * loud), (0, 0.8, band(noise(0.25), 60, 700) * fall(0.25, 0.05))))


def torpedo(n):
    bubbles = [(odd.uniform(0.15, 1.2), odd.uniform(0.1, 0.4), slide(0.12, 300 + 60 * n, 900, 0.05) * fall(0.12, 0.03, 0.01))
               for _ in range(16)]
    return mix(1.5, (0, 1, band(noise(0.7), 80, 900) * fall(0.7, 0.13, 0.02)), *bubbles)


def wind():
    """Twelve seconds of a breezy field with a few birds, which repeat."""
    at = span(12)
    air = np.fft.rfft(noise(12))
    where = np.fft.rfftfreq(len(at), 1 / RATE)
    air = np.fft.irfft(air / np.maximum(where, 60) ** 0.9 * (where < 2400) * (where > 90), len(at))
    air = air / np.abs(air).max() * (0.6 + 0.25 * np.sin(2 * np.pi * at / 6) + 0.15 * np.sin(2 * np.pi * at / 4))
    for _ in range(7):
        start, high = odd.uniform(0.3, 10.8), odd.uniform(2600, 4300)
        for index in range(odd.integers(2, 6)):
            chirp = np.sin(2 * np.pi * np.cumsum(high + 700 * np.sin(np.linspace(0, 3.1, int(0.07 * RATE)))) / RATE)
            place = int((start + index * 0.12) * RATE)
            air[place:place + len(chirp)] += chirp * np.hanning(len(chirp)) * 0.09
    return air


def water():
    at = span(12)
    out = np.zeros(len(at))
    where = np.fft.rfftfreq(len(at), 1 / RATE)
    for low, high, turns, shift in ((150, 900, 3, 0), (400, 2600, 4, 2), (90, 400, 2, 1)):
        layer = np.fft.irfft(np.fft.rfft(noise(12)) * (where > low) * (where < high) / np.maximum(where, 100) ** 0.6, len(at))
        layer = layer / np.abs(layer).max()
        out += layer * (0.5 + 0.5 * np.sin(2 * np.pi * turns * at / 12 + shift)) ** 2
    return out


def tone(pitches, gap, half=0.06, rough=0.):
    parts = []
    for index, pitch in enumerate(pitches):
        at = span(0.5)
        sound = np.sin(2 * np.pi * pitch * at) + 0.35 * np.sin(4 * np.pi * pitch * at) + rough * np.sign(np.sin(2 * np.pi * pitch * at))
        parts.append((index * gap, 1, sound * fall(0.5, half, 0.004)))
    return mix(len(pitches) * gap + 0.45, *parts)


def click(pitch):
    return mix(0.12, (0, 1, band(noise(0.05), 700, 6000) * fall(0.05, 0.004)), (0, 0.8, slide(0.1, pitch * 1.6, pitch, 0.008) * fall(0.1, 0.014)))


def hammer(n):
    """A few blows on wood and steel, with a short pull of a saw between them."""
    blows = [(at, loud, mix(0.4, (0, 1, clang(620 + 90 * n, 0.035)), (0, 0.9, band(noise(0.1), 150, 1600) * fall(0.1, 0.012))))
             for at, loud in ((0, 0.8), (0.2, 1), (0.4, 0.7), (1.05, 0.9), (1.22, 1))]
    saw = band(noise(0.4), 900, 5200) * fall(0.4, 0.14, 0.12) * (0.6 + 0.4 * np.sin(2 * np.pi * 34 * span(0.4)))
    return room(mix(1.6, *blows, (0.6, 0.35, saw)), loud=0.15)


def weld(n):
    """Crackling sparks, then a ratchet."""
    arc = band(noise(0.9), 1400, 9000) * (odd.random(int(0.9 * RATE)) > 0.6) * (0.5 + 0.5 * np.sign(np.sin(2 * np.pi * (100 + 9 * n) * span(0.9))))
    clicks = [(0.95 + index * 0.055, 0.7, click(1500 - 90 * n)) for index in range(7)]
    return room(mix(1.5, (0, 0.55, arc * fall(0.9, 0.5, 0.05)), *clicks, (1.36, 0.5, clang(900, 0.05))), loud=0.12)


def fell():
    """An axe, then something heavy falls into the leaves."""
    chops = [(at, 1, band(noise(0.14), 220, 2600) * fall(0.14, 0.018)) for at in (0, 0.28, 0.56)]
    creak = slide(0.5, 210, 90, 0.2) * fall(0.5, 0.3, 0.1) * (0.5 + 0.5 * np.sin(2 * np.pi * 27 * span(0.5)))
    return room(mix(2.1, *chops, (0.7, 0.35, creak), (1.15, 0.9, band(noise(0.8), 60, 3200) * fall(0.8, 0.13, 0.03))), loud=0.2)


def rubble(n):
    stones = [(0.25 + index * odd.uniform(0.07, 0.11), 0.75 * 0.93 ** index, band(noise(0.18), 90, 1500) * fall(0.18, 0.025))
              for index in range(16)]
    return room(mix(2.6, (0, 1, boom(1.8, 34 + 4 * n, 0.22)), *stones), 0.8, 0.3)


def coins():
    drops = [(at, loud, ring([pitch, pitch * 1.51, pitch * 2.63], 0.5, 0.07))
             for at, loud, pitch in ((0, 0.8, 2100), (0.07, 1, 2500), (0.16, 0.8, 2250), (0.22, 0.7, 2800), (0.33, 0.6, 2400))]
    return mix(0.95, *drops)


def register():
    """An old cash register: two clicks, a drawer and its bell."""
    drawer = band(noise(0.25), 200, 2400) * fall(0.25, 0.1, 0.06)
    return mix(1.2, (0, 0.6, click(700)), (0.08, 0.6, click(900)), (0.14, 0.4, drawer), (0.3, 1, ring([2093, 4186, 5274], 0.8, 0.16)))


def gate():
    """A roller door goes up and a horn sends the new unit off."""
    roll = band(noise(0.7), 120, 1500) * (0.55 + 0.45 * np.sin(2 * np.pi * 19 * span(0.7))) * fall(0.7, 0.6, 0.08)
    at = span(0.3)
    horn = warm(np.sin(2 * np.pi * 311 * at) + np.sin(2 * np.pi * 392 * at), 1.5) * fall(0.3, 0.25, 0.015)
    return room(mix(1.7, (0, 0.8, roll), (0.7, 0.6, clang(260, 0.07)), (0.95, 0.55, horn[:int(0.12 * RATE)]), (1.12, 0.6, horn)), loud=0.15)


def door():
    """A hatch swings open and slams shut, with two boots on metal between."""
    boots = [(at, 0.45, clang(190, 0.03)) for at in (0.28, 0.42)]
    slam = mix(0.35, (0, 1, slide(0.25, 150, 60, 0.05) * fall(0.25, 0.05)), (0, 0.7, clang(240, 0.05)))
    return room(mix(1.2, (0, 0.5, clang(520, 0.03)), *boots, (0.62, 1, slam)), loud=0.12)


def upgrade():
    drill = motor(140, 0.9)[:int(0.55 * RATE)] * fall(0.55, 0.5, 0.05)
    return mix(1.9, (0, 0.45, drill), (0.58, 0.7, clang(700, 0.06)), (0.8, 0.9, tone([523, 659, 784, 1047], 0.09, 0.12)))


def pump():
    """A pump starts: two strokes and a gulp."""
    strokes = [(at, 0.8, mix(0.3, (0, 1, slide(0.25, 170, 70, 0.05) * fall(0.25, 0.06)), (0, 0.5, clang(330, 0.04)))) for at in (0, 0.34)]
    gulp = slide(0.4, 130, 330, 0.12) * fall(0.4, 0.12, 0.04)
    return room(mix(1.4, *strokes, (0.72, 0.9, gulp), (0.86, 0.6, gulp)), loud=0.15)


def flag():
    """A flag runs up and snaps in the wind, over a short drum roll."""
    roll = [(index * 0.045, 0.3 + 0.05 * index, band(noise(0.08), 180, 3800) * fall(0.08, 0.018)) for index in range(12)]
    snap = band(noise(0.2), 500, 5000) * fall(0.2, 0.03)
    return room(mix(1.5, *roll, (0.58, 1, snap), (0.6, 0.6, tone([392, 523], 0.12, 0.14))), loud=0.2)


def radar():
    """Three sweeps, each with a rising hum and a clear blip."""
    parts = []
    for index in range(3):
        hum = slide(0.45, 240, 620, 0.2) * fall(0.45, 0.3, 0.1)
        parts += [(index * 0.45, 0.3, hum), (index * 0.45 + 0.05, 0.9 - 0.2 * index, ring([1568, 3136], 0.4, 0.09))]
    return room(mix(1.8, *parts), 0.8, 0.35)


def sonar():
    """A submarine's ping, clear and long, that comes back faintly from far away."""
    def ping(loud):
        at = span(1.5)
        return (np.sin(2 * np.pi * 1180 * at) + 0.25 * np.sin(2 * np.pi * 2360 * at)) * fall(1.5, 0.22 * loud, 0.006)
    return room(mix(2.6, (0, 1, ping(1)), (0.75, 0.32, ping(0.8)), (1.35, 0.14, ping(0.7))), 1.2, 0.3)


def takeoff():
    """Engines run up and the aircraft is gone overhead."""
    at = span(1.7)
    up = np.minimum(at / 0.75, 1) ** 2 * np.minimum((1.7 - at) / 0.8, 1)
    whine = np.sin(2 * np.pi * np.cumsum(420 + 900 * np.minimum(at / 1.1, 1)) / RATE)
    return mix(1.7, (0, 1, band(noise(1.7), 160, 3600) * up), (0, 0.18, whine * up))


def touchdown():
    """Tires squeal twice, and the engines run down."""
    squeal = lambda high: band(noise(0.18), high, high * 1.5) * fall(0.18, 0.05, 0.01)
    run = band(noise(1.3), 120, 2200) * fall(1.3, 0.3, 0.12)
    return mix(1.6, (0.1, 1, run), (0.05, 0.6, squeal(1500)), (0.2, 0.45, squeal(1700)), (0.05, 0.5, slide(0.2, 120, 55, 0.05) * fall(0.2, 0.05)))


def bubbles(count, first, last, up):
    """Small round tones, each rising, at random moments."""
    return [(odd.uniform(first, last), odd.uniform(0.15, 0.5), slide(0.14, high, high * up, 0.05) * fall(0.14, 0.03, 0.01))
            for high in odd.uniform(180, 520, count)]


def dive():
    """Two calls of the klaxon, then air leaves the tanks."""
    at = span(0.34)
    horn = warm(np.sin(2 * np.pi * np.cumsum(230 + 190 * np.minimum(at / 0.2, 1)) / RATE) * (1 + 0.5 * np.sin(2 * np.pi * 47 * at)), 2) * fall(0.34, 0.3, 0.02)
    air = band(noise(1.3), 300, 3000) * fall(1.3, 0.35, 0.15)
    return room(mix(2.4, (0, 0.6, horn), (0.42, 0.6, horn), (0.8, 0.8, air), *bubbles(16, 1.0, 2.2, 0.6)), loud=0.2)


def rise():
    """Bubbles, and water that runs off the hull."""
    water = band(noise(1.4), 250, 3800) * np.hanning(int(1.4 * RATE))
    return mix(1.9, *bubbles(18, 0, 0.9, 1.8), (0.4, 0.9, water), (0.45, 0.5, slide(0.4, 60, 110, 0.1) * fall(0.4, 0.15, 0.08)))


def beach():
    """A wave breaks and the hull grinds over sand."""
    wave = band(noise(1.1), 200, 2600) * np.hanning(int(1.1 * RATE))
    sand = band(noise(0.8), 500, 2200) * (0.6 + 0.4 * np.sin(2 * np.pi * 23 * span(0.8))) * fall(0.8, 0.25, 0.05)
    return mix(1.7, (0, 0.8, wave), (0.5, 0.8, sand), (0.5, 0.7, slide(0.4, 95, 45, 0.08) * fall(0.4, 0.09)))


def splash(n):
    """A shell throws up a column of water, which rains down again."""
    rain = band(noise(1.3), 900, 6000) * np.minimum(span(1.3) / 0.35, 1) * fall(1.3, 0.28)
    return mix(1.7, (0, 1, boom(0.6, 44 + 6 * n, 0.07)), (0.02, 0.8, band(noise(0.7), 250, 2600) * fall(0.7, 0.13, 0.02)), (0.25, 0.4, rain))


def sink():
    """Steel groans, and the last air comes up."""
    at = span(1.5)
    groan = warm(np.sin(2 * np.pi * np.cumsum(92 - 26 * at / 1.5 + 5 * np.sin(2 * np.pi * 2.3 * at)) / RATE), 3) * fall(1.5, 0.6, 0.2)
    air = band(noise(1.8), 120, 1300) * fall(1.8, 0.6, 0.4)
    return room(mix(2.8, (0, 0.6, groan), (0.4, 0.7, air), *bubbles(30, 0.7, 2.6, 1.7)), 0.8, 0.25)


ALL = {
    'effect/rifle': lambda n: burst(3, 0.1, half=0.014 + 0.002 * n),
    'effect/machine-gun': lambda n: burst(8 + n, 0.066, half=0.016, body=90 + 8 * n),
    'effect/sniper': lambda n: room(crack(200, 9000, 0.03 + 0.005 * n, 80), 0.9, 0.5),
    'effect/cannon': lambda n: room(boom(1.1, 48 + 5 * n, 0.1), 0.7, 0.35),
    'effect/heavy-gun': lambda n: room(boom(1.8, 33 + 4 * n, 0.2), 1.0, 0.45),
    'effect/mortar': lambda n: room(mix(0.5, (0, 1, slide(0.4, 420 + 40 * n, 130, 0.04) * fall(0.4, 0.05)), (0, 0.5, band(noise(0.2), 100, 1800) * fall(0.2, 0.03)))),
    'effect/rocket': lambda n: whoosh(300 + 90 * n, 5200 + 700 * n),
    'effect/missile': lambda n: mix(1.4, (0, 1, whoosh(700, 7500)), (0, 0.5, boom(0.5, 60 + 8 * n, 0.06)), (0.05, 0.25, slide(1.2, 900, 1900 + 200 * n, 0.4) * fall(1.2, 0.25, 0.1))),
    'effect/torpedo': torpedo,
    'effect/dirt': lambda n: dirt(),
    'effect/shell': lambda n: room(boom(1.5, 42 + 5 * n, 0.15), 0.6, 0.3),
    'effect/mushroom': lambda n: room(boom(3.2, 30 + 3 * n, 0.42), 1.1, 0.4),
    'effect/wreck': lambda n: clatter(8 + n, 420 + 90 * n),
    'effect/kit': lambda n: clatter(3, 760 + 120 * n),
    'move/foot': steps,
    'move/tracked': tracks,
    'move/wheeled': wheels,
    'move/jet': jet,
    'move/rotor': rotor,
    'move/sea': ship,
    'environment/field': lambda n: wind(),
    'environment/water': lambda n: water(),
    'alert/sighting': lambda n: tone([740, 988], 0.11),
    'alert/capture': lambda n: tone([587, 440] * 3, 0.17, 0.08, 0.25),
    'alert/loss': lambda n: tone([330, 262, 196], 0.17, 0.1, 0.15),
    'alert/good': lambda n: tone([523, 659, 784], 0.1, 0.09),
    'alert/error': lambda n: tone([196, 185], 0.12, 0.05, 0.4),
    'alert/low-time': lambda n: tone([1175], 0.1, 0.03),
    'menu/move': lambda n: click(900),
    'menu/choose': lambda n: mix(0.3, (0, 1, click(420)), (0.03, 0.5, clang(1500, 0.02))),
    'menu/back': lambda n: click(260),
    'effect/build': hammer,
    'effect/built': lambda n: room(mix(1.4, (0, 1, clang(420, 0.08)), (0.16, 0.9, clang(560, 0.08)), (0.4, 0.8, tone([392, 523, 659], 0.09, 0.12))), loud=0.15),
    'effect/clear': lambda n: fell(),
    'effect/collapse': rubble,
    'effect/repair': weld,
    'effect/income': lambda n: coins(),
    'effect/order': lambda n: register(),
    'effect/deploy': lambda n: gate(),
    'effect/door': lambda n: door(),
    'effect/upgrade': lambda n: upgrade(),
    'effect/claim': lambda n: pump(),
    'effect/capture': lambda n: flag(),
    'effect/radar': lambda n: radar(),
    'effect/sonar': lambda n: sonar(),
    'effect/takeoff': lambda n: takeoff(),
    'effect/touchdown': lambda n: touchdown(),
    'effect/dive': lambda n: dive(),
    'effect/rise': lambda n: rise(),
    'effect/beach': lambda n: beach(),
    'effect/splash': splash,
    'effect/sink': lambda n: sink(),
    'effect/found': lambda n: tone([1319, 1319], 0.13, 0.05),
}
MANY = {'effect/rifle': 4, 'effect/machine-gun': 3, 'effect/sniper': 2, 'effect/cannon': 3, 'effect/heavy-gun': 3,
        'effect/mortar': 2, 'effect/rocket': 3, 'effect/missile': 2, 'effect/torpedo': 2, 'effect/dirt': 4, 'effect/shell': 4,
        'effect/splash': 3, 'effect/mushroom': 3, 'effect/wreck': 3, 'effect/kit': 3, 'effect/build': 3, 'effect/repair': 2, 'effect/collapse': 2}
MANY |= {name: 2 for name in ALL if name.startswith('move/')}

if __name__ == '__main__':
    for name, make in ALL.items():
        if sys.argv[1:] and not any(word in name for word in sys.argv[1:]):
            continue
        for index in range(MANY.get(name, 1)):
            save(f'{name}-{index + 1}' if name in MANY else name, make(index))
    print('effects done')
