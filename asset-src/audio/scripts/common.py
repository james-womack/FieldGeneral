"""Shared by the scripts that make the game's audio. `tools` is the folder of downloaded tools."""
import os
import pathlib
import subprocess
import tempfile
import wave

import numpy as np

RATE = 44_100
ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / 'assets/audio'
TOOLS = pathlib.Path(os.environ.get('AUDIO_TOOLS', ROOT / 'target/audio-tools'))


def write_wav(path, sound, rate=RATE):
    """`sound` is one row of samples, or two for stereo, from -1 to 1."""
    sound = np.atleast_2d(sound)
    data = (np.clip(sound, -1, 1).T * 32_767).astype('<i2')
    with wave.open(str(path), 'wb') as file:
        file.setnchannels(sound.shape[0])
        file.setsampwidth(2)
        file.setframerate(rate)
        file.writeframes(data.tobytes())


def read_wav(path):
    with wave.open(str(path), 'rb') as file:
        data = np.frombuffer(file.readframes(file.getnframes()), '<i2').astype(float) / 32_768
        return data.reshape(-1, file.getnchannels()).T, file.getframerate()


def loudness(sound, gate=-12):
    """How loud it is to the ear while it sounds, in LUFS: weighted by pitch as in ITU-R BS.1770, silence left out."""
    sound = np.atleast_2d(sound)
    heard = np.fft.rfft(sound, axis=1)
    f = np.maximum(np.fft.rfftfreq(sound.shape[1], 1 / RATE), 1e-3)
    s = 1j * f
    low = s ** 2 / (s ** 2 + s * 38.1 / 0.5 + 38.1 ** 2)
    shelf = (1.585 * s ** 2 + s * 1682 / 0.7072 * 1.26 + 1682. ** 2) / (s ** 2 + s * 1682 / 0.7072 + 1682. ** 2)
    sound = np.fft.irfft(heard * low * shelf, sound.shape[1], axis=1)
    step = RATE // 10
    power = (sound[:, :sound.shape[1] // step * step] ** 2).reshape(sound.shape[0], -1, step).mean(axis=2).sum(axis=0)
    if not len(power) or power.max() < 1e-10:
        return -100.
    loud = power[power > np.quantile(power, 0.95) * 10 ** (gate / 10)]
    return -0.691 + 10 * np.log10(loud.mean())


def encode(wav, name, filters='anull', quality=4, channels=1):
    """Writes assets/audio/<name>.ogg, the same bytes each time."""
    out = OUT / f'{name}.ogg'
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ['ffmpeg', '-v', 'error', '-y', '-i', str(wav), '-af', filters, '-ar', str(RATE), '-ac',
         str(channels), '-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact',
         '-c:a', 'libvorbis', '-q:a', str(quality), str(out)], check=True)


def save(name, sound, peak=0.89, quality=4):
    """Encodes samples with this highest level."""
    sound = np.atleast_2d(sound)
    sound = sound / max(np.abs(sound).max(), 1e-9) * peak
    with tempfile.TemporaryDirectory() as folder:
        wav = pathlib.Path(folder) / 'a.wav'
        write_wav(wav, sound)
        encode(wav, name, quality=quality, channels=sound.shape[0])
