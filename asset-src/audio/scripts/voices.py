"""Voice lines, spoken by VoxCPM2 on this computer and sent through a light walkie-talkie.

Every take is checked by a second model that writes down what it hears, alone and over a march. Of the takes it
understands, the liveliest is kept. Both models run in `llama serve`, see ../README.md.

`voices.py list` only writes VOICE_LINES.md again, and `voices.py check` listens to every finished file. `voices.py design <speaker>` makes a speaker's clip again."""
import base64
import difflib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import numpy as np

from common import OUT, ROOT
from speakers import DELIVERY, SAMPLE, SPEAKERS

SERVER = os.environ.get('VOICE_SERVER', 'http://127.0.0.1:18931')
SPEECH, HEARING = 'ggml-org/VoxCPM2-GGUF:BF16', 'ggml-org/Qwen3-ASR-1.7B-GGUF:Q8_0'
CLIPS = ROOT / 'asset-src/audio/speakers'
MARCH = OUT / 'music/yankee-rolls-out.ogg'
TAKES, MOST = 2, 10
TIDY = 'silenceremove=start_periods=1:start_threshold=-42dB,areverse,silenceremove=start_periods=1:start_threshold=-42dB,areverse'
# Light, so every word stays clear: a small loudspeaker, a touch of grit, a click before and a breath of hiss after.
RADIO = (f'[0]{TIDY},aresample=44100,highpass=f=260:p=1,highpass=f=260:p=1,lowpass=f=4200:p=1,lowpass=f=5200:p=1,'
         'equalizer=f=1900:t=q:w=0.9:g=3,acompressor=threshold=-21dB:ratio=3.5:attack=4:release=90:makeup=3dB,'
         'asoftclip=type=tanh:threshold=0.85,adelay=55,apad=pad_dur=0.13[v];'
         'anoisesrc=color=white:amplitude=0.05:sample_rate=44100:seed=7,highpass=f=700,lowpass=f=3600,volume=0.35[h];'
         '[v][h]amix=inputs=2:duration=first:normalize=0,afade=t=in:d=0.004,loudnorm=I=-17:TP=-1.5:LRA=9,aresample=44100[o]')
LINES = {
    'foot-select': ['Sir, yes sir!', 'Reporting for duty!', 'My boots are killing me, sir!', 'Awaiting orders!',
                    'Who needs sleep anyway?', 'Locked, loaded, and slightly nervous!', 'Is it chow time yet?',
                    'Standing tall, sir!', 'Ready when you are, chief!', 'I wrote home about you, sir!', 'Point me at the trouble!'],
    'foot-move': ['Double time!', 'Move out!', 'Left, right, left, right!', 'On my way, sir!', 'More walking. Wonderful!',
                  'Keep your heads down!', 'Hup, two, three, four!', 'Last one there digs the latrine!', 'Boots on the ground!',
                  'Moving like the wind, sir!'],
    'foot-attack': ['Let them have it!', 'Open fire!', 'This one is for the General!', 'Take that, and that!', 'Give them everything!',
                    'You picked the wrong hill, pal!', 'Contact! Contact!', 'Time to go to work!', 'Knuckle sandwich, coming up!', 'Charge!'],
    'foot-kill': ['That is one for the scrapbook!', 'Mama would be proud!', 'Scratch one bad guy!', 'And stay down!', 'Drinks are on me!'],
    'foot-capture': ['Planting the flag, sir!', 'This place is ours now!', 'Nobody touch the coffee machine!', 'Knock knock, new management!'],
    'armor-select': ['Engine is purring, sir!', 'Crew ready!', 'It is hot in here, sir!', 'Who scratched my paint?',
                     'All systems loud!', 'Fuel is full, coffee is empty!', 'You have got the big toys, General!',
                     'Seat belts are for quitters!', 'Go ahead, command!', 'Somebody call for a heavy?', 'Ready to rumble, sir!'],
    'armor-move': ['Rolling out!', 'Pedal to the metal!', 'Roads are for civilians!', 'Coming through!', 'Mind the flower beds!',
                   'Hold on to your helmets!', 'We brake for nobody!', 'Shifting gears!', 'On our way, command!', 'Are we there yet?'],
    'armor-attack': ['Knock knock!', 'Special delivery!', 'On the way!', 'Fire in the hole!', 'Say cheese!', 'Target locked!',
                     'Make it a loud one!', 'Let us redecorate!', 'Big gun, bigger smile!', 'Cover your ears!'],
    'armor-kill': ['Return that to the sender!', 'They will not be buffing that out!', 'Boom! Next!', 'Now that is a dent!', 'Scrap metal, anyone?'],
    'air-select': ['Flyboy, standing by!', 'The sky is my office!', 'Sunglasses on!', 'Tower, I am bored!', 'Wings are clean, sir!',
                   'Great view from up here!', 'Cleared for takeoff!', 'My scarf is ready!', 'Go for flight!', 'Peanuts, anyone?'],
    'air-move': ['Wheels up!', 'Tally ho!', 'Changing course!', 'Riding the clouds!', 'Watch the hair!', 'Up, up, and over there!',
                 'Throttle forward!', 'Nice day for flying!', 'Banking left! No, right!', 'Please return your trays to the upright position!'],
    'air-attack': ['Look up and smile!', 'Coming in hot!', 'Diving in!', 'Death from upstairs!', 'I have got tone!', 'Watch the birdie!',
                   'Special air mail!', 'Here comes the thunder!', 'Weapons free!', 'Heads down, it is raining!'],
    'air-kill': ['Paint another one on the nose!', 'And that is why we fly!', 'They never saw us coming!', 'Did you see that? Tell me you saw that!', 'Splash one!'],
    'sea-select': ['Aye aye, General!', 'Captain on deck!', 'Ship shape, sir!', 'All hands ready!', 'Salt in my beard, sir!',
                   'The sea is calling!', 'Who cleaned this deck?', 'Bridge here!', 'Sea legs steady!', 'Permission to come aboard?'],
    'sea-move': ['Full steam ahead!', 'Anchors aweigh!', 'Steady as she goes!', 'Hard to starboard!', 'Making waves!', 'Setting course!',
                 'Hoist everything!', 'Mind the gulls!', 'Into the deep blue!', 'Hold on to your lunch!'],
    'sea-attack': ['All guns, fire!', 'Give them a broadside!', 'Battle stations!', 'Make them walk the plank!', 'Sink them!',
                   'Shiver this!', 'Rock their boat!', 'Fire at will! Sorry, Will!', 'Loose the thunder!', 'Send them to the fishes!'],
    'sea-kill': ['Down to the locker with them!', 'Glug, glug, glug!', 'Abandon ship! Not us, them!', 'Scratch one hull!', 'They needed a bath!'],
    # What only this kind of unit says when it is chosen.
    'unit-infantry': ['Backbone of the army, sir!', 'They said I would see the world!', 'One rifle, one dream!'],
    'unit-engineer': ['I can fix that! Or break it!', 'Measure twice, build once!', 'Got my lucky wrench!'],
    'unit-machine_gunner': ['Belt fed and well read!', 'Talk is cheap. Bullets are cheaper!', 'She sings, I dance!'],
    'unit-rocket_man': ['Got a tube and an attitude!', 'Stand behind me. Actually, do not!', 'Tank? What tank?'],
    'unit-sniper': ['One shot. One sandwich.', 'You never saw me.', 'Shh. I am working.'],
    'unit-mortar': ['What goes up must come down!', 'Hang it! Drop it! Hooray!', 'Thump, thump, boom!'],
    'unit-armored_personnel_carrier': ['All aboard the battle bus!', 'No eating on the seats!', 'Next stop, the front line!'],
    'unit-tank': ['Tank here. Miss me?', 'Treads turning!', 'Did somebody order a tank?'],
    'unit-battle_tank': ['Sixty tons of friendly!', 'Bigger tank, bigger problems! For them!', 'Turret is warm!'],
    'unit-howitzer': ['Reach out and touch someone, far away!', 'Do the math, then do the boom!', 'Shell in the pipe!'],
    'unit-humvee': ['Beep beep!', 'Shotgun! I called shotgun!', 'Fast, loud, and out of gas!'],
    'unit-artillery': ['Long distance call, sir!', 'Rain is in the forecast!', 'I never see their faces. Suits me!'],
    'unit-anti_air_machine_gunner': ['Skies are closed today!', 'No fly zone, pal!', 'Swatting flies, sir!'],
    'unit-sam': ['Eyes on the sky!', 'Is it a bird? Shoot it!', 'Radar is humming!'],
    'unit-l2l_rockets': ['A whole box of rockets!', 'Fireworks night, sir!', 'One of them will hit!'],
    'unit-long_range_l2l_rockets': ['Next town over? No problem!', 'Postcards by rocket!', 'You name the map square!'],
    'unit-fighter': ['Fastest wings in the west!', 'Six o clock is clear!', 'Call me ace!'],
    'unit-stealth_fighter': ['You cannot see me, right?', 'Nobody here but us birds!', 'Whisper quiet, sir!'],
    'unit-bomber': ['Bombs away! Soon!', 'Bomb bay is loaded!', 'Delivering in bulk!'],
    'unit-strategic_bomber': ['Eight engines and a grudge!', 'Bring a bigger map!', 'Heavy, high, and on time!'],
    'unit-helicopter': ['Chop chop!', 'Keep your hats on!', 'Hover and out!'],
    'unit-close_air_support': ['Here comes the noise!', 'Low, slow, and mean!', 'I am mostly gun!'],
    'unit-transport_copter': ['Taxi for six!', 'Mind the blades!', 'Drop off or pick up?'],
    'unit-heavy_transport_copter': ['Two rotors, no waiting!', 'If it fits, it flies!', 'I lift things, sir!'],
    'unit-awacs': ['I see everything. Everything!', 'Biggest hat in the sky!', 'Eye in the sky, listening!'],
    'unit-gun_boat': ['Small boat, big mouth!', 'River rats ready!', 'Splash and dash!'],
    'unit-destroyer': ['It is in the name, sir!', 'Sonar is pinging!', 'Depth charges are itching!'],
    'unit-submarine': ['Down periscope!', 'Run silent, run deep!', 'It smells funny down here!'],
    'unit-missile_submarine': ['We were never here!', 'Surprise is our middle name!', 'Tubes are full, sir!'],
    'unit-cruiser': ['Cruising for a bruising!', 'Smooth sailing, sharp shooting!', 'Deck chairs are stowed!'],
    'unit-battle_cruiser': ['Fast enough to catch them, big enough to matter!', 'Guns, guns and more guns!', 'Flags are flying!'],
    'unit-battleship': ['Nine big reasons to surrender!', 'The old lady is awake!', 'They heard us coming. Good!'],
    'unit-carrier': ['A city with a runway!', 'Flight deck is clear!', 'Bring your birds home!'],
    'unit-lander': ['Feet will get wet!', 'Ramp is ready!', 'Beach day, everybody!'],
    'unit-heavy_lander': ['Room for the whole family!', 'Tanks on a boat, sir!', 'Biggest door in the navy!'],
    'general-turn': ['Your move, General!', 'The army awaits, General!', 'Time to earn those medals!', 'All eyes on you, General!'],
    'general-loss': ['We lost a good one!', 'Man down! Man down!', 'They will pay for that!'],
    'general-warning': ['They are in our headquarters!', 'General! Intruders at base!'],
    'general-win': ['Outstanding! Medals for everybody!', 'Victory! Cue the marching band!'],
    'general-defeat': ['This never happened, understood?', 'Retreat! I mean, advance in the other direction!'],
}
UNITS = {unit: name for name, it in SPEAKERS.items() for unit in it['units'].split()}


def files():
    """Every file with its speaker, what they do and the words."""
    for key, lines in LINES.items():
        crew, what = key.split('-', 1)
        speakers = [UNITS[what]] if crew == 'unit' else [name for name, it in SPEAKERS.items() if it['crew'] == crew]
        for speaker in speakers:
            for index, line in enumerate(lines, 1):
                name = f'{key}-{index}' if crew == 'unit' else f'{speaker}-{what}-{index}'
                yield name, speaker, 'unit' if crew == 'unit' else what, line


def ask(path, body):
    request = urllib.request.Request(SERVER + path, json.dumps(body).encode(), {'Content-Type': 'application/json'})
    return urllib.request.urlopen(request, timeout=180).read()


def ffmpeg(*words):
    return subprocess.run(['ffmpeg', '-v', 'error', '-y', *map(str, words)], check=True, capture_output=True).stdout


def speak(text, seed, clip=None):
    body = {'model': SPEECH, 'input': text, 'seed': seed}
    if clip:
        body['speaker_ref_b64'] = base64.b64encode(clip.read_bytes()).decode()
    return ask('/tts', body)


def hear(path, march=False):
    """What the second model understands."""
    how = ['-i', path]
    if march:
        # As loud as in a match, where the music steps back behind a voice.
        how += ['-ss', '20', '-i', MARCH, '-filter_complex', '[1]volume=0.4[m];[0][m]amix=inputs=2:duration=first:normalize=0']
    wav = ffmpeg(*how, '-ar', 16000, '-ac', 1, '-f', 'wav', '-')
    sound = {'type': 'input_audio', 'input_audio': {'data': base64.b64encode(wav).decode(), 'format': 'wav'}}
    body = {'model': HEARING, 'temperature': 0, 'max_tokens': 80, 'messages': [{'role': 'user', 'content': [sound]}]}
    text = json.loads(ask('/v1/chat/completions', body))['choices'][0]['message']['content']
    return re.sub(r'^.*<asr_text>', '', text, flags=re.S).strip()


def plain(text):
    """Only the letters, with numbers and short forms written out, as spelling does not matter here."""
    text = text.lower().replace('\u2019', "'")
    for short, long in (("that's", 'that is'), ("o'clock", 'o clock'), ("i'm", 'i am'), ("it's", 'it is'), ("i've", 'i have'),
                        ("you've", 'you have'), ("can't", 'cannot'), ("let's", 'let us'), ("don't", 'do not'),
                        ("won't", 'will not'), ("they're", 'they are')):
        text = text.replace(short, long)
    for digit, word in zip('123456789', 'one two three four five six seven eight nine'.split()):
        text = re.sub(rf'\b{digit}\b', word, text)
    return re.sub('[^a-z]', '', text.replace('60', 'sixty'))


def right(want, got):
    return difflib.SequenceMatcher(None, plain(want), plain(got)).ratio()


def melody(path):
    """How much the pitch moves, in semitones, by the YIN method."""
    x = np.frombuffer(ffmpeg('-i', path, '-af', 'lowpass=f=1000', '-ar', 8000, '-ac', 1, '-f', 'f32le', '-'), '<f4').astype(float)
    size, most, found = 320, 130, []
    for at in range(0, len(x) - size - most, 120):
        part = x[at:at + size]
        if np.abs(part).max() < 0.15 * np.abs(x).max():
            continue
        off = np.array([((part - x[at + lag:at + lag + size]) ** 2).sum() for lag in range(most)])
        off[1:] *= np.arange(1, most) / np.maximum(np.cumsum(off[1:]), 1e-12)
        lag = 20
        while lag < most - 1 and off[lag] > 0.18:
            lag += 1
        while lag < most - 1 and off[lag + 1] < off[lag]:
            lag += 1
        if lag < most - 1:
            found.append(8000 / lag)
    if len(found) < 5:
        return 0.
    steps = 12 * np.log2(np.array(found) / np.median(found))
    return float(steps[np.abs(steps) < 11].std())


def make(job, folder):
    """Takes until enough are understood, then keeps the liveliest."""
    name, speaker, what, line = job
    good, best = [], (0, '', None)
    for seed in range(1, MOST + 1):
        raw, take = folder / f'{name}-{seed}.wav', folder / f'{name}-{seed}.ogg'
        raw.write_bytes(speak(f"({SPEAKERS[speaker]['tone']}, {DELIVERY[what]}){line}", seed, CLIPS / f'{speaker}.mp3'))
        ffmpeg('-i', raw, '-filter_complex', RADIO, '-map', '[o]', '-ac', 1, '-map_metadata', -1, '-fflags', '+bitexact',
               '-flags:a', '+bitexact', '-c:a', 'libvorbis', '-q:a', 3, take)
        alone, among = hear(take), hear(take, march=True)
        score = min(right(line, alone), right(line, among))
        if score > best[0]:
            best = (score, f'{alone} / {among}', take)
        if score == 1:
            good.append((melody(raw), take))
            if len(good) == TAKES:
                break
    chosen = max(good)[1] if good else best[2]
    out = OUT / f'voice/{name}.ogg'
    if chosen:
        out.write_bytes(chosen.read_bytes())
    return name, line, 1 if good else best[0], '' if good else best[1]


def write_list():
    """Every line with a link to each of its files."""
    whose = {'foot': 'Soldiers on foot', 'armor': 'Vehicles', 'air': 'Aircraft', 'sea': 'Ships', 'general': 'The general'}
    when = {'select': 'chosen', 'move': 'moving', 'attack': 'attacking', 'kill': 'after a kill', 'capture': 'capturing',
            'turn': 'your turn', 'loss': 'a loss', 'warning': 'your HQ in danger', 'win': 'victory', 'defeat': 'defeat'}
    link = lambda name, words: f'[{words}](../../assets/audio/voice/{name}.ogg)'
    names = lambda units: ', '.join(unit.replace('_', ' ') for unit in units.split()) or 'the general'
    text = ['# Voice lines', '',
            f'[Audio](README.md) · [Plan](../../docs/architecture/plan.md#voices) · {sum(map(len, LINES.values()))} lines in {len(list(files()))} files', '',
            'Written by `python scripts/voices.py list` from the lines in [voices.py](scripts/voices.py) and the cast in [speakers.py](scripts/speakers.py). Change them there, not here.', '',
            '## Speakers', '', '| Speaker | Speaks for | Voice |', '| --- | --- | --- |']
    text += [f"| [{name}](speakers/{name}.mp3) | {names(it['units'])} | {it['who']} |" for name, it in SPEAKERS.items()] + ['']
    for key, lines in LINES.items():
        crew, what = key.split('-', 1)
        speakers = [name for name, it in SPEAKERS.items() if it['crew'] == crew]
        if crew == 'unit':
            title = f'{what.replace("_", " ").capitalize()} — chosen, besides the lines of the crew. Speaker: {UNITS[what]}'
        else:
            title = f'{whose[crew]} — {when[what]}'
        text += [f'## {title}', '', '| Line | Files |', '| --- | --- |']
        for index, line in enumerate(lines, 1):
            links = [link(f'{key}-{index}', 'play')] if crew == 'unit' else [link(f'{it}-{what}-{index}', it) for it in speakers]
            text.append(f'| {line} | {" · ".join(links)} |')
        text.append('')
    (ROOT / 'asset-src/audio/VOICE_LINES.md').write_text('\n'.join(text[:-1]) + '\n')


def main(words):
    if words[:1] == ['design']:
        for name in words[1:]:
            it = SPEAKERS[name]
            with tempfile.TemporaryDirectory() as folder:
                raw = pathlib.Path(folder) / 'a.wav'
                raw.write_bytes(speak(f"({it['who']}){SAMPLE.get(name, SAMPLE[it['crew']])}", it['seed']))
                ffmpeg('-i', raw, '-b:a', '192k', CLIPS / f'{name}.mp3')
        return
    write_list()
    if words == ['list']:
        return
    if words[:1] == ['check']:
        def again(job):
            path = OUT / f'voice/{job[0]}.ogg'
            return job[0], job[3], hear(path), hear(path, march=True)
        with ThreadPoolExecutor(4) as pool:
            for name, line, alone, among in pool.map(again, files()):
                if min(right(line, alone), right(line, among)) < 1:
                    print(f'CHECK {name} | {line} | {alone} / {among}', flush=True)
        return
    jobs = [job for job in files() if not words or any(word in job[0] for word in words)]
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(4) as pool:
        for done, (name, line, score, heard) in enumerate(pool.map(lambda job: make(job, pathlib.Path(folder)), jobs), 1):
            if score < 1:
                print(f'CHECK {name} {score:.2f} | {line} | {heard}', flush=True)
            if done % 50 == 0:
                print(done, 'of', len(jobs), flush=True)
    print('voices done')


if __name__ == '__main__':
    main(sys.argv[1:])
