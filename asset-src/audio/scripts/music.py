"""The marches and short pieces. Writes MIDI and plays it with fluidsynth.

Some are composed for this game. Others are new arrangements of tunes from before 1900, whose notes were
checked against old scores (see ../README.md); their countermelodies, bridges and variations are new.

A strain is a list of bars of two beats. Notes are `pitch:length` in eighths, and R is a rest."""
import pathlib
import random
import struct
import subprocess
import sys
import tempfile

from concurrent.futures import ThreadPoolExecutor

import numpy as np

from common import RATE, TOOLS, encode, loudness, read_wav, write_wav

TICKS = 480
STEPS = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)
TRUMPET, TROMBONE, TUBA, HORN, SAX, CLARINET, PICCOLO, WHISTLE, GLOCK, BASSOON = (
    56, 57, 58, 60, 65, 71, 72, 78, 9, 70)
KICK, SNARE, RIM, CRASH, SPLASH, RIDE = 36, 38, 37, 49, 55, 51
DRUMS = 9
# How far behind the melody each part plays, in decibels as the ear hears it. High ornaments stay lighter.
PARTS = dict(melody=0, counter=-4, ornament=-7, bass=-7, chords=-9, kick=-9, snare=-10, ride=-19, crash=-9)
# Within a part, those who double the leading trumpet stand a little behind it.
DOUBLES = {CLARINET: -4, SAX: -4, PICCOLO: -8, GLOCK: -9, BASSOON: -3}
SHAPES = {'': (0, 4, 7), 'm': (0, 3, 7), '7': (0, 4, 10), 'm7': (0, 3, 10), 'o': (0, 3, 6)}


def pitch(name):
    step, rest = STEPS[name[0]], name[1:]
    while rest[0] in '#b':
        step += 1 if rest[0] == '#' else -1
        rest = rest[1:]
    return step + 12 * (int(rest) + 1)


class Band:
    def __init__(self, tempo, seed):
        self.tempo, self.odd = tempo, random.Random(seed)
        # What each player of each part plays, to be heard and set by itself.
        self.players, self.at, self.off = {}, 0., 0.5
        # Where each strain starts, and how loud its melody is meant to be.
        self.strains, self.tunes = [[0., None]], 0
        self.speeds = [(0., tempo)]

    def channel(self, player, pan, part):
        key = (part, player, pan)
        if key not in self.players:
            # Nobody in a band is quite in tune.
            bend = 8192 + self.odd.randint(-260, 260)
            self.players[key] = [(0, 0, data) for data in (
                bytes([0xC0, player]), bytes([0xB0, 10, pan]), bytes([0xB0, 91, 58]), bytes([0xE0, bend & 127, bend >> 7]))]
        return key

    def note(self, channel, key, at, length, loud):
        late = self.odd.gauss(0, 0.012)
        loud = max(20, min(127, int(loud + self.odd.gauss(0, 5))))
        start = max(0, int((self.at + at + late) * TICKS))
        end = max(start + 20, int((self.at + at + late + length) * TICKS))
        number, events = 0, None
        if channel == DRUMS:
            part = {KICK: 'kick', 41: 'kick', 43: 'kick', 45: 'kick', SNARE: 'snare', RIM: 'snare', RIDE: 'ride'}.get(key, 'crash')
            number, events = DRUMS, self.players.setdefault((part, DRUMS, 64), [])
        else:
            events = self.players[channel]
        events.append((start, 2, bytes([0x90 | number, key, loud])))
        events.append((end, 1, bytes([0x80 | number, key, 0])))

    def speed(self, tempo):
        self.speeds.append((self.at, tempo))

    def seconds(self, until=None):
        until = self.at if until is None else until
        ends = [at for at, _ in self.speeds[1:]] + [self.at]
        return sum(max(0, min(end, until) - at) * 60 / tempo for (at, tempo), end in zip(self.speeds, ends))

    def tune(self, bars, players, loud, short=0.82, up=0, unit=1.):
        """`players` are (instrument, pan, octaves up)."""
        # The first tune of a strain is its melody.
        part = 'melody' if self.tunes == 0 else 'ornament' if {it[0] for it in players} <= {PICCOLO, GLOCK} else 'counter'
        self.tunes += 1
        if part == 'melody':
            self.strains[-1][1] = loud
        for player, pan, octave in players:
            channel, at = self.channel(player, pan, part), 0.
            for bar in bars:
                for word in bar.split():
                    name, length = word.split(':')
                    length = float(length) / 2 * unit
                    if name != 'R':
                        strong = 9 if at % 2 == 0 else 0
                        self.note(channel, pitch(name) + 12 * octave + up, at, length * short, loud + strong)
                    at += length

    def back(self, chords, loud, bass=True, pah=((HORN, 45), (TROMBONE, 84)), up=0):
        """Bass on the beat, chords after it."""
        for bar, chord in enumerate(chords):
            root = chord[:2] if chord[1:2] in ('#', 'b') else chord[:1]
            shape, low = SHAPES[chord[len(root):]], pitch(root + '2') + up
            low -= 12 if low > pitch('G2') else 0
            if bass:
                tuba = self.channel(TUBA, 64, 'bass')
                self.note(tuba, low, bar * 2, 0.55, loud + 10)
                fifth = low + (7 if low < pitch('C2') else -5)
                self.note(tuba, fifth, bar * 2 + 1, 0.5, loud + 2)
            for player, pan in pah:
                channel = self.channel(player, pan, 'chords')
                for step in shape:
                    key = low + 24 + step
                    key -= 12 if key > pitch('A4') else 0
                    for beat in (self.off, 1 + self.off):
                        self.note(channel, key, bar * 2 + beat, 0.28, loud - 14)

    def drums(self, bars, loud, light=False):
        for bar in range(bars):
            at = bar * 2
            for beat in (0, 1):
                self.note(DRUMS, KICK, at + beat, 0.3, loud + (8 if beat == 0 else -4))
            last = bar % 8 == 7
            off = self.off
            pattern = ((off, 0), (off / 2 + 0.5, -16), (1 + off, 0), (off / 2 + 1.5, -16)) if not last else tuple(
                (step / 8, step * 3 - 24) for step in range(4, 16))
            for beat, more in pattern:
                self.note(DRUMS, RIM if light and not last else SNARE, at + beat, 0.1, loud - 16 + more)
            if not light:
                for beat in (0, 1):
                    self.note(DRUMS, RIDE, at + beat, 0.4, loud - 34)
            if bar % 8 == 0 and not light:
                self.note(DRUMS, CRASH, at, 1.5, loud - 6)

    def roll(self, beats, loud):
        for step in range(int(beats * 8)):
            self.note(DRUMS, SNARE, step / 8, 0.1, loud - 34 + 34 * step / (beats * 8))

    def go(self, bars):
        self.at += bars * 2
        self.strains.append([self.at, None])
        self.tunes = 0

    def save(self, path, events):
        data, last = bytearray(), 0
        tempos = [(int(at * TICKS), -1, b'\xff\x51\x03' + int(60e6 / tempo).to_bytes(3, 'big')) for at, tempo in self.speeds]
        for at, _, message in sorted(tempos + events, key=lambda it: it[:2]):
            wait, last = at - last, at
            parts = [wait & 127]
            while wait := wait >> 7:
                parts.append(wait & 127 | 128)
            data += bytes(reversed(parts)) + message
        data += b'\x00\xff\x2f\x00'
        head = b'MThd' + struct.pack('>IHHH', 6, 0, 1, TICKS)
        path.write_bytes(head + b'MTrk' + struct.pack('>I', len(data)) + bytes(data))


CORNETS = ((TRUMPET, 40, 0), (TRUMPET, 58, 0), (CLARINET, 30, 0))
FULL = CORNETS + ((PICCOLO, 92, 1), (SAX, 76, 0))
LOW = ((TROMBONE, 84, 0), (TROMBONE, 72, 0), (BASSOON, 60, 0))


def boots_and_brass(band):
    """The menu: a bold parade march."""
    a = ['D5:1.5 Eb5:.5 F5:1 F5:1', 'Bb5:1.5 A5:.5 G5:1 F5:1', 'Eb5:1.5 F5:.5 G5:1 Eb5:1', 'C5:2 F5:2',
         'Eb5:1.5 F5:.5 G5:1 G5:1', 'A5:1.5 G5:.5 F5:1 Eb5:1', 'D5:1 F5:1 Bb5:1 F5:1', 'D5:3 R:1',
         'D5:1.5 Eb5:.5 F5:1 F5:1', 'Bb5:1.5 C6:.5 D6:1 Ab5:1', 'G5:1.5 Ab5:.5 Bb5:1 Eb6:1', 'Gb5:2 Bb5:2',
         'F5:1.5 G5:.5 F5:1 D5:1', 'C5:1 D5:.5 Eb5:.5 F5:1 A5:1', 'Bb5:1 F5:.5 F5:.5 Bb5:1 D6:1', 'Bb5:2 R:2']
    a_chords = 'Bb Bb F7 F7 F7 F7 Bb Bb Bb Bb7 Eb Ebm Bb F7 Bb Bb'.split()
    b = ['G3:1 Bb3:1 D4:2', 'D4:.5 C4:.5 Bb3:1 G3:2', 'F#3:1 A3:1 D4:2', 'D4:.5 C4:.5 A3:1 F#3:2',
         'F#3:1 A3:1 C4:2', 'Eb4:.5 D4:.5 C4:1 A3:2', 'Bb3:1 D4:1 G4:1 D4:1', 'G4:3 R:1',
         'Eb4:1 C4:1 Eb4:1 G4:1', 'F4:1 Eb4:1 C4:2', 'D4:1 Bb3:1 D4:1 G4:1', 'F4:1 D4:1 Bb3:2',
         'E4:1 C4:1 E4:1 G4:1', 'Bb4:1 G4:1 E4:2', 'F4:1 A4:1 C5:1 A4:1', 'F4:2 R:2']
    b_chords = 'Gm Gm D7 D7 D7 D7 Gm Gm Cm Cm Gm Gm C7 C7 F7 F7'.split()
    answer = ['R:4', 'R:2 D5:.5 D5:.5 G5:1', 'R:4', 'R:2 D5:.5 D5:.5 F#5:1', 'R:4', 'R:2 C5:.5 C5:.5 F#5:1',
              'R:4', 'R:1 G5:.5 G5:.5 G5:2'] * 2
    trio = ['G4:3 Ab4:1', 'Bb4:4', 'D5:3 C5:1', 'Bb4:4', 'Ab4:3 Bb4:1', 'C5:2 D5:2', 'Eb5:3 D5:1', 'Bb4:4',
            'G4:3 Ab4:1', 'Bb4:2 Db5:2', 'C5:3 Eb5:1', 'Ab4:4', 'G4:2 Bb4:2', 'F4:2 D5:2', 'Eb5:4', 'Eb5:2 R:2']
    trio_chords = 'Eb Eb Bb7 Bb7 Bb7 Bb7 Eb Eb Eb Eb7 Ab Fm Eb Bb7 Eb Eb'.split()
    birds = ['Eb6:.5 F6:.5 G6:.5 F6:.5 Eb6:1 Bb5:1', 'G6:.5 F6:.5 Eb6:.5 D6:.5 Eb6:2',
             'F6:.5 G6:.5 Ab6:.5 G6:.5 F6:1 D6:1', 'Bb5:.5 C6:.5 D6:.5 Eb6:.5 F6:2'] * 2
    birds += birds[:2] + ['C6:.5 D6:.5 Eb6:.5 F6:.5 Ab6:2', 'C6:.5 Bb5:.5 Ab5:.5 C6:.5 F6:2',
                          'G6:.5 F6:.5 Eb6:1 Bb5:2', 'D6:.5 Eb6:.5 F6:.5 G6:.5 Ab6:1 F6:1', 'Eb6:1 Bb5:1 G6:1 Bb5:1',
                          'Eb6:2 R:2']
    band.tune(['F4:1 F4:.5 F4:.5 Bb4:1 F4:1', 'D5:1 D5:.5 D5:.5 F5:2', 'G5:1 F5:1 Eb5:1 C5:1', 'F5:1 F4:.5 F4:.5 F4:2'],
              CORNETS + LOW, 104)
    band.roll(8, 92)
    band.note(DRUMS, CRASH, 0, 2, 100)
    band.go(4)
    for part in 'aaba':
        if part == 'a':
            band.tune(a, FULL, 98)
            band.back(a_chords, 88)
        else:
            band.tune(b, LOW, 112)
            band.tune(answer, CORNETS, 88, 0.6)
            band.back(b_chords, 84, pah=((HORN, 45),))
        band.drums(16, 96)
        band.go(16)
    for loud in (False, True):
        players = FULL if loud else ((CLARINET, 40, 0), (HORN, 70, 0))
        band.tune(trio, players, 104 if loud else 82, 0.96)
        if loud:
            band.tune(birds, ((PICCOLO, 96, 0), (GLOCK, 20, 0)), 84, 0.7)
        band.back(trio_chords, 92 if loud else 70)
        band.drums(16, 100 if loud else 74, light=not loud)
        band.go(16)
    band.tune(['Eb5:1 Bb4:.5 Bb4:.5 Eb5:1 G5:1', 'Bb5:2 Eb5:1 R:1'], CORNETS + LOW, 112, 0.6)
    band.back(['Eb', 'Eb'], 96)
    band.note(DRUMS, CRASH, 3, 2, 108)
    band.note(DRUMS, KICK, 3, 1, 112)
    band.go(3)


def long_road_home(band):
    """A match: whistled on the way, with light drums."""
    a = ['D5:1 B4:.5 C5:.5 D5:1 B4:1', 'E5:1.5 D5:.5 D5:2', 'E5:1 C5:.5 D5:.5 E5:1 G5:1', 'D5:4',
         'D5:1 B4:.5 C5:.5 D5:1 G5:1', 'F#5:1 E5:1 B4:2', 'C#5:1 D5:.5 E5:.5 C#5:1 A4:1', 'D5:3 R:1',
         'D5:1 B4:.5 C5:.5 D5:1 B4:1', 'E5:1.5 D5:.5 D5:2', 'E5:1 C5:.5 D5:.5 E5:1 G5:1', 'D5:4',
         'E5:1 F#5:1 G5:1 E5:1', 'D5:1.5 B4:.5 G4:2', 'A4:1 B4:.5 C5:.5 B4:1 A4:1', 'G4:3 R:1']
    a_chords = 'G G C G G Em A7 D7 G G C G C G D7 G'.split()
    b = ['E4:3 G4:1', 'C5:2 G4:2', 'B4:3 A4:1', 'G4:4', 'F#4:3 A4:1', 'C5:2 A4:2', 'B4:2 D5:2', 'F5:4',
         'E5:3 D5:1', 'C5:2 E5:2', 'D5:3 B4:1', 'G#4:2 B4:2', 'C#5:2 E5:2', 'C5:2 A4:2', 'G4:4', 'G4:2 R:2']
    b_chords = 'C C G G D7 D7 G G7 C C G E7 A7 D7 G G'.split()
    band.drums(4, 72, light=True)
    band.go(4)
    turns = [(a, a_chords, ((WHISTLE, 64, 1),), 74, True), (a, a_chords, ((PICCOLO, 88, 1), (CLARINET, 40, 0)), 80, True),
             (b, b_chords, ((HORN, 70, 0), (CLARINET, 40, 0)), 84, True), (a, a_chords, FULL[:4], 84, False),
             (b, b_chords, ((TROMBONE, 84, 0), (HORN, 64, 0), (SAX, 50, 0)), 88, False),
             (a, a_chords, ((WHISTLE, 64, 1), (GLOCK, 24, 1)), 74, True)]
    for tune, chords, players, loud, light in turns:
        band.tune(tune, players, loud, 0.93 if tune is b else 0.85)
        band.back(chords, loud - 12)
        band.drums(16, loud - 4, light)
        band.go(16)
    band.tune(['G4:1 R:1 D5:1 R:1', 'G5:2 R:2'], ((WHISTLE, 64, 1),), 74)
    band.go(3)


def supply_line_stroll(band):
    """A match: a fat tuba out for a walk."""
    a = ['F2:1 A2:1 C3:1 A2:1', 'F3:1.5 E3:.5 D3:1 C3:1', 'E2:1 G2:1 C3:1 G2:1', 'Bb2:1.5 A2:.5 G2:2',
         'E2:1 G2:1 Bb2:1 G2:1', 'C3:1 D3:.5 C3:.5 Bb2:1 G2:1', 'A2:1 C3:1 F3:1 C3:1', 'A2:2 F2:1 R:1',
         'Bb2:1 D3:1 F3:1 D3:1', 'G3:1.5 F3:.5 D3:2', 'A2:1 C3:1 F3:1 C3:1', 'F#3:1.5 E3:.5 D3:2',
         'G2:1 B2:1 D3:1 F3:1', 'E3:1 C3:.5 D3:.5 E3:1 C3:1', 'F3:1 C3:1 A2:1 C3:1', 'F2:2 R:2']
    b = ['C5:2 A4:2', 'C5:1 D5:1 F5:2', 'E5:2 C5:2', 'D5:1 C5:1 Bb4:2', 'Bb4:2 G4:2', 'Bb4:1 C5:1 E5:2', 'F5:2 C5:2',
         'A4:4', 'D5:2 F5:2', 'G5:1 F5:1 D5:2', 'C5:2 F5:2', 'A5:1 F#5:1 D5:2', 'F5:2 D5:2', 'E5:1 D5:1 C5:2',
         'A4:1 C5:1 F5:2', 'F5:2 R:2']
    chords = 'F F C7 C7 C7 C7 F F Bb Bb F D7 G7 C7 F F'.split()
    pah = ((CLARINET, 40), (HORN, 84))
    band.back(['F'] * 4, 66, pah=pah)
    band.go(4)
    tuba = ((TUBA, 64, 0), (BASSOON, 56, 1))
    for over in (None, ((CLARINET, 36, 0), (GLOCK, 96, 1)), ((TRUMPET, 44, 0), (SAX, 80, 0)), None,
                 ((PICCOLO, 92, 1), (CLARINET, 40, 0), (HORN, 70, 0))):
        band.tune(a, tuba, 98, 0.72)
        if over:
            band.tune(b, over, 76, 0.9)
        band.back(chords, 68, bass=False, pah=pah)
        band.drums(16, 72, light=True)
        band.go(16)
    band.tune(['C3:1 F3:1 R:2', 'F2:2 R:2'], tuba, 104, 0.6)
    band.go(3)


def words(bars):
    return [[(name, float(length)) for name, length in (word.split(':') for word in bar.split())] for bar in bars]


def spell(bars):
    return [' '.join(f'{name}:{length:g}' for name, length in bar) for bar in bars]


def bugled(bars):
    """Long notes become bugle calls."""
    return spell([[part for name, length in bar for part in
                   ([(name, 1), (name, .5), (name, .5)] + [(name, length - 2)] * (length > 2) if length >= 2 and name != 'R'
                    else [(name, length)])] for bar in words(bars)])


def skipping(bars):
    """Even pairs become long and short."""
    out = []
    for bar in words(bars):
        new, at = [], 0
        while at < len(bar):
            if at + 1 < len(bar) and bar[at][1] == bar[at + 1][1] == 1:
                new += [(bar[at][0], 1.5), (bar[at + 1][0], .5)]
                at += 2
            else:
                new.append(bar[at])
                at += 1
        out.append(new)
    return spell(out)


def fluttering(bars, scale):
    """Each eighth gets the note above it in the scale: the piccolo showing off."""
    ladder = [f'{step}{octave}' for octave in (4, 5, 6) for step in scale.split()]
    ladder.sort(key=pitch)
    out = []
    for bar in words(bars):
        new = []
        for name, length in bar:
            above = next((step for step in ladder if name != 'R' and pitch(step) > pitch(name)), name)
            new += [(name, .5), (above, .5)] if length == 1 and name != 'R' else [(name, length)]
        out.append(new)
    return spell(out)


def yankee_rolls_out(band):
    """USA: Yankee Doodle (1700s) with When Johnny Comes Marching Home (1863) in the middle."""
    a = ['Eb5:1 Eb5:1 F5:1 G5:1', 'Eb5:1 G5:1 F5:1 Bb4:1', 'Eb5:1 Eb5:1 F5:1 G5:1', 'Eb5:2 D5:1 Bb4:1',
         'Eb5:1 Eb5:1 F5:1 G5:1', 'Ab5:1 G5:1 F5:1 Eb5:1', 'D5:1 Bb4:1 C5:1 D5:1', 'Eb5:2 Eb5:2']
    b = ['C5:1.5 D5:.5 C5:1 Bb4:1', 'C5:1 D5:1 Eb5:1 C5:1', 'Bb4:1.5 C5:.5 Bb4:1 Ab4:1', 'G4:2 Bb4:2',
         'C5:1.5 D5:.5 C5:1 Bb4:1', 'C5:1 D5:1 Eb5:1 C5:1', 'Bb4:1 Eb5:1 D5:1 F5:1', 'Eb5:2 Eb5:2']
    a_chords, b_chords = 'Eb Bb7 Eb Bb7 Eb Ab Bb7 Eb'.split(), 'Ab Ab Eb Eb Ab Ab Bb7 Eb'.split()
    slide = ['Eb3:3 F3:1', 'G3:2 D3:2', 'Eb3:3 G3:1', 'Bb3:4', 'G3:3 Bb3:1', 'C4:2 Ab3:2', 'F3:2 Bb3:2', 'Eb3:2 R:2']
    johnny = ['D4:1 G4:1 G4:1 G4:2 A4:1', 'Bb4:2 A4:1 Bb4:2 G4:1', 'F4:5 D4:1', 'F4:5 D4:1',
              'D4:1 G4:1 G4:1 G4:2 A4:1', 'Bb4:2 A4:1 Bb4:2 C5:1', 'D5:5 Bb4:1', 'D5:4 A4:1 C5:1',
              'D5:2 D5:1 D5:1 C5:1 Bb4:1', 'C5:2 C5:1 C5:2 A4:1', 'Bb4:2 Bb4:1 Bb4:1 A4:1 G4:1', 'A4:2 A4:1 A4:1 Bb4:1 C5:1',
              'D5:3 C5:3', 'Bb4:3 A4:3', 'D4:1 G4:1 G4:1 G4:2 F#4:1', 'G4:5 R:1']
    johnny_chords = 'Gm Gm Bb Bb Gm Gm Bb Bb Bb F Gm D7 Gm D7 Gm Gm'.split()
    hurrah = ['R:6', 'R:6', 'R:3 D5:1 D5:1 D5:1', 'D5:3 R:3', 'R:6', 'R:6', 'R:3 F5:1 F5:1 F5:1', 'F5:3 R:3'] + ['R:6'] * 6 + ['R:6', 'R:3 G5:3']
    band.roll(4, 80)
    band.go(2)
    for tune, chords, players, loud in ((a, a_chords, ((WHISTLE, 64, 1),), 78), (skipping(a), a_chords, CORNETS, 88),
                                        (b, b_chords, FULL, 90)):
        band.tune(tune, players, loud)
        band.back(chords, loud - 10)
        band.drums(8, loud - 6, light=loud < 80)
        band.go(8)
    band.off = 2 / 3
    for again in (False, True):
        band.tune(johnny, ((HORN, 70, 0), (CLARINET, 40, 0)) if not again else CORNETS + LOW, 84 + 14 * again, 0.9, unit=2 / 3)
        if again:
            band.tune(hurrah, ((TRUMPET, 96, 0), (PICCOLO, 92, 1)), 92, unit=2 / 3)
        band.back(johnny_chords, 74 + 12 * again)
        band.drums(16, 78 + 12 * again, light=not again)
        band.go(16)
    band.off = 0.5
    # Home in a brighter key, with a trombone line that is new.
    for tune, chords in ((bugled(a), a_chords), (b, b_chords), (fluttering(a, 'Eb F G Ab Bb C D'), a_chords)):
        band.tune(tune, FULL, 94, up=2)
        band.tune(slide, LOW, 100, 0.98, up=2)
        band.back(chords, 86, up=2)
        band.drums(8, 94)
        band.go(8)
    band.tune(['F5:1 C5:.5 C5:.5 D5:1 C5:1', 'R:2 E5:1 F5:1'], CORNETS + LOW, 108, 0.6)
    band.go(3)


def kalinka_express(band):
    """Russia: Kalinka (Larionov, 1860), which speeds up as it must."""
    a = ['D5:2 B4:1 C5:1', 'D5:2 B4:1 C5:1', 'D5:2 C5:1 B4:1', 'A4:2 E5:1 E5:1',
         'D5:1 D5:1 B4:1 C5:1', 'D5:2 B4:1 C5:1', 'D5:2 C5:1 B4:1', 'A4:2 E5:2']
    a_chords = 'E7 E7 E7 Am E7 E7 E7 Am'.split()
    verse = ['E5:2 G5:2', 'F5:2 E5:1 D5:1', 'C5:4', 'G4:4'] * 2 + ['A4:2 A4:1 B4:1', 'D5:1 C5:1 B4:1 A4:1', 'G4:2 F4:2', 'E4:4']
    verse_chords = 'C G7 C G C G7 C G F Dm C E7'.split()
    under = ['R:4', 'R:4', 'E4:1 G4:1 C5:1 G4:1', 'B4:1 A4:1 G4:2'] * 2 + ['F4:4', 'D4:4', 'E4:2 D4:2', 'G#4:1 B4:1 E5:2']
    bear = ['A2:1 R:1 A2:1 R:1', 'E3:1.5 D3:.5 C3:1 B2:1', 'A2:1 C3:1 E3:1 C3:1', 'B2:2 E2:2',
            'D3:1 R:1 D3:1 R:1', 'F3:1.5 E3:.5 D3:1 C3:1', 'B2:1 G#2:1 E2:1 G#2:1', 'A2:2 R:2']
    bear_chords = 'Am Am Am E7 Dm Dm E7 Am'.split()
    band.tune(['E3:2 E4:2', 'E4:2 E5:2'], LOW, 84, 0.95)
    band.go(2)
    for tempo in (92, 108, 126):
        band.speed(tempo)
        band.tune(a, LOW if tempo < 100 else CORNETS, 90)
        band.back(a_chords, 80)
        band.drums(8, 78, light=True)
        band.go(8)
    band.speed(96)
    for again in (False, True):
        band.tune(verse, ((HORN, 70, 0), (CLARINET, 40, 0)) if not again else ((TRUMPET, 50, 0), (SAX, 76, 0)), 84, 0.97)
        band.tune(under, ((BASSOON, 60, 0), (TROMBONE, 84, 0)), 74, 0.9)
        band.back(verse_chords, 68)
        band.drums(12, 68, light=True)
        band.go(12)
    # A new dance for the tuba, who has waited long enough.
    band.speed(112)
    for again in (False, True):
        band.tune(bear, ((TUBA, 64, 0), (TROMBONE, 84, 0)), 108, 0.6)
        if again:
            band.tune(['R:2 E5:.5 E5:.5 A5:1', 'R:4', 'R:2 C6:.5 B5:.5 A5:1', 'R:4', 'R:2 D5:.5 D5:.5 F5:1', 'R:4',
                       'E5:.5 F5:.5 G#5:.5 B5:.5 E6:2', 'A5:2 E5:2'], ((PICCOLO, 92, 0), (CLARINET, 40, 0)), 84, 0.7)
        band.back(bear_chords, 76, bass=False)
        band.drums(8, 84, light=not again)
        band.go(8)
    for index, tempo in enumerate((116, 132, 148)):
        band.speed(tempo)
        band.tune([a, bugled(a), fluttering(a, 'A B C D E F G#')][index], FULL + LOW, 98, 0.7)
        band.back(a_chords, 90)
        band.drums(8, 98)
        band.go(8)
    band.tune(['A4:1 E5:1 A5:1 R:1'], FULL + LOW, 116, 0.6)
    band.go(3)


def jasmine_parade(band):
    """China: Mo Li Hua, the jasmine flower (1700s), out of the garden and onto the parade ground."""
    a = ['B4:2 B4:1 D5:1', 'E5:1 G5:1 G5:1 E5:1', 'D5:2 D5:1 E5:1', 'D5:4'] * 2
    b = ['D5:2 D5:2', 'D5:2 B4:1 D5:1', 'E5:2 E5:2', 'D5:4', 'B4:2 A4:1 B4:1', 'D5:2 B4:1 A4:1', 'G4:2 G4:1 A4:1', 'G4:4']
    c = ['B4:1 A4:1 G4:1 B4:1', 'A4:3 B4:1', 'D5:2 E5:1 G5:1', 'D5:4', 'A4:2 B4:1 D5:1', 'A4:1 B4:1 G4:1 E4:1', 'D4:4', 'D4:2 R:2']
    d = ['E4:2 E4:1 G4:1', 'A4:3 B4:1', 'G4:1 A4:1 G4:1 E4:1', 'D4:4', 'E4:2 E4:1 G4:1', 'A4:3 B4:1', 'G4:1 A4:1 G4:1 E4:1', 'G4:4']
    a_chords = 'G C G G G C G G'.split()
    b_chords, c_chords, d_chords = 'G G C G Em D7 C G'.split(), 'G D7 G G D7 Em D7 D7'.split(), 'C D7 Em D7 C D7 C G'.split()
    gate = ['G4:1 G4:.5 G4:.5 D5:2', 'E5:1 D5:1 B4:2', 'A4:1 A4:.5 A4:.5 E5:2', 'D5:1 B4:1 A4:2',
            'G4:1 A4:1 B4:1 D5:1', 'E5:1.5 G5:.5 E5:1 D5:1', 'B4:1 D5:1 A4:1 B4:1', 'G4:2 G5:2']
    gate_chords = 'G Em Am D7 G C D7 G'.split()
    for step in range(3):
        band.note(DRUMS, 41, step, 0.5, 96)
        band.note(DRUMS, 52, step * 2, 1.5, 84 - 14 * step)
    band.go(3)
    strains = ((a, a_chords), (b, b_chords), (c, c_chords), (d, d_chords))
    for tune, chords in strains:
        band.tune(tune, ((WHISTLE, 64, 1), (GLOCK, 24, 0)), 78, 0.92)
        band.back(chords, 64)
        band.drums(8, 66, light=True)
        band.go(8)
    # New: the parade reaches the gate.
    for again in (False, True):
        band.tune(gate, CORNETS + LOW, 100, 0.7)
        band.back(gate_chords, 86)
        band.drums(8, 92)
        for beat in range(0, 16, 2):
            band.note(DRUMS, 41 if beat % 4 else 45, beat, 0.4, 92)
        band.note(DRUMS, 52, 0, 2, 92)
        band.go(8)
    for index, (tune, chords) in enumerate(strains):
        band.tune([skipping, bugled, bugled, skipping][index](tune), CORNETS + ((SAX, 76, 0),), 94, up=2)
        band.tune(fluttering(tune, 'G A B D E'), ((PICCOLO, 92, 1),), 78, 0.7, up=2)
        band.back(chords, 84, up=2)
        band.drums(8, 92)
        band.go(8)
    band.tune(['A4:1 E5:1 A5:2'], FULL, 108, 0.7)
    band.note(DRUMS, 52, 1, 3, 104)
    band.go(3)


def miyasan_steps_up(band):
    """Japan: Miyasan (1868), the first marching song of its modern army."""
    a = ['D5:1 D5:1 D5:1 C5:1', 'A4:1 A4:1 A4:1 F4:1', 'G4:2 C5:1 C5:1', 'A4:2 A4:1 F4:1', 'G4:1 G4:1 C5:1 C5:1',
         'A4:1 A4:1 G4:1 F4:1', 'G4:1 A4:1 G4:1 E4:1', 'D4:2 D4:1 E4:1', 'G4:2 G4:1 E4:1', 'G4:1 A4:1 G4:1 E4:1', 'D4:4']
    a_chords = 'Dm F C F C F C Dm C Am Dm Dm'.split()
    gap = ['D5:1 A4:.5 A4:.5 D5:2']
    bridge = ['F4:3 G4:1', 'A4:2 C5:2', 'D5:3 C5:1', 'A4:4', 'Bb4:3 A4:1', 'G4:2 D5:2', 'C5:2 A4:1 G4:1', 'A4:4',
              'F4:3 G4:1', 'A4:2 C5:2', 'F5:3 D5:1', 'C5:4', 'D5:2 Bb4:2', 'A4:2 G4:2', 'E4:2 C#5:2', 'D5:4']
    bridge_chords = 'F F Dm Dm Bb Gm C7 F F F Dm F Bb Gm A7 Dm'.split()
    feet = ['D3:1 R:1 A2:1 R:1', 'F3:1 E3:.5 F3:.5 A3:1 F3:1', 'C3:1 R:1 G2:1 R:1', 'F3:1 A3:1 C4:1 A3:1'] * 3

    def drum(bars, loud):
        for bar in range(bars):
            for beat, more in ((0, 0), (0.75, -18), (1, -6), (1.5, -14)):
                band.note(DRUMS, 41 if beat < 1 else 43, bar * 2 + beat, 0.4, loud + more)
    drum(4, 92)
    band.go(4)
    band.tune(a, ((WHISTLE, 64, 1),), 80)
    band.tune(['R:4'] * 11 + gap, CORNETS, 80, 0.6)
    drum(12, 84)
    band.back(a_chords, 62, pah=((HORN, 45),))
    band.go(12)
    band.tune(skipping(a) + gap, CORNETS, 92)
    band.tune(feet, LOW, 88, 0.7)
    band.back(a_chords, 80)
    band.drums(12, 84)
    band.go(12)
    # New: a broad song in the major before the last charge.
    for again in (False, True):
        band.tune(bridge, ((HORN, 70, 0), (SAX, 50, 0)) if not again else CORNETS + ((TROMBONE, 84, 0),), 84 + 10 * again, 0.97)
        if again:
            band.tune(fluttering(['A5:1 C6:1 A5:1 F5:1', 'R:4'] * 8, 'D E F G A Bb C'), ((PICCOLO, 92, 0),), 74, 0.7)
        band.back(bridge_chords, 70 + 10 * again)
        band.drums(16, 72 + 14 * again, light=not again)
        band.go(16)
    band.speed(126)
    for tune in (bugled(a), fluttering(a, 'D E F G A C')):
        band.tune(tune + gap, FULL, 98, 0.75, up=2)
        band.back(a_chords, 88, up=2)
        band.drums(12, 94)
        drum(12, 88)
        band.go(12)
    band.tune(['E5:1 B4:.5 B4:.5 E5:2'], FULL + LOW, 112, 0.6)
    drum(1, 110)
    band.go(3)


def tenors(chords, up=0):
    """A new line under a tune: the trombones climb through each chord and lean into the next."""
    out = []
    for index, chord in enumerate(chords):
        root = chord[:2] if chord[1:2] in ('#', 'b') else chord[:1]
        low = pitch(root + '3') - (12 if pitch(root + '3') > pitch('G3') else 0) + up
        first, second, third = (low + step for step in SHAPES[chord[len(root):]])
        keys = [(second, 2), (third, 2)] if index % 2 == 0 else [(third, 1.5), (second, .5), (first, 2)]
        out.append(' '.join(f'{"C C# D D# E F F# G G# A A# B".split()[key % 12]}{key // 12 - 1}:{length:g}' for key, length in keys))
    return out


def tipperary_tramp(band):
    """Britain: It's a Long Way to Tipperary (Judge, 1912) and Colonel Bogey (Ricketts, 1914)."""
    a = ['F4:4', 'F4:2 G4:1 A4:1', 'Bb4:2 D5:2', 'D5:2 D5:1 C5:1', 'Bb4:2 G4:2', 'G4:2 Bb4:2', 'F4:4', 'D4:2 D4:1 Eb4:1',
         'F4:4', 'F4:2 G4:1 A4:1', 'Bb4:2 D5:2', 'D5:2 Bb4:1 B4:1', 'C5:2 G4:2', 'A4:2 Bb4:2', 'C5:4', 'C5:2 D4:1 Eb4:1',
         'F4:4', 'F4:2 G4:1 A4:1', 'Bb4:2 D5:2', 'D5:2 D5:2', 'Eb5:2 G4:2', 'Bb4:2 C5:2', 'D5:4', 'D5:2 Bb4:1 C5:1',
         'D5:2 D5:2', 'D5:1 Bb4:1 C5:1 Bb4:1', 'G4:4', 'F4:2 Bb4:2', 'D5:2 Bb4:2', 'G4:2 C5:2', 'Bb4:4', 'Bb4:2 R:2']
    a_chords = ('Bb Bb Bb Bb Eb Eb Bb Bb Bb Bb Bb G7 C7 C7 F7 F7 Bb Bb Bb Bb Eb Eb D7 D7 Bb Bb Eo Bb Gm F7 Bb Bb').split()
    b = ['D5:1 B4:3', 'B4:1 B4:1 C5:1 D5:1', 'B5:2 B5:2', 'G5:4', 'D5:1 B4:3', 'B4:1 B4:1 C5:1 B4:1', 'D5:2 D5:2', 'C5:4',
         'C5:1 A4:3', 'A4:1 A4:1 B4:1 C5:1', 'D5:1 B4:3', 'B4:1 B4:1 C#5:1.5 B4:.5', 'A4:1 D5:2 B4:1', 'C#5:1 A4:2 E5:1', 'D5:4', 'D5:4',
         'D5:1 B4:3', 'B4:1 B4:1 C5:1 D5:1', 'B5:2 B5:2', 'G5:4', 'D5:1 B4:3', 'B4:1 B4:1 C5:1 B4:1', 'D5:2 D5:2', 'C5:4',
         'C5:1 A4:3', 'A4:1 E5:1 F#5:1 E5:1', 'G5:1 D5:3', 'D5:1 D5:1 C5:1 B4:1', 'A4:1 E5:2 G4:1', 'F#4:1 D5:2 F#5:1', 'G5:4', 'G5:2 R:2']
    b_chords = 'G G G G G G G D7 D7 D7 G G D A7 D D7 G G G G G G G D7 D7 D7 G G C D7 G G'.split()
    tea = ['G3:1 R:1 D3:1 R:1', 'G3:.5 A3:.5 B3:1 G3:2', 'E3:1 R:1 B2:1 R:1', 'E3:.5 F#3:.5 G3:1 E3:2',
           'A3:1 C4:1 E4:1 C4:1', 'D4:1.5 C4:.5 A3:1 F#3:1', 'G3:1 B3:1 D4:1 B3:1', 'A3:2 D3:2']
    tea_chords = 'G G Em Em Am D7 G D7'.split()
    band.drums(4, 74, light=True)
    band.tune(['R:4', 'R:4', 'R:4', 'R:2 D4:1 Eb4:1'], ((WHISTLE, 64, 1),), 76)
    band.go(4)
    band.tune(a, ((WHISTLE, 64, 1), (CLARINET, 40, 0)), 78, 0.92)
    band.back(a_chords, 66)
    band.drums(32, 70, light=True)
    band.go(32)
    band.tune(skipping(b), CORNETS + ((PICCOLO, 92, 0),), 88, 0.8)
    band.tune(tenors(b_chords), LOW, 80, 0.9)
    band.back(b_chords, 78, pah=((HORN, 45),))
    band.drums(32, 86)
    band.go(32)
    # New: the band stops for tea.
    band.tune(tea, ((BASSOON, 60, 0), (TROMBONE, 84, 0)), 92, 0.6)
    band.tune(['R:4', 'R:3 D6:1', 'R:4', 'R:3 B5:1', 'R:4', 'R:4', 'R:4', 'F#5:.5 A5:.5 C6:.5 A5:.5 D6:2'], ((PICCOLO, 92, 0), (GLOCK, 24, 0)), 84, 0.5)
    band.back(tea_chords, 66, bass=False)
    band.drums(8, 70, light=True)
    band.go(8)
    band.tune(bugled(a[:16]) + a[16:], FULL, 92, up=2)
    band.tune(tenors(a_chords, 2), LOW, 88, 0.95)
    band.back(a_chords, 84, up=2, pah=((HORN, 45),))
    band.drums(32, 92)
    band.go(32)
    band.tune(['C5:1 G4:.5 G4:.5 A4:1 G4:1', 'R:2 B4:1 C5:1'], CORNETS + LOW, 108, 0.6)
    band.go(3)


def glory_on_parade(band):
    """Germany: Preussens Gloria (Piefke, 1871)."""
    a = ['D5:1 A4:1 F#4:1 A4:1', 'F#4:1 A4:1 D5:1 F#5:1', 'E5:1 E5:.5 E5:.5 E5:1 D5:.5 E5:.5', 'F#5:1 E5:1 D5:1 A4:.5 A4:.5',
         'D5:1 A4:1 F#4:1 A4:1', 'F#4:1 A4:1 D5:1 F#5:1', 'E5:1 E5:.5 E5:.5 E5:1 F#5:.5 E5:.5', 'D5:3 A4:.5 A4:.5']
    a_chords = 'D D A7 D D D A7 D'.split()
    b = ['D5:1 A4:.5 A4:.5 A4:1 F#5:1', 'E5:1 A4:.5 A4:.5 A4:1 F#5:1', 'E5:1 A4:.5 A4:.5 A4:1 F#5:1', 'E5:1 F#5:1 E5:1 F#5:1',
         'E5:1 A4:.5 A4:.5 A4:1 A4:.5 A4:.5'] + a[4:]
    b_chords = 'D A7 A7 A7 A7 D D A7 D'.split()
    trio = ['G4:2 D4:2', 'D4:3 D4:1', 'G4:2 G4:2', 'A4:2 D4:2', 'B4:2 B4:2', 'B4:3 A4:1', 'G4:2 B4:2', 'D5:3 C5:1',
            'B4:2 D4:2', 'D4:3 D4:1', 'G4:2 G4:2', 'A4:2 D4:2', 'B4:2 B4:2', 'A4:3 A4:1', 'D5:2 F#4:2', 'G4:2 R:2']
    trio_chords = 'G G G D7 G G G D7 G G G D7 G D7 D7 G'.split()
    storm = ['B3:1 B3:.5 B3:.5 E4:1 G4:1', 'F#4:1 E4:1 D#4:1 B3:1', 'C4:1 C4:.5 C4:.5 E4:1 A4:1', 'G4:1 F#4:1 E4:2',
             'A3:1 A3:.5 A3:.5 C4:1 E4:1', 'D4:1 F#4:1 A4:1 C5:1', 'B4:1 G4:1 E4:1 C4:1', 'D4:2 D4:2']
    storm_chords = 'Em B7 Am Em Am D7 G D7'.split()
    band.roll(3, 90)
    band.go(1)
    band.tune(['R:3 A4:.5 A4:.5'], CORNETS, 92)
    band.go(1)
    for tune, chords, players in ((a, a_chords, ((PICCOLO, 92, 1), (WHISTLE, 64, 1))), (a, a_chords, FULL), (b, b_chords, FULL), (skipping(a), a_chords, FULL)):
        small = players is not FULL
        band.tune(tune, players, 80 if small else 94)
        if not small:
            band.tune(tenors(chords), LOW, 86, 0.9)
        band.back(chords, 68 if small else 84)
        band.drums(len(chords), 74 if small else 92, light=small)
        band.go(len(chords))
    band.tune(trio, ((HORN, 70, 0), (CLARINET, 40, 0), (SAX, 50, 0)), 86, 0.95)
    band.back(trio_chords, 68)
    band.drums(16, 74, light=True)
    band.go(16)
    # New: weather over the parade.
    for again in (False, True):
        band.tune(storm, LOW + ((TUBA, 64, -1),), 104, 0.7)
        band.tune(['R:2 G5:.5 G5:.5 B5:1', 'R:4', 'R:2 E5:.5 E5:.5 A5:1', 'R:4', 'R:2 C5:.5 C5:.5 E5:1', 'R:4', 'R:4', 'D5:1 D5:.5 D5:.5 F#5:1 A5:1'],
                  CORNETS, 90, 0.6)
        band.back(storm_chords, 80, pah=((HORN, 45),))
        band.drums(8, 90)
        band.go(8)
    band.tune(bugled(trio), CORNETS, 96, 0.85)
    band.tune(tenors(trio_chords), LOW, 92, 0.95)
    band.tune(fluttering(['B5:1 D6:1 B5:1 G5:1', 'R:4'] * 8, 'G A B C D E F#'), ((PICCOLO, 92, 0), (GLOCK, 24, 0)), 76, 0.6)
    band.back(trio_chords, 88)
    band.drums(16, 96)
    band.go(16)
    band.tune(fluttering(a, 'D E F# G A B C#'), FULL, 96, 0.75, up=2)
    band.tune(tenors(a_chords, 2), LOW, 92, 0.9)
    band.back(a_chords, 88, up=2)
    band.drums(8, 98)
    band.go(8)
    band.tune(['E5:1 B4:.5 B4:.5 E5:1 R:1'], FULL + LOW, 112, 0.6)
    band.go(3)


def marseillaise_marches_on(band):
    """France: La Marseillaise (Rouget de Lisle, 1792)."""
    a = ['D5:2 D5:2', 'E5:2 E5:2', 'A5:3 F#5:1', 'D5:1.5 D5:.5 F#5:1.5 D5:.5', 'B4:2 G5:2', 'G5:2 E5:1.5 C#5:.5', 'D5:4', 'R:2 D5:1.5 E5:.5',
         'F#5:2 F#5:2', 'F#5:2 G5:1.5 F#5:.5', 'F#5:2 E5:2', 'R:2 E5:1.5 F#5:.5', 'G5:2 G5:2', 'G5:2 A5:1.5 G5:.5', 'F#5:4', 'R:2 A5:1.5 A5:.5',
         'A5:2 F#5:1.5 D5:.5', 'A5:2 F#5:1.5 D5:.5', 'A4:4', 'R:2 A4:1.5 C#5:.5', 'E5:4', 'G5:2 E5:1.5 C#5:.5', 'E5:2 D5:2', 'C5:4',
         'B4:2 D5:1.5 D5:.5', 'D5:2 C#5:1.5 D5:.5', 'E5:4', 'R:4']
    a_chords = 'D A7 D D G A7 D D D D A7 A7 A7 A7 D D D D A A7 A7 A7 D D7 G D A A7'.split()
    dark = ['F5:2 F5:1.5 F5:.5', 'F5:2 G5:1.5 A5:.5', 'E5:4', 'F5:2 E5:2', 'D5:2 D5:1.5 F5:.5', 'F5:2 E5:1.5 D5:.5', 'C#5:4', 'C#5:2 A4:2']
    dark_chords = 'Dm Dm A7 A7 Bb Gm A A7'.split()
    arms = ['A5:4', 'R:1 A5:1 F#5:1.5 D5:.5', 'E5:4', 'R:3 A5:1', 'A5:4', 'R:1 A5:1 F#5:1.5 D5:.5', 'E5:4', 'R:2 A4:2',
            'D5:4', 'R:2 E5:2', 'F#5:4', 'R:4', 'G5:4', 'A5:2 B5:2', 'E5:4', 'R:2 B5:2', 'A5:3 F#5:1', 'G5:2 E5:2', 'D5:4', 'D5:2 R:2']
    arms_chords = 'D D A7 A7 D D A7 A7 D A7 D D7 G G Em A7 D A7 D D'.split()
    calls = ['R:4', 'R:4', 'R:1 A4:.5 A4:.5 C#5:1 E5:1', 'A5:1 E5:1 C#5:2', 'R:4', 'R:4', 'R:1 A4:.5 A4:.5 C#5:1 E5:1', 'A5:2 R:2',
             'R:4', 'R:1 A4:.5 A4:.5 C#5:2', 'R:1 D5:.5 D5:.5 F#5:1 A5:1', 'D6:1 A5:1 F#5:1 D5:1'] + ['R:4'] * 8
    stroll = ['F#4:2 A4:1 G4:1', 'F#4:1 E4:1 D4:2', 'G4:2 B4:1 A4:1', 'G4:1 F#4:1 E4:2', 'A4:2 C#5:1 B4:1', 'A4:1 G4:1 E4:2', 'F#4:1 A4:1 G4:1 E4:1', 'D4:4']
    stroll_chords = 'D D Em Em A7 A7 D D'.split()
    band.roll(3, 90)
    band.tune(['R:4', 'R:2 A4:1.5 A4:.5'], CORNETS, 96)
    band.go(2)
    band.tune(a, CORNETS + ((SAX, 76, 0),), 90, 0.88)
    band.tune(tenors(a_chords), LOW, 80, 0.95)
    band.back(a_chords, 80, pah=((HORN, 45),))
    band.drums(28, 86)
    band.go(28)
    band.tune(dark, ((HORN, 70, 0), (CLARINET, 40, 0), (TROMBONE, 84, -1)), 84, 0.95)
    band.back(dark_chords, 72)
    band.drums(8, 78, light=True)
    band.go(8)
    for part in (0, 1):
        band.tune(arms, FULL, 98, 0.9)
        band.tune(calls, ((TRUMPET, 100, 0), (HORN, 70, 0)), 92, 0.7)
        band.tune(tenors(arms_chords), LOW, 92, 0.95)
        band.back(arms_chords, 88, pah=((HORN, 45),))
        band.drums(20, 96)
        band.go(20)
        if part == 0:
            # New: a stroll along the river, first on clarinets and then with everybody humming along.
            for again in (False, True):
                band.tune(stroll, ((CLARINET, 40, 0), (BASSOON, 60, -1)) if not again else ((WHISTLE, 64, 1), (HORN, 70, 0)), 82, 0.9)
                if again:
                    band.tune(fluttering(stroll, 'D E F# G A B C#'), ((GLOCK, 24, 1),), 66, 0.6)
                band.back(stroll_chords, 66)
                band.drums(8, 70, light=True)
                band.go(8)
    band.tune(['D5:1 A4:.5 A4:.5 D5:1 R:1'], FULL + LOW, 114, 0.6)
    band.go(3)


def victory(band):
    band.roll(2, 100)
    band.go(1)
    band.tune(['Bb4:1 Bb4:.5 Bb4:.5 D5:1 F5:1', 'Bb5:2 F5:1 A5:1', 'Bb5:4'], CORNETS, 112, 0.85)
    band.tune(['D4:1 D4:.5 D4:.5 F4:1 Bb4:1', 'D5:2 C5:1 C5:1', 'D5:4'], ((TRUMPET, 90, 0), (HORN, 70, 0)), 104, 0.85)
    band.tune(['Bb2:2 Bb2:2', 'G2:2 F2:2', 'Bb2:4'], ((TUBA, 64, 0), (TROMBONE, 84, 1)), 108, 0.85)
    for at in (0, 4):
        band.note(DRUMS, CRASH, at, 2, 112)
        band.note(DRUMS, KICK, at, 1, 116)
    band.go(4)


def defeat(band):
    band.tune(['D4:2 C#4:2', 'C4:2 B3:2', 'B3:4'], ((TROMBONE, 64, 0), (TROMBONE, 80, 0), (TUBA, 60, -1)), 100, 0.95)
    band.note(DRUMS, KICK, 4, 2, 100)
    band.go(4)


def your_turn(band):
    band.tune(['G4:.5 G4:.5 C5:1 E5:.5 C5:.5', 'G5:1.5 R:.5'], ((TRUMPET, 64, 0), (TRUMPET, 50, 0)), 104, 0.8)
    band.go(1)


def ready(band):
    for at, more in ((0, 0), (0.5, -14), (0.75, -10), (1, 0), (1.25, -14), (1.5, -8), (2, 8)):
        band.note(DRUMS, SNARE, at, 0.2, 100 + more)
    band.note(DRUMS, KICK, 2, 0.5, 112)
    band.go(1)


PIECES = [('music/boots-and-brass', boots_and_brass, 118, -18), ('music/long-road-home', long_road_home, 106, -18),
          ('music/supply-line-stroll', supply_line_stroll, 98, -18), ('music/yankee-rolls-out', yankee_rolls_out, 112, -18), ('music/kalinka-express', kalinka_express, 92, -18),
          ('music/jasmine-parade', jasmine_parade, 100, -18), ('music/miyasan-steps-up', miyasan_steps_up, 112, -18),
          ('music/tipperary-tramp', tipperary_tramp, 112, -18), ('music/glory-on-parade', glory_on_parade, 108, -18),
          ('music/marseillaise-marches-on', marseillaise_marches_on, 112, -18),
          ('music/victory', victory, 112, -16),
          ('music/defeat', defeat, 76, -17), ('alert/your-turn', your_turn, 128, -17), ('menu/ready', ready, 120, -17)]


def play(band, events, folder, number):
    """One player alone, in the same hall."""
    midi, wav = folder / f'{number}.mid', folder / f'{number}.wav'
    band.save(midi, events)
    subprocess.run(['fluidsynth', '-ni', '-q', '-g', '0.45', '-r', str(RATE), '-o', 'synth.reverb.room-size=0.55',
                    '-o', 'synth.reverb.level=0.5', '-o', 'synth.chorus.active=0', '-a', 'file', '-F', str(wav),
                    str(TOOLS / 'FluidR3_GM.sf2'), str(midi)], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return read_wav(wav)[0]


def mix(band, sounds, report):
    """Sets every player to the level of the part, strain by strain."""
    length = int((band.seconds() + 1.2) * RATE)
    sounds = {key: np.pad(sound[:, :length], ((0, 0), (0, max(0, length - sound.shape[1])))) for key, sound in sounds.items()}
    starts = [int(band.seconds(at) * RATE) for at, _ in band.strains]
    levels = {key: np.zeros(len(starts)) for key in sounds}
    ends = starts[1:] + [length]
    meant = 90
    for index, (start, end) in enumerate(zip(starts, ends)):
        if end - start < RATE // 2 or index == len(starts) - 1:
            for level in levels.values():
                level[index] = level[index - 1] if index else 1
            continue
        meant = band.strains[index][1] or meant
        whole = -20 + (meant - 95) * 0.22
        # Whoever only rings on from the strain before keeps their level.
        first, last = (int(band.strains[at][0] * TICKS) - 40 for at in (index, index + 1))
        plays = lambda key: any(rank == 2 and first <= at < last for at, rank, _ in band.players[key])
        heard = {key: loudness(sound[:, start:end]) if plays(key) else -100 for key, sound in sounds.items()}
        for key, now in heard.items():
            part, player, _ = key
            if now < -65:
                levels[key][index] = levels[key][index - 1] if index else 1
                continue
            # Players of one part share its level.
            rank = lambda it: DOUBLES.get(it[1], 0) if part in ('melody', 'counter') else 0
            same = [it for it in heard if it[0] == part and heard[it] >= -65]
            best = max(map(rank, same))
            shared = 10 * np.log10(sum(10 ** ((rank(it) - best) / 10) for it in same))
            wanted = whole + PARTS[part] + rank(key) - best - shared
            levels[key][index] = 10 ** ((wanted - now) / 20)
            report.append((index, part, player, now - whole, wanted - whole))
    total = np.zeros((2, length))
    for key, sound in sounds.items():
        # Changes take a tenth of a second.
        line = np.interp(np.arange(length), [at + side for at in starts for side in (0, RATE // 10)],
                         [level for index in range(len(starts)) for level in (levels[key][max(0, index - 1)], levels[key][index])])
        total += sound * line
    return total


def main(only):
    for index, (name, piece, tempo, loud) in enumerate(PIECES):
        if only and not any(word in name for word in only):
            continue
        band = Band(tempo, index)
        piece(band)
        with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(8) as pool:
            folder, report = pathlib.Path(folder), []
            jobs = [pool.submit(play, band, events, folder, number) for number, events in enumerate(band.players.values())]
            total = mix(band, dict(zip(band.players, (job.result() for job in jobs))), report)
            total *= 10 ** ((loud - loudness(total, gate=-10)) / 20)
            wav, end = folder / 'a.wav', total.shape[1] / RATE
            write_wav(wav, total * 0.5)
            # The limiter only catches single drum strokes.
            tidy = f'volume=2,alimiter=limit=0.8:level=0:attack=2:release=60,afade=t=out:st={end - 0.8}:d=0.8'
            encode(wav, name, tidy, quality=2, channels=2)
        if '--report' in sys.argv:
            for row in report:
                print('strain %d %-8s %3d was %+6.1f now %+6.1f' % row)
        print(name, round(end), 's', f'peak before limiting {20 * np.log10(np.abs(total).max()):+.1f} dB', flush=True)


if __name__ == '__main__':
    main([word for word in sys.argv[1:] if not word.startswith('--')])
