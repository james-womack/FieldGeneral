"""Voice lines, spoken by Piper on this computer and dressed up as soldiers. Run with Piper's Python.

`voices.py list` only writes VOICE_LINES.md again, which any Python can do."""
import pathlib
import sys
import tempfile
import wave

from common import ROOT, TOOLS, encode

TIDY = 'silenceremove=start_periods=1:start_threshold=-45dB,areverse,silenceremove=start_periods=1:start_threshold=-45dB,areverse'
RADIO = 'highpass=f=380,lowpass=f=3300,acrusher=bits=9:mix=0.25:samples=2,acompressor=threshold=-20dB:ratio=6:makeup=5dB'
# The voice, its pitch, its pace and what it speaks through.
CAST = {
    'foot': ('john', 1.12, 0.86, 'acompressor=threshold=-18dB:ratio=4:makeup=4dB'),
    'armor': ('bryce', 0.86, 0.9, RADIO),
    'air': ('bryce', 1.1, 0.8, RADIO),
    'sea': ('norman', 0.84, 1.0, 'aecho=0.8:0.5:28|41:0.25|0.18,acompressor=threshold=-18dB:ratio=4:makeup=4dB'),
    'general': ('norman', 0.92, 1.02, 'highpass=f=220,lowpass=f=5200,aecho=0.8:0.6:55|90:0.3|0.2,acompressor=threshold=-18dB:ratio=5:makeup=5dB'),
}
LINES = {
    'foot-select': ['Sir, yes sir!', 'Reporting for duty!', 'My boots are killing me, sir!', 'Awaiting orders!',
                    'Who needs sleep anyway?', 'Locked, loaded, and slightly nervous!', 'Is it chow time yet?',
                    'Standing tall, sir!', 'Ready when you are, chief!', 'I wrote home about you, sir!', 'Point me at the trouble!'],
    'foot-move': ['Double time!', 'Move out!', 'Left, right, left, right!', 'On my way, sir!', 'More walking. Wonderful!',
                  'Keep your heads down!', 'Hup, two, three, four!', 'Last one there digs the latrine!', 'Boots on the ground!',
                  'Moving like the wind, sir!'],
    'foot-attack': ['Let them have it!', 'Open fire!', 'This one is for the General!', 'Eat lead!', 'Give them everything!',
                    'You picked the wrong hill, pal!', 'Contact! Contact!', 'Time to go to work!', 'Knuckle sandwich, coming up!', 'Charge!'],
    'foot-kill': ['That is one for the scrapbook!', 'Mama would be proud!', 'Scratch one bad guy!', 'And stay down!', 'Drinks are on me!'],
    'foot-capture': ['Planting the flag, sir!', 'This place is ours now!', 'Nobody touch the coffee machine!', 'Knock knock, new management!'],
    'armor-select': ['Engine is purring, sir!', 'Crew ready!', 'It is hot in here, sir!', 'Who scratched my paint?',
                     'All systems loud!', 'Fuel is full, coffee is empty!', 'You have got the big toys, General!',
                     'Seat belts are for quitters!', 'Go ahead, command!', 'Somebody call for a heavy?', 'Ready to rumble, sir!'],
    'armor-move': ['Rolling out!', 'Pedal to the metal!', 'Roads are for civilians!', 'Coming through!', 'Mind the flower beds!',
                   'Hold on to your helmets!', 'We brake for nobody!', 'Shifting gears!', 'On our way, command!', 'Are we there yet?'],
    'armor-attack': ['Knock knock!', 'Special delivery!', 'On the way!', 'Fire in the hole!', 'Say cheese!', 'Target locked!',
                     'Loader, make it loud!', 'Let us redecorate!', 'Big gun, bigger smile!', 'Cover your ears!'],
    'armor-kill': ['Return to sender!', 'They will not be buffing that out!', 'Boom! Next!', 'Now that is a dent!', 'Scrap metal, anyone?'],
    'air-select': ['Flyboy, standing by!', 'The sky is my office!', 'Sunglasses on!', 'Tower, I am bored!', 'Wings are clean, sir!',
                   'Great view from up here!', 'Cleared for takeoff!', 'My scarf is ready!', 'Go for flight!', 'Peanuts, anyone?'],
    'air-move': ['Wheels up!', 'Tally ho!', 'Changing course!', 'Riding the clouds!', 'Watch the hair!', 'Up, up, and over there!',
                 'Throttle forward!', 'Nice day for flying!', 'Banking left! No, right!', 'Please return your trays to the upright position!'],
    'air-attack': ['Look up and smile!', 'Coming in hot!', 'Diving in!', 'Death from upstairs!', 'I have got tone!', 'Watch the birdie!',
                   'Special air mail!', 'Here comes the thunder!', 'Weapons free!', 'Duck!'],
    'air-kill': ['Paint another one on the nose!', 'And that is why we fly!', 'Smoked them!', 'Did you see that? Tell me you saw that!', 'Splash one!'],
    'sea-select': ['Aye aye, General!', 'Captain on deck!', 'Ship shape, sir!', 'All hands ready!', 'Salt in my beard, sir!',
                   'The sea is calling!', 'Who swabbed this deck?', 'Bridge here!', 'Sea legs steady!', 'Permission to come aboard?'],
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
    'unit-close_air_support': ['Brrrt, sir!', 'Low, slow, and mean!', 'I am mostly gun!'],
    'unit-transport_copter': ['Taxi for six!', 'Mind the blades!', 'Drop off or pick up?'],
    'unit-heavy_transport_copter': ['Two rotors, no waiting!', 'If it fits, it flies!', 'I lift things, sir!'],
    'unit-awacs': ['I see everything. Everything!', 'Biggest hat in the sky!', 'Eye in the sky, listening!'],
    'unit-gun_boat': ['Small boat, big mouth!', 'River rats ready!', 'Splash and dash!'],
    'unit-destroyer': ['It is in the name, sir!', 'Sonar is pinging!', 'Depth charges are itching!'],
    'unit-submarine': ['Down periscope!', 'Run silent, run deep!', 'It smells funny down here!'],
    'unit-missile_submarine': ['We were never here!', 'Surprise is our middle name!', 'Tubes are full, sir!'],
    'unit-cruiser': ['Cruising for a bruising!', 'Smooth sailing, sharp shooting!', 'Deck chairs are stowed!'],
    'unit-battle_cruiser': ['Fast enough to catch them, big enough to matter!', 'Twice the guns, sir!', 'Flags are flying!'],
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
CREWS = {
    'foot': 'infantry engineer machine_gunner rocket_man sniper mortar',
    'armor': 'armored_personnel_carrier tank battle_tank howitzer humvee artillery anti_air_machine_gunner sam l2l_rockets long_range_l2l_rockets',
    'air': 'fighter stealth_fighter bomber strategic_bomber helicopter close_air_support transport_copter heavy_transport_copter awacs',
    'sea': 'gun_boat destroyer submarine missile_submarine cruiser battle_cruiser battleship carrier lander heavy_lander',
}
FAMILY = {unit: family for family, units in CREWS.items() for unit in units.split()}

def write_list():
    """Every line with a link to its file."""
    whose = {'foot': 'Soldiers on foot', 'armor': 'Vehicles', 'air': 'Aircraft', 'sea': 'Ships', 'general': 'The general'}
    when = {'select': 'chosen', 'move': 'moving', 'attack': 'attacking', 'kill': 'after a kill', 'capture': 'capturing',
            'turn': 'your turn', 'loss': 'a loss', 'warning': 'your HQ in danger', 'win': 'victory', 'defeat': 'defeat'}
    text = ['# Voice lines', '',
            f'[Audio](README.md) · [Plan](../../docs/architecture/plan.md#voices) · {sum(map(len, LINES.values()))} lines', '',
            'Written by `python scripts/voices.py list` from the lines in [voices.py](scripts/voices.py). Change them there, not here.', '']
    for name, lines in LINES.items():
        who, what = name.split('-', 1)
        if who == 'unit':
            title = f'{what.replace("_", " ").capitalize()} — chosen, besides the lines of its crew ({whose[FAMILY[what]].lower()})'
        else:
            title = f'{whose[who]} — {when[what]}'
        text += [f'## {title}', '', '| File | Line |', '| --- | --- |']
        for index, line in enumerate(lines, 1):
            text.append(f'| [{name}-{index}](../../assets/audio/voice/{name}-{index}.ogg) | {line} |')
        text.append('')
    (ROOT / 'asset-src/audio/VOICE_LINES.md').write_text('\n'.join(text[:-1]) + '\n')


if __name__ == '__main__':
    write_list()
    if sys.argv[1:] == ['list']:
        sys.exit()
    from piper import PiperVoice, SynthesisConfig

    voices = {}
    for name, lines in LINES.items():
        if sys.argv[1:] and not any(word in name for word in sys.argv[1:]):
            continue
        who, pitch, pace, dress = CAST[FAMILY[name[5:]] if name.startswith('unit-') else name.split('-')[0]]
        if who not in voices:
            voices[who] = PiperVoice.load(str(TOOLS / f'voices/{who}.onnx'))
        for index, line in enumerate(lines):
            with tempfile.TemporaryDirectory() as folder:
                wav = pathlib.Path(folder) / 'a.wav'
                with wave.open(str(wav), 'wb') as file:
                    # Less even than usual, so they sound excited.
                    how = SynthesisConfig(length_scale=pace, noise_scale=0.85, noise_w_scale=0.95)
                    voices[who].synthesize_wav(line, file, syn_config=how)
                encode(wav, f'voice/{name}-{index + 1}',
                       f'{TIDY},rubberband=pitch={pitch},{dress},loudnorm=I=-17:TP=-1.5:LRA=9,aresample=44100', quality=3)
    print('voices done')
