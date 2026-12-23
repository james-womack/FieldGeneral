"""Who speaks for each unit, and how. voices.py makes the lines from this.

Each speaker was designed once from the words in `who` and kept as a clip in ../speakers, so every line has the same voice.
`tone` colors everything they say. `seed` made the clip."""

SPEAKERS = {
    'general': dict(crew='general', units='', seed=2, tone='warm, proud', who='An older commanding officer, deep resonant authoritative voice, warm and proud, clear diction'),
    'recruit': dict(crew='foot', units='infantry mortar', seed=1, tone='cheerful, eager', who='A young American soldier in his twenties, energetic and cheerful, natural conversational voice, speaking up outdoors'),
    'tinker': dict(crew='foot', units='engineer rocket_man', seed=2, tone='scrappy, joking', who='A scrappy young infantryman with a slightly raspy, warm voice, lively and joking, talking to a friend'),
    'gunner': dict(crew='foot', units='machine_gunner', seed=11, tone='deep, good humored', who='A huge man with a very deep, slow, rumbling bass voice, calm and good humored, relaxed natural speech'),
    'marksman': dict(crew='foot', units='sniper', seed=12, tone='quiet, cool, dry', who='A woman in her forties with a low, smoky alto voice, quiet, cool and dry, speaking softly and slowly, clear diction'),
    'tanker': dict(crew='armor', units='tank battle_tank howitzer', seed=2, tone='gruff, amused', who='A gruff middle-aged tank commander with a deep gravelly voice, confident and amused, relaxed natural speech'),
    'driver': dict(crew='armor', units='humvee armored_personnel_carrier l2l_rockets', seed=2, tone='jovial, loud', who='A big hearty man with a low rough Southern American voice, jovial and loud, natural speech'),
    'battery': dict(crew='armor', units='artillery sam anti_air_machine_gunner long_range_l2l_rockets', seed=3, tone='crisp, wry', who='A sharp woman artillery officer in her thirties, crisp confident voice, wry smile, clear diction, natural speech'),
    'ace': dict(crew='air', units='fighter close_air_support bomber', seed=1, tone='cocky, playful', who='A cocky fighter pilot in his thirties, smooth relaxed baritone, playful grin in the voice, natural speech'),
    'wing': dict(crew='air', units='stealth_fighter helicopter transport_copter', seed=3, tone='bright, witty', who='A confident woman pilot in her thirties, bright clear voice, quick and witty, natural speech'),
    'hauler': dict(crew='air', units='strategic_bomber heavy_transport_copter awacs', seed=1, tone='unhurried, laconic', who='A veteran airline captain in his fifties, calm warm deep voice, unhurried and laconic, natural speech'),
    'captain': dict(crew='sea', units='battleship carrier heavy_lander', seed=3, tone='hearty, weathered', who='An old sea captain with a deep, weathered, hoarse voice, hearty and theatrical, natural speech'),
    'officer': dict(crew='sea', units='destroyer cruiser battle_cruiser', seed=1, tone='spirited, dry humored', who='A sturdy Scottish naval officer, warm low voice, spirited and dry humored, natural speech'),
    'diver': dict(crew='sea', units='submarine missile_submarine', seed=2, tone='hushed, tense, dry', who='A submarine commander in his forties, hushed low close voice, calm and dry, clear diction, natural speech'),
    'sailor': dict(crew='sea', units='gun_boat lander', seed=2, tone='cheerful, bold', who='A cheerful young woman sailor, bold sunny voice, a bit cheeky, natural speech'),
}
# What they are doing, which sets the delivery.
DELIVERY = {
    'select': 'answering the radio, relaxed', 'unit': 'answering the radio, relaxed', 'move': 'setting off, brisk',
    'attack': 'in battle, fired up', 'kill': 'triumphant', 'capture': 'proud and pleased', 'turn': 'encouraging',
    'loss': 'grim and determined', 'warning': 'urgent alarm', 'win': 'overjoyed', 'defeat': 'embarrassed',
}
# Spoken once to design a voice, by the name of the speaker or else the crew.
SAMPLE = {
    'gunner': 'I carry the big gun, friend. It is heavy, it is loud, and it never complains. You walk ahead, and I will be right behind you.',
    'marksman': 'I have been on this hill since Tuesday. Nobody has seen me, and nobody will. Give me one good reason, and I will take the shot.',
    'foot': 'All right, listen up! We are moving out in five minutes, so grab your gear, tie your boots, and somebody please wake up Johnson. Ready when you are, chief!',
    'armor': 'Well now, engine is running, crew is ready, and the coffee is hot. Point me at the trouble and stand clear. We are rolling out!',
    'air': 'Tower, this is flight one. Skies are clear, wings are clean, and I look fantastic. Going up for a closer look. Wheels up!',
    'sea': 'All hands on deck! The wind is up, the tide is high, and there is trouble on the horizon. Steady as she goes, you beautiful fools!',
    'general': 'Good morning, General. The troops are fed, the maps are ready, and the whole army is waiting on your word. Your move!',
}
