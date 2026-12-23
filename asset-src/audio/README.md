# Audio

Scripts make every file in `assets/audio`. Nothing is recorded, and nothing is taken from another game. `crates/client/src/sound.rs` says when each file plays, and its tests fail if a file is missing or unused.

| Folder | What | Script |
| --- | --- | --- |
| `music` | Marches for the menu and matches, pieces for the result | `music.py` |
| `alert`, `menu` | Alerts and menu sounds; two short ones come from `music.py` | `effects.py` |
| `effect`, `move`, `environment` | Weapons, impacts, wreckage, engines, steps, wind and water | `effects.py` |
| `voice` | [Lines of units and the general](VOICE_LINES.md), each with its words and a link | `voices.py` |

## Make the files again

1. Put `FluidR3_GM.sf2` in `target/audio-tools`. Install `ffmpeg`, `fluidsynth`, Python with `numpy`, and [llama.cpp](https://github.com/ggml-org/llama.cpp) with `llama serve`.
2. For voices, get both models and start them on the graphics card. They need about 10 GB of its memory:
   ```sh
   llama download -hf ggml-org/VoxCPM2-GGUF:BF16
   llama download -hf ggml-org/Qwen3-ASR-1.7B-GGUF
   llama serve -hf ggml-org/VoxCPM2-GGUF:BF16 -ngl 99 --host 127.0.0.1 --port 18931 --offline
   ```
   `llama service stop` ends them.
3. Run `python music.py`, `python effects.py` and `python voices.py`. Words after the name limit it to matching files, such as `python music.py kalinka`.

`music.py` plays every instrument by itself, measures it strain by strain as the ear hears it, and sets it to the level of its part, listed at the top of the script. `--report` prints the levels before and after. All marches end up equally loud.

`music.py` and `effects.py` give the same sound every time. `voices.py` may speak a line differently on another graphics card, so listen before you replace one.

## Rules for new audio

- **Music** must be composed for the game or be free of copyright in the United States and the European Union: composer and lyricist dead for more than 70 years and first published before 1930. Arrange it anew with a countermelody, a bridge or a changed rhythm of our own. Write down its title, composer and year here. Use no song of a party or regime, such as those of the Nazi party.
- **Voice lines** sound like people over a light walkie-talkie and are understood at first hearing. See the [plan](../../docs/architecture/plan.md#voices). They are short, silly and clean. They quote no film, show or other game, and give no information that the screen does not show.
- **Each unit** keeps one of the 14 [speakers](scripts/speakers.py) for all of its lines. A new unit gets one there and in `SPEAKERS` of `sound.rs`.
- **Each unit** has at least 10 lines each for being chosen, moving and attacking, counting those of its crew type. Each weapon sound has at least two recordings.
- Steady sounds repeat without a seam. Peaks stay below full level.

## Old tunes

The arrangements, countermelodies and bridges are new. The melodies were checked against the scores named here.

| Track | Tune | Origin | Checked against |
| --- | --- | --- | --- |
| Yankee Rolls Out | Yankee Doodle, 1700s; When Johnny Comes Marching Home, P. Gilmore, 1863 | USA | [flutetunes.com](https://flutetunes.com/tunes.php?id=24), [flutetunes.com](https://flutetunes.com/tunes.php?id=15) |
| Kalinka Express | Kalinka, I. Larionov, 1860 | Russia | [flutetunes.com](https://flutetunes.com/tunes.php?id=798) |
| Jasmine Parade | Mo Li Hua (Jasmine Flower), 1700s | China | [flutetunes.com](https://flutetunes.com/tunes/mo-li-hua.mid) |
| Miyasan Steps Up | Miyasan, 1868 | Japan | [daisyfield.com](https://daisyfield.com/music/htm/japan/Miyasan.htm) |
| Tipperary Tramp | It's a Long Way to Tipperary, J. Judge (died 1938), 1912; Colonel Bogey, F. J. Ricketts (died 1945), 1914 | Britain | [flutetunes.com](https://flutetunes.com/tunes.php?id=776), [flutetunes.com](https://flutetunes.com/tunes.php?id=422) |
| Glory on Parade | Preußens Gloria, J. G. Piefke, 1871 | Germany | [flutetunes.com](https://flutetunes.com/tunes.php?id=2524) |
| Marseillaise Marches On | La Marseillaise, C. J. Rouget de Lisle, 1792 | France | [flutetunes.com](https://flutetunes.com/tunes.php?id=2569) |

Boots and Brass (menu), Long Road Home, Supply Line Stroll and the pieces for victory and defeat were composed for this game.

## Sources

| Tool | Used for | License |
| --- | --- | --- |
| FluidR3 GM, by Frank Wen | The band's instruments | MIT |
| [VoxCPM2](https://huggingface.co/openbmb/VoxCPM2), by OpenBMB | Speech. Every speaker was made up from a description, nobody real was copied | Apache-2.0 |
| [Qwen3-ASR](https://huggingface.co/Qwen/Qwen3-ASR-1.7B), by Qwen | Checks the words of each voice file. Nothing of it is in the game | Apache-2.0 |
