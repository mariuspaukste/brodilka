# Brodilka

A small sandbox RPG in the spirit of **Ultima Online** (1997): an isometric
world, no classes or levels — your skills rise as you use them.

Written in **Rust**, compiled to **WebAssembly** with no external crates and
no wasm-bindgen. The browser side (`web/`) only replays draw commands on a
canvas and renders the windows ("gumps") from JSON; all game logic is in Rust.

**Play:** https://mariuspaukste.github.io/brodilka/

## What's in it

- **Use-based skills** (27 of them, 0–100, 700 total cap) and stats that grow
  with the skills you use, with titles like *Journeyman Swordsman*.
- **Melee** with war mode, swing timers, hit chance from skill vs. skill,
  Tactics damage, armour and shield parrying, plus Pagan's moves: **hold
  Block** to catch blows, **Kick** to shove a foe back (it may go down), and
  heavy blows can **knock you down** until you get back up.
- **Magery**: spellbook, reagents, mana, power words (*In Por Ylem*, *Vas Flam*…),
  fizzles; buy scrolls to learn new spells. Meditation speeds mana regen.
- **Gathering & crafting**: mine ore in the mountains, chop trees, fish,
  smelt at the forge, smith weapons and armour at the anvil (exceptional items).
- **Town** with blacksmith, mage, provisioner, healer, banker (bank box), an
  inn, a pub (ale and bread) and a library (spellbooks and scrolls, and it buys
  the scrolls you find), and guards who strike down any monster that wanders in.
- **Duskhold**, a walled city north of the town: stone walls with battlements,
  towers and three gates, a castle bailey around the keep where the lord sits on
  his throne, a pub facing the castle gate, a soldiers' camp, and a smith,
  healer, inn, mage and goods shop around the market square. Its own guards
  keep the peace inside the walls, and guard posts on the roads to it keep
  monsters off the road around them.
- **Horses**: a stablemaster east of the town sells bay, grey and black
  horses, saddled and bridled. Tap your horse to mount and yourself to get
  down (or press E); riding is half again as fast as going on foot, and your
  horse follows you about when you're on foot. A heavy blow throws you from the
  saddle, you can't kick from horseback, and if you lose your horse the
  stablemaster will send a lad to fetch it. Wild horses run the western
  meadows, and the stablemaster's own graze in his paddock.
- **Street life**: pigeons that flock up when you come near, dogs, cats and
  hens in the towns, and cows and pigs in the streets of the southern cities.
- **The awakening**: every so many days R'lyeh rises from the bay below
  Kanakpur and Cthulhu wakes, until it sinks again or someone drives him
  back into the deep.
- **Death** turns you into a ghost and leaves your belongings on your corpse;
  find a healer or an ankh shrine, then run back for your things. A healer
  also tends your wounds, for nothing if you have next to nothing, and you
  mend three times as fast within a town's walls.
- **Karak Dhum**, a dwarf hold hewn into the eastern range: a gate through
  the rock, granite halls along a street, the King's hall, a great forge and
  the mines.
- **Hollowmere**, a cemetery by a dark mere south-east of the town, on the
  road to the dragon's hills: iron railings round rows of headstones and
  crosses, dead yews, weeping statues, skulls and candle-stands lit on the
  old graves, and an iron gate the beasts of the wild can't open. At the back
  stands the **old chapel**, soot-black gothic stone with buttresses between
  tall pointed windows, a rose window in the east gable, pinnacles, iron
  cresting along a steep slate roof, a spire, and crows on the ridge. Its
  altar is long cold; an **old mage** lives there among his books, skulls and
  brews, hooded and white-bearded with a green gleam under the hood, and
  sells rare reagents and the great scrolls. After dark his candles show
  green-gold through the glass. **By night the dead rise** there and walk
  among the stones, skeletons and zombies held within the railings by the
  old mage's wards, and at dawn they sink back into their graves. Ask him of
  the dead and he will send you after **Sir Aldric the Unquiet**, a knight
  buried in haste who rises by the chapel every night: bring back his
  tarnished signet and the old man sings him down for good (300 gold, fame
  and karma), and fewer of the dead rise after (`src/game/quests.rs`).
- **Gloamhold**, a small castle in a clearing of the deep wood north of the
  elves' golden trees, a short lane off their road: battlemented walls with
  towers at the corners and over the east gate, and a keep where the
  castellan sits in the hall. Its towers are round (as are Duskhold's, under
  grey slate flying its lord's crimson), under tall cones of
  blue slate with plum pennants, corbelled out at the top and slit for
  bowmen (lit at night); the keep stands taller than the walls with a
  pepper-pot turret at each corner; the curtain walls carry a corbel table
  under the battlements, arrow slits, damp streaks and ivy
  (`render/castle.rs`). The courtyard is kept just so: a tidy garden,
  a feast laid out on long tables with nobody eating, candles burning in
  broad day, a row of statues all facing the gate, a well that is not for
  water. Its folk all look alike, the same pale face and plum wool; they
  stand about smiling, stop and turn to watch whoever comes near, all at
  once, and say things that are not right ("I have always lived here. Since
  Tuesday."). Nobody keeps the peace there. There is no cellar, they say.
  There is a **hatch** in the keep's floor. Haul it up and something comes
  up the steps after you, and the castlefolk stop smiling ("You opened it.");
  kill it, and the castellan pays 500 gold for it never to be spoken of.
  The keep's steep roof stands back behind a battlemented **wall-walk** at
  the top of its walls.
- **Asterhal**, the city of the **star-folk**, on an isle of the Ethereal
  Void that no starway reaches: its own silver moongate on the Isle of the
  Gate takes you there (see The Ethereal Void).
- **The dacoits of the ghats**: the Rao (or Rani) of either hill fort in the
  tropics asks for a sword against a band of dacoits camped on the hills
  below the fort, turbaned hillmen with bared blades and their chief, Jaggu.
  Scatter them all and go back for 400 gold, a ruby, fame and karma.
- **The Sleeper's idol**: Savitri, the temple priest of Kanakpur, asks you
  to break the idol in drowned Saltgrave's square. Tap it to smash it: it
  falls in pieces (and stays fallen), one green eye rolls free, and the
  whole town turns on you at once. Get out alive and take her the eye for
  cure and heal potions, 800 gold, fame and karma. With the idol gone,
  standing in the square no longer stirs the town's suspicion.
- **Grimscale**: the thane of Karak Dhum's miners dug too deep and woke an
  old slate-grey wyrm, which now lairs in a cleft of the range outside the
  hold. It breathes fire and comes out as you climb near; bring the thane a
  black scale off its hide for a fine warhammer, 1500 gold, fame and karma.
- **The Queen of the Dunes**: Shabwa's caravan outfitter tells of three
  caravans lost in a month and the scorpion big as a house that took them,
  nesting far out in the dunes. Come near her nest and she digs up out of
  the sand; bring back her sting for 600 gold, sapphires, fame and karma.
- **Rome and China**: two empires beyond the moongates, Rome in the west
  and China in the east. Roma with its Forum, Colosseum, aqueduct and
  legions; and China, the largest realm of all, with four cities: Chang'an
  the capital, Suzhou on its canals, the port of Quanzhou and the kiln town
  of Jingdezhen, from the Great Wall down to the southern sea (see Rome and
  China).
- **Velaquara**, the city of a thousand canals: a realm over the southern
  sea that is one tropical megapolis from shore to shore. Canals and stone
  quays, avenues on arched bridges, villas in their gardens, painted
  shophouses, the tenement towers of the Hives, a domed palace, a great
  park full of parrots, monkeys and capybaras, a beach, a harbour, and the
  drowned Sunken Ward, where a bell tolls under the water at night (see
  Velaquara).
- **Hrimland**, north of the North: a fjord between snowy ranges, hot
  springs, drift ice, and the northern lights on a clear night. Its harbour
  town is **Hrafnvik**: turf longhouses with crossed dragon gables, the
  jarl's mead hall, piers and a shipyard. Sail there from the jetty on the
  North's northern shore (a night and a day, 40 gp), or go by moongate
  (`world/norse.rs`, `game/ferry.rs`; console: `tp hrafnvik`). Over the fell
  and at the fjord's mouth is **Skarvik** (`tp skarvik`): red fishing houses on
  a whaling quay, the rest of the village on the cliff behind it with a puffin
  on every ledge, a tipping light, and whales out in the bay. Where the western
  road ends are **the Howes** (`tp the howes`): ships laid out in standing
  stones, thorns full of ravens, and a mound one can go into, where the old
  jarl sits in his longship and his household walks. By night a blue light
  stands wherever there is gold (`world/skarvik.rs`, `bake/skar.rs`).
- **The Burning Sea**, the deep of the desert, by caravan from Shabwa's
  east gate (40 gp) or by moongate: the domed spice city of **Zafaran**,
  **Milh** built of salt, **Hajar** under its red cliffs, the pyramids of
  the **Three Kings**, and three peoples in tents (the blue-veiled Azraq,
  the People of the Drum, the Glass People). Under the open sand go the
  **worms**: they come to running feet; stand still, reach stone, or play a
  tune, and they lose thee. Where one has turned the sand **emberspice**
  blooms; walk over it to gather it (`world/erg.rs`, `game/worm.rs`;
  console: `tp zafaran`, `worm`). The greatest of the Three Kings has a dark
  doorway in its eastern face, and one can go in: a hall of pillars, painted
  walls, two storerooms, the scales, and the king (`world/tomb.rs`; console:
  `tp the king's house`, and walk into the doorway).
- **Nyanza**, the land of the great lake, by caravan from Hajar's east gate
  (40 gp) or by moongate: jungle to the west of the water, grass to the
  east; **Dzimba**, a city within walls of unmortared granite; the fishing
  villages of **Samaki** and (out on an island) **Kisiwa**; the falls of
  **the Smoke that Sings**. Its beasts live by the clock: herds graze, and
  go to the water early and late; lions sleep by day and hunt at dusk;
  hippos and crocodiles keep to the lake; flamingos go up together. Walk
  and most let thee by, run and they are off; elephants, buffalo, rhinos
  and gorillas run from nobody (`world/nyanza.rs`, `game/safari.rs`,
  `bake/wilds.rs`; console: `tp dzimba`, `tp the grass`).
- **The Library of Velaquara**, on Lantern Quay beside the mage's: an
  easel before the librarian, and behind it the library's pictures,
  paintings made in code in the game's own colours (see The Library of
  Velaquara).
- **The Powder Yard**, Velaquara's proving ground for black powder, with
  physics: light a powder keg or throw the purple and watch kegs, bottles,
  bricks and logs fly, tumble, bounce, roll and float, and test walls of
  brick, timber and stone break down blast by blast (see The Powder Yard).
- **Steam carriages**, with physics: Velaquara's arsenal tries them on
  its **Proving Ground** east of the Powder Yard (a crash wall, a slalom,
  a wet skid pad, mud, sand, a kicker to jump the canal and a banked turn),
  lends two to try there and sells them: the quick **steam phaeton** and
  the heavy **traction engine**, to drive anywhere in the city (see Steam
  carriages).
- **Walking trees** in the old woods of the North, as tall as an oak and
  slow to speak: friendly to everyone but orcs (see The walking trees).
- **Places**: a haunted graveyard (skeletons, zombies, a lich), an orc camp,
  troll hills and a dragon's lair. Karma, fame and a day/night cycle.
- Autosaves to the browser's localStorage.

## Look

The renderer aims for Ultima VIII: Pagan — the world is drawn into a ~320-pixel
wide buffer, then a WebGL shader snaps it to a 256-colour VGA-style palette,
with only a light ordered dither, and scales it up with nearest-neighbour
pixels. As a VGA game's was, the palette is picked for the art: fitted
(`tools/palette.py`) to the world as the game draws it, by day and night and
in every weather, so ground lands on its own tones in clean clusters, flames
and lamps keep their gold, and the dither shows only where light falls off.
Terrain uses seamless, world-anchored textures generated in Rust
(`src/tex.rs`), so no tile grid shows; terrain types meet on ragged borders.
The textures are shaded in steps, as on a pixel artist's ramp, cooler in each
darker step and warmer in each lighter one, and the grass grows in tufts of a
few fanned blades, lit at the tips. Thick ink outlines, a grim twilight
palette with fog and ash, Voronoi flagstones (laid in a few flat tones, each
stone with a hard one-texel bevel lit from the upper left), brick and timber walls, rock
cliffs, deep blue water, braziers and giant mushrooms. Every person and creature is a **baked sprite**, as Pagan's were rendered
from 3D models: `src/bake.rs` builds each figure from 3D shapes on a jointed
skeleton, poses it, lights it from the upper left, and then goes over it as
a pixel artist would: the shading is snapped to a few stepped ramps that
turn cool and violet in the shadows and warm in the light (skin alone shades
to a ruddy brown), each step laid in its own flat tone, a lone pixel that
breaks a cluster joins it, the top edge of every shape catches the light a
step brighter, the eyes in a face are always set down however small the head
(and heads, hands and feet are drawn a little large, as sprites are, so they
read), stray pixels come off the silhouette and pinholes are filled, and the outline is selective (a
deep shade of the colour it borders on the lit side, near-black ink on the
shadow side). It renders every frame in 8 directions (5 rendered, 3 mirrored) into an atlas the
first time that figure appears on screen. Animations follow Pagan's set: idle,
walk, combat stance, attack, block, kick, work (mining/chopping/fishing),
cast, hit, die, and falling down and getting back up;
corpses keep the last frame of the death fall. Horses have their own rig:
jointed legs that walk in four beats and gallop with the body rocking, a
mane and a tail that streams at speed, grazing, and saddle and bridle; a
rider is baked sitting astride the horse with the reins in hand, and the
whole figure is baked again for each coat. Four-legged animals, the
mongbat, the slime and the dragon have their own rigs (gaits, wing membranes,
squash-and-stretch). Baking is spread over several frames, a few milliseconds
each and nearest figures first, so play never stalls.

The ground under it all is drawn once into 256-pixel chunks that the browser
keeps as canvases and puts down each frame, with the water left as holes and
drawn live beneath so it still flows; the view scrolls in whole art pixels so
the chunks meet exactly. Zoomed out, that is the difference between a few
dozen images and thousands of textured polygons a frame.

The same baker renders the props — oaks, pines, dead trees, stumps, giant
mushrooms, barrels, crates, sacks, skull piles, statues, wells, wall torches,
banners, beds, tables, chairs, bookshelves, hearths, chests and the broken
rock of the mountains — so the world shares one lighting. Shops, the inn, the pub and the library are furnished,
and buildings wear hipped roofs (slate, shingle or tile, with smoking
chimneys) that lift away when you walk inside. Figures also run, glance
around, draw their weapon when combat starts, step in a fighting stance near
a foe, gesture while they talk, and turn through the in-between directions. Wounds leave blood on the ground.

Like Pagan's 320×200 on a 4:3 monitor, the picture's pixels stand 20%
taller than wide, and sprites are baked from the matching steeper camera so
figures keep their proportions. Every object in the world — doors, fences,
graves, the fountain, lamps, forges, tents, campfires — is a baked prop.

**Light and shadow** (`src/render/light.rs`) follow the hour and the weather.
Everything standing casts its shadow: its own baked sprite laid flat across
the ground as a deep blue-violet silhouette. Out of doors the sun throws it,
and the shadows swing round as the sun crosses the sky: long at dawn,
short about midday, long again towards dusk, fading as the light goes and
under cloud, rain, snow and fog, and gone at night. Near a fire, a lamp, a
torch or a brazier a second shadow falls straight away from the flame,
darker the nearer the light, the darker the hour and the greyer the sky.
The fires pool warm light on the ground and on whoever stands by them,
flickering (guttering in wind and rain, haloed wide in fog), faint in broad
day and strong at dusk and after dark. Under a roof there is no sun, the
room is a little dimmer than the street so its hearths and candles tell, it
stays lit by them through the night, and no mist, ash or fog drifts about
inside.

The street lamps' fire bowls, the wall torches and the lanterns in the great
tree are **put out by day**: cold ash in the bowl, a charred torch head, dark
lanterns. They are lit from dusk till dawn (campfires, forges, hearths and
candles burn at every hour). The **night** is light, not
paint (`Game::night_layer`): a layer filled with what light the hour leaves
(blue under the moon, brighter the fuller she is; old blood under the Blood
Moon; next to nothing under the ground), to which every fire, lamp, torch
and candle adds a warm pool of its own, and the frame is multiplied by it.
So the dark keeps its shapes, a lamp shows the ground and the folk near it
as they are painted and never brighter, however many burn together, wild
things stand a little out of the dark, and the roofs take little of what
burns in the street. Only a small glow hangs about each flame, and fog lies
thin after dark. You carry a **lantern** (`src/game/lamp.rs`),
and from dusk till dawn it is lit, baked into your figure (iron frame, a
flame behind the glass) in your left hand, or hooked to your right hip when
a shield is on your arm; it throws a flickering pool of warm light round you
that falls off into the dark like the others, and casts your **shadow** long
across the ground from the side it hangs on (and the shadows of whatever
stands near). It is a real thing in your pack: it **burns lamp oil**, a
flask lasting about a night, and fills itself from your pack when it runs
dry; with no flask left it gutters out and the night is black but for eyes
grown used to it. Use it from the pack to shutter it or open it again, and
a flask to fill it. Provisioners sell lanterns (24 gold) and oil (3 gold);
every new character sets out with a lantern and two flasks, and an older
save is handed them. The **lantern button** on the bar (or O) shutters and opens it and
shows the hours of light you have left, oil in the lantern and flasks in
the pack together. **Indoors at night** only the house you are in is lit: its
rooms are lit softly throughout and its own hearths and candles light
them the rest of the way, while the street outside stays as dark as the
hour. The other way about, a house's candles and hearths stay under its
roof: from the street a lit house shows only at its windows.

Fires **smoke**: a campfire sends up a column of wood smoke, a forge thick
dark coal smoke, a fire bowl or a wall torch a thin wisp (a fire under a
roof smokes up its chimney). The puffs are born dark at the flame, swell,
pale and thin away as they rise, each fire on its own beat, and they go
with the weather: a tall column in still air, leaning with a breeze that
veers through the day, beaten down low and thick by rain, torn away
sideways in a storm, swallowed by fog. The day turns through Pagan's six periods (Bloodwatch, Firstebb,
Daytide, Threemoons, Lastebb, Eventide).
Hit points and mana show as a red and a blue light that shrink toward zero.
People speak their lines over their heads, and your replies are red
keywords. With a mouse, the pointer is Pagan's direction arrow: short, medium
or long by how far it is from you.

The ground is terraced like Pagan's: land rises in up to four levels with
rock ledges between them. Roads and scattered slopes lead up and down, and
anything standing on high ground is drawn there. A ledge can also be
**climbed**, on foot (see Climbing below).
Larger objects (the inn's trestle table, hand carts) span more than one tile,
and whatever stands between you and the eye (trees, walls, roofs, towers,
the rock of the ranges) turns see-through inside a **circle of
transparency** about you, as in Ultima Online, and stays whole outside it.
The circle opens only while something covers you, and closes again as you
come out from behind it; nothing fades by a rule of its own. Its size (off, small, medium,
large) is the See-through button in the help window, and `seethrough` in the
console also sets how much shows inside it. Not even a tree's trunk stands in your way: you can push into
the thickest wood, at half your pace, and paths go round the trees where
that is quicker.
Townsfolk differ in build, skin, hair and clothes, and commoners wander the
streets.

The interface is drawn by the game too: inventory and toolbar icons are
modelled and lit like the props, windows are painted leather in bronze
frames, words spoken in the world use a hand-made pixel font, and the big
spells (fireball, explosion, flame strike, healing) are baked frame
animations.

## Controls

Tap the ground to walk, hold and drag to steer. Tap a creature to see its
name; in war mode (the ⚔ button, or Tab) a tap attacks it. Tap people to
trade, tap yourself for the paperdoll. To gather, as in Ultima, use the
tool from your pack (a hatchet, a pickaxe, a fishing pole) and a target
cursor comes up: tap the tree, the rock or the water (a hatchet is taken in
hand). Cancel, or Esc, puts the tool away. Walk straight at a ledge or
the rock of a range to climb it.
Tap your horse to mount, yourself to dismount. In Velaquara, tap a steam
carriage to climb aboard, then drag to drive it (see Steam carriages).
Tap a powder keg to light
its fuse; use an explosion potion and tap where to throw it; kick (F) with
no foe in reach boots the keg or bottle in front of you. JUMP (or Q)
leaps two tiles the way you are going or facing (three on horseback) over
anything low between: a berm, a fence, a crate, a keg, a ditch, onto ground
a level up or down off a ledge; with nowhere to land you hop on the spot,
and a long way down hurts (`src/game/leap.rs`).
Keyboard: WASD/arrows, Tab war mode, Space (hold) block, F kick, Q jump, E mount/dismount, X hide, T track, Z sleep, B bandage, H heal potion,
O lantern, P pack, K skills, J journal, C chronicle, M big map, L map window, R last spell, N sound, U music,
1–9 cast, ` console, Esc close.

### The developer's console

As in Quake, `` ` `` (backquote) drops a console over the top of the screen;
on a phone, open it from the foot of the Help window. Type a command and
Enter; Tab (or ⇥) completes commands, item and monster ids, skills and
place names, and tappable suggestions show above the line; ↑↓ (or the ↑
button) walk the history, which is kept between visits. Esc or `` ` ``
closes it. `help` lists everything; `help <command>` explains one.

| Command | Does |
|---|---|
| `where` | your tile, realm, ground level and floor |
| `tp <x> <y>` · `tp <place>` · `tp gate <n>` | go there at once (`places`, `gates` list them) |
| `god` | blows do no harm, and nothing kills you |
| `speed <×>` · `timescale <×>` | walk faster; run the clock and the world's turning faster |
| `heal` · `res` | full health and mana, poison gone; back from the dead |
| `kill [radius]` | slay your target, or every wild creature within the radius (not your pets, nor the farms' beasts) |
| `spawn <monster> [n]` · `mons [filter]` | summon beside you; list monster ids |
| `give <item> [n]` · `items [filter]` | into your pack; list item ids |
| `gold` · `skill <skill\|all> <0-100>` · `skills` · `stat <str\|dex\|int\|all> <n>` · `spells` · `karma` · `fame` | set the character |
| `time [day\|noon\|dusk\|night\|dawn\|0-1\|+days]` · `weather [clear\|rain\|storm\|fog\|snow\|auto]` | the hour and the sky |
| `season [spring\|summer\|autumn\|winter\|blossom]` | the season, or on to the first day of the next one named |
| `zoom <×>` · `near [radius]` · `seed` · `fps` · `clear` | the rest |
| `house` · `house build` · `house go` (or `tp house`) | where your house stands; raise one where you stand, as a deed would, without the deed; go to its gate |
| `economy [town]` | the books of the towns in this part of the world: prices, stores, what was made; `shut`/`open <town>`, `run <days>`, `trouble <what> <town>`, `calm` |
| `caravans [n\|ambush]` | the caravans, wagons and boats of this part of the world: list them, go to one, set bandits (or wolves) on the nearest |
| `bloodmoon` | tonight the moon rises red (toggle) |
| `carriage [phaeton\|traction\|course]` | a steam carriage of your own set down beside you (in Velaquara); `course` sets the Proving Ground out again |
| `quest` · `quest log` · `quest stage <title> <n>` · `quest end <title> <ending>` · `quest reset [title]` | the studio's quests: how each stands, what went wrong, set, end (to see what comes of it) or begin again |
| `lua <code>` | run a line of Lua as a quest would |
| `studio` · `studio export` · `studio import` · `studio reset` · `studio info` | the build studio: see below |
| `seethrough <off\|small\|medium\|large> [n%]` | the circle of transparency about you: its size, and how much of what stands in front shows inside it (default medium, 30%) |
| `fpscap auto` · `fpscap <n>` | draw about n frames a second: on a phone never more, on a computer never fewer, as its screen's refresh divides; on phones *auto* (60 while you move or fight, 30 at rest, 20 and then 12 when left alone a while), 60 elsewhere; 0 for no cap: lower runs cooler |
| `canvas gpu` · `canvas memory` | where the world is painted (after a reload): on the graphics card, as on phones, or in plain memory, as on computers |

The console's switches (god, speed, timescale) are not saved; `fpscap`, `canvas` and `seethrough` are. `fps` shows frames a second, the milliseconds of
script each takes and the screen's refresh rate, and names the GPU. Commands run
in `src/game/console.rs`; the console itself is the host's, in
`web/main.js`.

### The build studio

`studio` in the console (or **Build** at the foot of the Help window) opens it:
the same view of the same world, held still and lit by noon, with tools to
change it. Drag to look about; pinch or scroll to zoom; two fingers (or the
mouse's right button) move the view whatever tool is in hand. `tp <place>`
works while it is open.

| Tab | Holds |
|---|---|
| Ground | grass, dirt, paving, sand, water, bridge, boards, rock; raise, lower, level off, slope |
| Nature | every tree, plant, stone and crop, of any land, anywhere |
| Houses | twenty-one kinds of wall: drag a house out corner to corner, one to five storeys, furnished as a home, flat, lodging or store, a tavern, smithy, chapel, library, crypt, barracks, great hall, alchemist's or baths, or bare; tap a standing house to change its walls |
| Quarters | a whole quarter of a town in a land's way: drag over 12 to 48 tiles a side and it is levelled, given streets, lanes, lamps and gardens, houses and shops, a square with a fountain if there is room, and folk; what is built there already is left |
| Alter | storeys added and taken off, doors, inner walls and archways, a storey furnished anew or emptied, a house pulled down (the land's own too) |
| Shops | the eight trades, ready furnished, keeper and all, in any walls |
| Walls | castle, fort, mud, Roman and Great Wall, gates, fences, hedges; in a line, or *All round* a rectangle |
| Furniture, Town | things one at a time, turned either way; rugs dragged out; signs with words of one's own, and names on the map |
| China, Rome, Nyanza, South & desert | what belongs to those lands: a moon gate, a triumphal arch, the tower with no door, a baobab. They may stand anywhere |
| Folk, Beasts | townsfolk by trade, and any creature: one, or a den of up to twelve that fills again a minute or two after any are slain |
| Pieces | parts of the world copied and kept, to set down again |
| Drawn | pixel art of one's own |
| Quests | what the people of the world want done, and those people |

*Look*, tapping someone, makes a person of them: a name, a face, a robe
and hair of any of some colours, what they
say, wares of their own, and a day of their own, a place for each hour. *Erase* takes things away (a tap: people too), *Move* drags a thing or a person
elsewhere, *Pick* takes what is tapped as
the thing to build with, *Copy* takes a piece of the world, whole houses and
folk included, to set down elsewhere (turned, if wished; *Keep this piece*
puts it under Pieces). *⋯ → Go to a place* jumps about the world, and *Find…*
searches everything there is to build with. *Roofs* lifts every roof, ▲▼ go up
and down the storeys of the house in the middle of the view, and all is undone
with ↶ while the studio is open. Keys: V look, B build, E erase, P pick,
C copy, M move, R turn, G go to a place, / find, Z and Shift+Z undo and redo, [ ] brush, Page Up and Page Down
storeys, WASD or arrows move.

**Where it is kept.** The world is still made from its seed; what is changed
is a *plan* laid over it (`src/world/plan.rs`): the tiles, houses and folk
touched, as plain text. It is kept in the browser, for every character there.
*⋯ → Export the plan* (`studio export`) gives it as `plan.txt`; put in the
repository as `web/studio/plan.txt` it is part of the world for everyone. A
browser's own plan lies over that one.

**Trade** has a tab of its own. *All the towns* lists them by land; tap one
for its books: what it can make and what its people want in a day, how its
prices and stores stand, how much work its people can do, its roads (open or
closed, the days on the way, the freight) and what can go wrong there, to be
begun or ended. *1, 10 or 100 days on* runs the towns ahead to see what comes
of it, and *How often things go wrong* is set for the whole world. **Found a
market** puts a new town in the books, up to four: tap an open place well
away from the others and give it a name. A small town goes up there, built as
that land builds: a street or two of houses, a Provisioner to deal with, a
tavern and a smith if there is room, a watchman, and a road to the nearest
town, by the old roads as far as they go and over water by a bridge. Where
one has built already, that is the town, and only the road is added. It
trades with its two nearest neighbours. A founded town that is fed and has lively trade draws
families, up to ten, and builds each a house on open ground by its streets,
in scaffolding first, while the player is elsewhere; cut off or hungry it
loses them again and their houses stand empty (`src/game/growth.rs`; kept
with the character, not in the plan). At five families it lays out a market
place, where a banker can be found, and at ten a landmark with a guard and a
healer by it, each as its land has them (`src/bake/towns.rs`): a tea pavilion
and a drum tower in China, a market cross and a beacon in the North, a
garlanded well and a hill shrine in the tropics, a shaded cistern and a
lantern tower in the desert, a round market and a victory column in Rome. The
same ten are in the studio, under *Great works*. A town with a market place
has stories too: whoever speaks for it (a reeve, a headman, an aedile) stands
by the market and calls out, and one tale leads to the next, a day apart: men
who take one thing in ten from the carts, a cart that never came, a boundary
stone that walks, a light that answers the landmark, and the day the town
keeps for whoever founded it. Each can end well or badly, and the town's luck
turns on it. They are quests in Lua (`src/game/stories/`), filled in with each
town's people and places by `src/game/petitions.rs`. All of it can be undone
and is part of the plan (`trade make town grain = 60`), but for troubles
begun and days run, which are of the game being played. The code is
`src/game/studio/ledger.rs` over `economy::Book`.

**Quests** are filled in on a form (who asks, steps to slay, find, go, touch, speak,
bring or watch a scene, a reward) or written in Lua; a form can be gone on with as Lua. They are
part of the plan. How far each has come is saved with the character.

**Sharing one.** *Share*, at the foot of a quest, sends it as a link or a file, with
those people of the studio's who are in it and the pictures it sets up
(`src/game/studio/gift.rs`). The link holds the whole quest, packed, after the `#`, so
it goes through no server; a quest too long for that goes as a file. Whoever opens the
link, or takes either under *Quests → Bring one in*, is first shown what it is. It
is added beside what they have, under a number that is free; somebody of the same name who is there already keeps their
place and plays the part. Anything that is more than a quest (land, houses, a den
of dragons) is turned away. What was built for it does not go along: for that, export the plan.
A game on an iPhone's Home Screen keeps its own plan, apart from Safari, where links open: there, paste the link.

```lua
local marta = person "Marta"              -- someone given that name

marta:topic("Ask of the cat", function()  -- something to speak of with her
  if has "the cat" then
    take "the cat"
    say "My darling! Take this."
    give("gold", 100)
    finish "Marta has her cat again."
  else
    say "He is gone, and there are wolves about."
    if choose("I will find him", "Not today") == 1 then
      journal "Find the cat, and mind the wolves."
      lay("the cat", spot(150, 122))
      foes("wolf", 3, spot(150, 122))
    end
  end
end)
on.found("the cat", function() journal "Take the cat to Marta." end)
```

Thirty-nine come with the game (`web/studio/plan.txt`), to be played and to be taken
apart in the studio. Made with the form: *A Letter to Velaquara*, from the
square where the game begins, and *The Lamp in the Ward*. Written in Lua: *The
Heron's Mask*, a murder in Velaquara with eight clues, three suspects and
several ends, wrong ones among them; *The Tree That Forgot*, a song in three
parts to be gathered from the three elven towns; *The Tenth Fathom*, of a
surveyor who went into Saltgrave, which goes by how much of his book is read;
*The Loaf on the Sill*, of who buys bread by night in the first town with a
dead king's money; *The Moon Does Not Look Up*, of a reflection that has walked
away; *A Star by Appointment*, of a machine with three rings to be set; and
*The Tide That Would Not Turn*, which follows on from those two and from how
they ended (`kept("A Star by Appointment", "ending")`). In China: *The
Eight-Legged Essay*, of an examination paper sold in Chang'an before the day;
*The Weaver's Reflection*, after the old tale of the white snake, in Suzhou;
*The Cold Kiln*, at Jingdezhen; *The Ninth King*, at Thornmere, and
*The Stone in Her Shoe*, which goes on from it into Vathmor; *The Short Noon*,
at Kanakpur, where somebody is drinking the daylight, and is found by taking
the bearings of three shadows; *The Twelfth Game*, in Starfall Vale, of a peace
that lasts as long as nobody finishes a game of chess; *Eight Horses*, at
Maidenburg, who cannot pull apart two bowls with nothing in them; *Fifty Years, Nearly
New*, in Velaquara, of a man who buys the hours that nobody wants; *A Lamp and a
Cloth*, in Chang'an, where a shadow-player must show a general the wife that he
never quite met; *Half of What Was Said*, at the Scarlet Parrot, where the only
witness is a parrot who knows how everything ends, if one can begin it; *What
the Hands Said*, at Kanakpur, of an old dancer who has only her signs left; *The One Who Stepped
Down*, at the Hall of Mirrors, of a dancer of stone who is gone from her place,
and a face to be put together from what three people saw; *The One With No Name
On It*, in the Town, which can only be begun at midwinter, of five parcels and
four tags; *Hush*, at Hrafnvik in Hrimland, of five people who were each woken
by one word, and what is under the ice; *Who Is It?*, there too, of a dead man
who cannot say his name at the gate, since it is on his stone and is wrong;
*Out by a Grain*, inside the greatest pyramid, where nobody has got through in
three thousand years, for one light weight in nine; *Short Weight*, in the
spice market of Zafaran, of what comes to a window at night; *The Door in the
Tower*, at Dzimba in Nyanza, where six birds are to be turned each to what it
watches; *The Trial of the Lion*, there too, before a court of beasts, of one who
says that he did it; *The Fourth Was Laughing*, at the Hall of the Evening Star
in Amberwood, of a dance for three with a place kept in it, whose steps are to
be got from what the others do about it, and who may come and dance them;
*It Has Sat Down*, at Hollowbrook, of a house on hen's legs that is broody, whose
three ends go by what the witch who lives in it has come to think of the player;
*Nobody Is Steering*, at Skarvik and the Howes, of a boat that has been nine years
coming in, a puffin who limps, and a dead jarl who has not been contradicted since
his funeral (by night the boat is to be seen from the end of Skarvik's pier);
*The First Thing He Stole*, at Duskhold, of a mender of spoons whom they call Nobody,
the captain who has been nineteen years after him, and a line in the book in which
everybody is (it is begun by day, whether or not one is of the thieves' trade; the
scripts can ask that: `player().thief`);
*The One Who Said No*, at the Kiln in the Bonemarch, of men of clay who do what is on
their slips to the letter, and one who has begun to argue;
*The Hour That Was Struck Out*, on the Lotus Isle and in Reckoning, of a water-clock, two
sums and a pearl;
*The Man Who Drowned Twice*, Inspector Quitéria's second case (for whoever has told the
first), of a man whom she buried two years ago: what people say is noted, and two things
that cannot both be so are laid side by side;
*Good for Everything*, in the Town and round the alchemists, of a medicine that is a
little weaker in each town that it is sold in: whoever tastes it knows one thing of it,
and a row of bottles says the rest (it wants three cure potions, brewed or bought);
*The Other Bell*, on the North's northern shore and in the village, of what the island of
Grumholm is looking for when it walks into towns, and which of three bells it is (it
behaves otherwise afterwards, by how it ended);
and, made with the form, *A Hold Half Empty*,
round all three for a captain at Quanzhou.
The journal's second tab lists them all (`src/game/ledger.rs`): those under
way, those not begun, the nearest first, and those told. Each has a page of its
own, with who begins it, a star on the map for them or for the moongate on the
way, and its endings. An ending has its name once somebody has found it; the
browser remembers that for all the characters played in it.
A quest that has been told has **Play again** on its page: it begins from the
beginning, its people back where they were and thinking what they thought, and
what it built gone. The endings found stay found; the gold, fame and karma are
not given twice.
The tests play them through (`src/game/script/tests.rs`).

Three of these are set in places laid out in the same plan, to be gone to for
their own sake: **the Moonwell** (`tp 211 86`), a pool on the slopes above the
elven valley, ringed with moonstone arches and flowers that light after dark,
**the Glass Oasis** (`tp 211 371`), where lightning has turned the desert
to coloured glass about a lagoon with a brass star-machine in it, and, a walk south of it, **the
Whale's Shore** (`tp 204 383`). What they are
made of (`src/bake/wonders.rs`, `src/bake/shore.rs`) is in the studio's Nature and Town. Moonpetals,
waybread, rose tea, starglass, a moonsilver sword and a cloak of stars are to
be had by the quests; the baker and the tea boy sell some.

*Help* in the editor lists all a script can do: creatures, people sent about,
places reached or touched, hours, things built and cleared in the world, and
scenes, in which the camera and the people are the script's
(`src/game/scene.rs`). The Lua is the game's own
(`src/lua.rs`: the language but `goto`, with `string`, `table`, `math` and
`coroutine`; no files, no network, no clock), and each time a script is run it
has so many steps and so much memory, so a faulty one is told of with its line
and stops nothing else. In the console: `quest` (how each stands), `quest log`,
`quest stage <title> <n>`, `quest reset [title]`, and `lua <code>`.

**Pixel art.** The game's own art stays in code: small models baked to pixels
as the game starts (`src/bake.rs`). For what is quicker drawn by hand the
studio has an easel: up to 128 × 128 pixels in the game's own 256 colours,
from nothing or from any of the game's things, standing or lying on the ground;
what lies flat can be painted with the brush, as paving is.
A picture may have up to eight frames and move through them, and may give
light, in the colour of its brightest pixels. These are text too, rows of palette numbers in the plan, so they are kept,
exported and read in a diff with the rest (`src/bake/art.rs`).

Not to be changed: the moongates and other ways between realms,
and the player's own house (which goes with the character, not the plan). The
code is `src/game/studio.rs`, `src/render/studio.rs` and `web/studio.js`; the
quests are `src/game/script.rs` and `src/game/script/form.rs`.

### Keeping it smooth (and the phone cool)

The world is drawn as vector shapes that Rust lists and the page's canvas
replays every frame, so the work per frame is the length of that list.
What doesn't move is drawn once into canvases the page keeps and only put
down after: the ground in square chunks, and each roof whole (a town's roofs
were nine tenths of the list, every shingle a polygon). A roof cut by the circle
of transparency comes from the cache too: the page keeps a
copy of what is under the circle and lays it back over whatever covers it. Figures are baked into
sprite atlases; the loading screen bakes the props, the great trees and
everyone in view first (`preload`), so play starts without stalls. Frames
are capped (`fpscap`), the screen isn't kept for reading back, and atlases
go from wasm memory to their canvas without copies.
An iPhone's Safari also caps the memory a page's canvases hold (224 to 384 MB),
counting those no longer used until it collects them, and past the cap hands
out no more. So a canvas done with is emptied at once (`freeCanvas`), nothing
is drawn behind the loading screen, and that screen lasts 8 seconds at most
(`WARM_MS`): whoever isn't baked by then is baked during play. An error in one
frame no longer stops the game; if they keep coming, the loading screen says why.
`cargo run --release --example perf` reports a frame's cost.

Computers differ from phones in three ways. Their screens may refresh 75, 90,
144 or 165 times a second, which 60 doesn't divide, so frames keep to whole
refreshes at or above the cap (`skipFrame`; 144 Hz draws 72, where it used to
draw 48). They have millions of pixels to fill, so the palette shader runs
once per art pixel into a small texture and only the blowing up runs per
screen pixel. And the art buffer, small as it is, is painted in plain memory
rather than on the GPU (`IN_MEMORY`), as hundreds of small shapes cost more to
set up there than to paint.

How it feels to move and fight: a walker keeps an even pace through the
tiles (the time left on reaching one goes on to the next); the camera keeps
the player in the middle exactly and is snapped so they hold one pixel of
the screen, and figures stand on whole art pixels, so nothing shivers; a
tap-walk across open ground goes straight rather than zigzagging along the
grid; blows land when the blade does, about half way through the swing;
criticals, knock-downs and kills are felt (a moment's hit-stop), and a
heavy blow on you shakes the view. On a phone the frame cap is *auto*: 60
while you move or fight, 30 at rest, and any touch draws the next frame at
once. `cargo run --release --example feel` measures the walking.

## The map

Tap the radar (or press M) for a map of the realm you are in (see The
realms and the moongates), drawn the same way round as the game: pinch or
scroll to zoom, drag to look about, and tap a spot to walk there. It names
the places of note (the great ones always, the small ones close up, as the
world pack names them), marks the realm's **moongates** as rings of standing
stones about a blue gate (grey while it is shut), each named for where it
leads, shows folk and creatures near the player as the radar does, and marks
where they are walking and their corpse. Its buttons open the list of places
(L) and the Chronicle (C).

## The realms and the moongates

**The Waning North** is the world, and the only one to choose on the title
screen. The tropics, the desert, the Ethereal Void, the two empires,
Rome and China, and the city of Velaquara are realms of their own within it (`src/world/realms.rs`),
and nothing joins them but the
**moongates**: where the tropics and the desert begin, the land falls away
into a seam of nothing that no one walks, swims or climbs over and no eye
sees across. The game draws only the realm you stand in, and the radar, the
big map and the list of places show only it. The old roads over the southern
passes run out at the edge.

The gates stand in pairs, each a ring of standing stones about an oval of
light the colour of where it leads (blue to the North, green to the tropics,
amber to the desert, violet to the Void); step into one and you come out
beside its pair, on horseback or on foot, alive or a ghost, and the journal
says where you are:

- **the North and the Void**: the ring east of the town, which opens only at
  night (see The Ethereal Void);
- **the North and the tropics**: below the eastern pass over the southern
  range, where the road went down to Kanakpur;
- **the North and the desert**: below the western pass;
- **the tropics and the desert**, on the incense road between Suryagarh's
  sea gate and Shabwa;
- **the Void and the tropics**, between Suryagarh and Kanakpur, and **the
  Void and the desert**, out on the open sands east of the oasis;
- **the North and Rome**, crimson and gold, on the western shore far west
  of the village, and **the North and China**, jade green, beyond the
  eastern range by the eastern sea;
- **the Void and Rome** and **the Void and China**, west and east on the
  Isle of the Gate, their pairs out in the southern hills of each empire;
- **the North and Velaquara**, coral and rose-gold, in the fields south of
  the town, coming down in Moonrise Square in the middle of the city; and
  **the Void and Velaquara**, north-west on the Isle of the Gate, its pair
  among the drowned houses of the Sunken Ward (and like every gate on the
  land into the Void, open only at night).

The Void is the crossroads of the realms: on the Isle of the Gate, beside
the gate home to the North, stand gates to the tropics, the desert, Rome,
China and Velaquara, so
from any realm you can go into the Void and out again to any other. The
gates on the land that lead into the Void open only at night; all the
others stand open at every hour.

## Mountains and the elves

The land is 240 tiles across and 400 from north to south. A great range, rugged and high-footed, runs down
the east, and a lower one across the south; old tracks climb over both through
passes.

The mountains rise from the ground around them towards the heart of each
range (`Map::rock_depths`, `rock_height`): broken rock at the edge, then
steep slopes climbing a level and a half for every step inward, to ridges
and summits a dozen levels up. The rock is drawn as one surface over the
whole range, each tile's piece of it lit by how it slopes, from the upper
left like everything else, with a dark line where the light breaks over a
fold. Snow lies on the gentler slopes above the snow line, which comes down
with the season: the highest peaks in summer, the upper slopes in spring
and autumn, further down in winter; none in the tropics.

**Climbing** (`src/game/climb.rs`): walk straight at a ledge with no slope
to it, or at the rock of a range, and you climb it, slowly, hand over hand.
Only on foot and one step at a time, and only the lower slopes of a range
(the first two steps in from its edge); above them it is sheer rock and
ice, and the passes are still the way through. A climb can fail: you lose
your grip, slide back down where you started and are hurt by the fall.
Climbing is a skill like the others, learnt by doing it: the better it is
the surer your hold, a ledge is easier than the rock, and going up is
harder than coming down. Three elven places lie beyond them, each guarded and untouched by the
Shadow: a hidden valley in the eastern range, its pale stone halls under
silver-blue roofs with starlit spires; a town of golden trees in a clearing at
the heart of a deep wood; and a haven on the eastern shore, where a white ship
with a swan's prow lies at the quay. The elves are tall, slender and
long-haired, and speak of stars, ships and the long years. Roads with guard
posts run to each.

## Karak Dhum, the dwarf hold

North of the elves' valley the eastern range closes round **Karak Dhum**
(`src/world/dwarves.rs`), a hold hewn into a high bowl of the mountains and
walled in by rock on every side. A road climbs to it from the valley road,
and another runs up to the old pass over the range.

- **The gate** is a passage cut through the west face between battlemented
  walls of dark granite, with a gatehouse tower either side of its mouth and
  statues of the old kings on the forecourt, where the gatewardens stand.
- **The hall street** runs from the gate to the mines. Along it stand squat
  granite halls under heavy slate roofs with bronze ridges, a band of bronze
  knotwork round their walls and every chimney smoking: the forgemaster, the
  stone-priest, the runecaster, the vault-warden, the outfitter and the
  brewmaster's alehouse with rooms upstairs. The **King's hall** stands at
  its head, the King on his throne inside.
- **The great forge** is an open yard of forges and anvils where anyone may
  smelt and smith, and **the mines** are a gallery driven east into the rock,
  ore carts standing in it and rock all round to dig.

The dwarves stand a head shorter than a man and twice as broad: ruddy,
bearded (the men to the belt), in wool and leather of earth colours, miners
with picks and hoods, smiths with hammers, gatewardens in mail with axes and
round shields, the King in crimson with a gilt crown-helm and a white beard.
They have their own names and talk. The hold is guarded, peaceful ground,
and the Shadow cannot reach into it.

## The tropics

South of the southern range the land runs on into the tropics
(`src/world/south.rs`), past where the old southern shore used to be: the
land ran 320 tiles from north to south (now 400, with the desert), and the north
comes out of a seed exactly as before. The line runs along the range's foot
and bends south round the elves' wood. Below it the grass is a deep, wet
jungle green with fallen blossom, the earth is red laterite, the beaches are
wide and pale, and the trees are coconut palms, banyans hung with aerial
roots, and stands of bamboo; the lower rock is jungle-clad hills. Tigers
hunt the jungle, great spiders and slimes keep to the wet. There is no
snow: winter is dry and hazy, and summer brings the monsoon, rain and
thunderstorms most of the season.

High in the tropic hills, the three places with the most open grass hold
**bamboo groves** (`src/world/bamboo.rs`): thick stands of bamboo that crowd
out the trees, walked through like tall grass. **Giant pandas** live in
them (`src/game/panda.rs`, their figure in `src/bake/panda.rs`), two to a
grove: white bears with black legs, shoulders, ears and eye patches. A panda
shambles about, then makes for a stand that still has leaves, sits back on
its rump and eats, a stalk held to its mouth in both paws, now and then
munching aloud. Every meal eats a stand further down, and one eaten to the
ground is a few stumps for four minutes until it grows again. Pandas are
gentle: struck, they lope away, and killing one costs karma and weakens no
place of the wild.

Down on the low grass, where there is the most room and water near, roam
three **elephant herds** (`src/world/elephants.rs`, their ways in
`src/game/elephant.rs`, their figure in `src/bake/elephant.rs`): a tusked
bull, cows and a calf to each, the eastern kind with its domed head, its
hump of a back, and small ears freckled pink at the edges, mud caked to the
knee. They amble about, and now and then one stops to feed, its trunk
tearing up grass and curling it to its mouth. Left be, a herd leaves the
player be. Come too near the calf, or crowd the bull, and the nearest cow or
bull turns, ears spread and trunk raised, and trumpets a warning: back off
and it lets it go; stay, and it charges. Strike any one of them and the
whole herd comes on, rearing and stamping, while the calf squeals and runs;
their fury lasts until the player is well away. Killing an elephant costs
karma and weakens no place of the wild, and a bull's two tusks come away
with it: ivory, which only the bone-peddler will buy, asking nothing. A
grandmaster tamer can make one a pet.

In Suryagarh, in the open ground under the south-west wall, is the Raja's
**elephant yard** (`src/game/mahout.rs`): two tuskers in his war-cloth, a
crimson caparison fringed with gold over the back, a cloth down the brow,
their tusks capped in brass, and **the mahout**, who sells one for 2,400
gold and takes a horse in part payment. Ridden, a war elephant is the
player's steed as a horse is: tap it to climb up onto its neck (the rider
sits as a mahout does, knees behind its ears), tap thyself to get down; left
standing, it follows, and the mahout's boy fetches it. It goes slower than a
horse, but only a blow twice as heavy unseats its rider, and in the dark it
feels the ground with its trunk instead of stumbling. Its tread is a deep
thud. It will not board a boat, or take stairs.

**A mammoth** (`src/game/mammoth.rs`) is not for sale. **Ulfa Long-Rope** minds
the clan's in a yard outside Hargath's gate, in the Bonemarch. Their calf has
gone down the road after a butterfly, and is under the Ribs with bone hounds
round him. He follows whoever comes near, sits down if he is left more than a
dozen steps behind, and has to be walked home; then his mother makes up her
mind. She is ridden as an elephant is, and slower still. Any provisioner of a
town that trades will **load her**: two and a half caravans' worth, which is sold
to the provisioner of whatever town she is ridden to, with no wage and no
bandits' share. Wolves and jackals go another way when she is about, and a kick
from her neck is a **stamp** that throws whatever stands close off its feet (once
in seven seconds). One has one beast at a time: Ulfa keeps the horse, and
changes them back. In the console, `mammoth` brings her and `mammoth calf` goes to
where he is.

**The two thrones** (`src/powers.rs`, `src/game/thrones.rs`). **Empress Sujavani
Lilavati** wins a town by being of use to it: rice, a lamp, somebody who knows
about dykes. **Ozmar Vanth**, Emperor of the Counted, buys what a town owes, and
then it is his. Between them are the **pirates** of Port Sorrow: the stronger they
are, the more goes missing off the ships over the open sea (so it is dear in the
towns, and cheap on their quay), and now and then they raid a harbour and take
people to the Locker. It is a page of numbers, turned at dawn; the Chronicle tells
how it goes. Either throne has errands; a town that is one of theirs has an envoy in
its square, and the Emperor's towns can be bought free. Bettany Fathom takes money
to let one's own caravans by. In the console: `powers`.

Whose turn it is does one of a few things. She sends rice, or her ships after the
pirates, pays what a town owes him, lights lamps where nothing is the matter, or, when
she is losing and nothing else has helped, marches. He buys debts, arms the pirates, buys up
the bread of a town that does too well, has a lie put about between two neighbours (it
may end in a war), or squeezes the towns he has. Either may offer a truce; he keeps it as
long as it pays. Serve her well and there is a present on its way, and a price on your
head. Ask their envoys, or themselves, why they did it.

**Bellwether Moss** (`src/game/moss.rs`) is in Hollowbrook some mornings, with a
kettle and a heron: tea, a riddle, and what the two thrones will do next (`moss`).

**The mammoth race** (`src/game/race.rs`) is run once a day, by daylight, from
Hargath's gate past the Jaw and under the Ribs to the gate of Zhurr: some
twenty-five seconds of it. **Ivo Half-Price** has the string, a table and a slate
with the day's odds. The clan's three stand there until they have run: Hroc on
Avalanche goes off too fast, old Sunniva on Grandmother never changes her pace,
and Dagr on Mischief waits for the Ribs. Bet on one of them, or on thyself, and
watch; or ride. Left to herself she keeps to the road (steer, and she goes where
she is told). **HUP!** (the button, or the space bar) is two seconds at a gallop
for a quarter of her **breath**, and one who is asked when she has none blows, and
walks. A stamp puts the others off their stride. The first gets the purse, which
grows, as the three do, with every race won; and the first time, flowers. What the
clan's do is reckoned by the clock and costs next to nothing; a race under way is
not saved, and what was paid for it comes back. In the console, `race` puts one at
the string, and `race watch` beside it.

**The Boar's Table** (`src/game/revel.rs`, `src/bake/revel.rs`) is what the clan does
when somebody has won the race: a feast by the stone at Hargath, on the first night
that the winner is there. Eat, propose a toast, dance in the ring (Dagr), hear how it
was with the giants (Old Sunniva; three tales, a night each), and drink against Hroc,
who can take from three to six horns and does not know which. Too many, and it is
morning. The first time he goes under, his own horn is thine. In the console, `revel`.

The tropics are a realm of their own, reached by the moongate below the
southern range (see The realms and the moongates). Its two cities are built
in the Indian style, and a road joins them:

- **Suryagarh**, a fort city of red sandstone: curtain walls with rounded
  merlons, bastions and three gates, the Raja's palace (a marble hall and a
  great white dome over a sandstone hall, the Raja on his throne inside), a
  temple, a stepped tank in the square, and the trades in havelis round it.
- **Kanakpur**, a temple town on a bay: a great temple, ghats stepping down
  into the sea, a tank, havelis and a bazaar along the cross street.
- **Hill forts** (`src/world/forts.rs`): **Kesargarh** on the jungle hill
  north-east of Suryagarh and **Meghgarh** on the heights above Kanakpur.
  Each hilltop is levelled into a plateau and ringed by a red sandstone
  wall that follows the brow, with round bastions along it and a pair at
  the gate; the road climbs the terraced flank in switchbacks. Inside, the
  palace under its white dome where a Rao, a Rana or a Rani holds court, a
  stepped tank, an armoury, a shrine, the garrison's tents and fire.
- **Kamal Mahal**, the lotus palace, on an island terrace in the lake north
  of Suryagarh, a causeway out to it from the road: a domed palace with
  kiosks at its corners, a fountain and lamps on the terrace.

Havelis are lime-washed under flat roof terraces behind pierced parapets,
with domed kiosks (chhatris) at the corners, a stair hut, water pots and
washing on the line; their windows are arched, latticed jharokhas under
little hoods. A temple's shikhara climbs in curved courses with a rib up
each face to a ribbed amalaka, a gilt pot and a saffron flag, and inside it
the priest heals the sick and raises the dead. The streets are red
flagstone and the rugs are cotton dhurries. Its people have their own names
and talk: sipahi guards in red coats and saffron turbans with brass shields
and talwars, men in turbans and white, women in saris with the end over the
shoulder or the head, the Raja in gold, the priest in saffron.

## The walking trees

In the old woods of the North (the thickest stretches of trees, away from
any building or guarded road) the **tree-folk** still go about, two or three
to a wood: as tall as an oak, a bark-clad trunk striding slowly on two
root-legs, long branch-arms with twig fingers, a face in the bark with a
green glimmer under a heavy brow and a beard of moss, and a crown of leaves
that greens in the spring, turns in the autumn and stands bare and snowy
in the winter (`src/game/treefolk.rs`, `src/world/treefolk.rs`,
`src/bake/treefolk.rs`). Each has its own name: Oldbark, Mossbeard,
Deeproot, Greyleaf…

They are **friendly to everyone, unless you are an orc**. One wood lies near
the orc camp, and an orc that comes within sight of a walking tree is
hunted down with a booming war-cry and beaten into the leaf-mould; the orcs
turn and fight back. A warband marching past an old wood may not get
through it, and the orcs a tree kills thin the camp like any others.

Tap one at peace and it **talks**, unhurried, humming and booming between
its words: its name the first time (as much of it as a two-legs can hold),
then whatever is on its mind; a warning when orcs are about; drowsy
mumbling in the winter. They mutter to themselves as you pass.

Strike one and it fights you back, but trees forgive, slowly: walk well
away and it lets the matter drop. Felling one costs karma and weakens no
site of the wild, and it is a long while before another wakes in its wood.

## The witches of the woods

Six witches live deep in the woods of the North, and never in the same woods in
two worlds (`src/game/witches.rs`, `src/world/witches.rs`, `src/bake/witch.rs`).
Three keep a **cottage**: wattle and thatch, none of it straight, a pot on the
boil in the yard and a skull on a post at either side of the way in. Three live
in a **hut on hen's legs**, which struts about its clearing. Tap it at peace and
it is asked, as is the custom, to turn its door: it kneels, and she comes out to
see who it is. Walk away and she goes in, and it gets up. Strike it and it
kicks; it lets the matter drop when one runs.

A witch sells herbs and potions, and besides:

- **reads the bones**, once a day, for nothing: how long until the red moon,
  what troubles the towns, which way another of them lives;
- **fills bottles out of the pot** for any two herbs and 12 gold. It is one
  thing or another, and sometimes it is a hen;
- **takes off a curse** for half of a healer's price, but keeps the virtue;
- may be told that her house is ugly. For half a minute after that, one is a
  hen, and can neither fight nor cast.

A seventh, Baba Yelka, sits on a bucket at Hollowbrook with her back to a house
that she says is not hers (the quest *It Has Sat Down*).

By night, now and then, one of them goes over on her broom. In the console, `tp
witch 1` to `6` goes to each, `witch hut` asks the hut near by, `witch talk`, `witch fly` and
`witch hen` do what they say.

## What the townsfolk think of you

Everyone remembers (`src/game/hearts.rs`). Slay a monster before their eyes and
they think better of you; insult them with a price, or a witch with a word about
her house, and they think worse. It fades by a point in two days and is kept in
the save.

- **A monster comes near:** they run, throw stones at it, shout for the others,
  or stand and stare. In town the guards take two or three seconds to come, when
  you are there to see it.
- **Haggle**, once a day with each shopkeeper: they come down fifteen or seven in
  the hundred, or not at all, or take it ill and ask ten more. What the towns
  trade in between them is not haggled over.
- **They come across you**, once a day: a friend greets you or gives you
  something; whoever bears a grudge turns their back, warns the neighbours, or
  lets it go.
- **Have a drink on me** makes a friend slowly. **I ask thy pardon** mends what is
  broken; whoever cannot bear the sight of you will not trade till you do.

Which it is is a lot drawn on odds, from their trade, their courage and their
regard for you, or from the decision server (`server/`), which is asked ahead
about at most five people near you every two and a half minutes. Without its
answer the game goes by its own odds. In the console `folk` says what those near
you think, and by whose word they go; `folk 70` sets it. A quest can ask it, and change
it: `p:regard()`, `p:think(15)`. A witch lets nothing go by herself: one begs her
pardon.

### What a day has in it

At dawn it is settled what the day is to bring (`src/fates.rs`, `src/game/fates.rs`):
by the decision server, asked once the day before about all of it, or by the dice.
Nobody says which. Why it is what it is can be heard in the street. In the console:
`fates`, and `fates tale beset`, `fates rival challenge`, `fates bond wed` and so on
to have one happen now.

- **The teller** (`src/game/teller.rs`) settles what your own tale has in it next. It goes
  by how hard pressed you have been, how long nothing has happened, your purse, and
  how the country does: after a bad day come rest and a kindness, after idle ones
  something comes over the hill. A merchant is beset by robbers, or somebody lies
  hurt, or a family on the road wants bread; a messenger brings a present; an old woman
  says, for ten gold, something that is so; robbers want your purse, and may be
  paid, or fought; or fortune, good or bad, comes to a town near by.
- **The one who goes the same roads** (`src/game/rival.rs`). There is one other adventurer,
  always the same, who comes on the second day and remembers all that is said and done
  between you: ask *What is it between us two?* They set troubles right before you do,
  ride with you for a day and shoot, bring you things, boast, tell tales about you, steal
  your purse, ask for a duel, and make it up. Nobody dies of a duel; what was
  stolen can be won back in one. The Chronicle says where they are and how you stand.
- **The townsfolk between themselves** (`src/game/lives.rs`) make friends, court, marry in
  the square, fall out (the sooner where bread is short), make up, and now and then
  leave town for a while. Two who are something to one another stop for a word the
  oftener. You may carry a word between two who do not speak, or a flower, or wish
  them joy. The town's page, under **Cities**, has what is told of it.

### The crow: looking on

The bird under the zoom buttons (or **Look on** under **Cities**) lets you leave your
body where it is and see what a crow sees, over any town (`src/game/crow.rs`). It goes by
itself where something is going on, and tells you what you are looking at. *Go on* sends
it to the next thing, *Elsewhere* to a town there is news of, and *Let the hours fly* makes
a day of the game pass in about two minutes. Tap somebody and it keeps to them, into the
inn and home to bed, and says what there is to know of them; drag to go where you
like. Nothing befalls you meanwhile, and no quest goes on. In the console: `crow`.

What there is to see are little acts of the townsfolk (`src/game/doings.rs`), which follow from how the
town does: a line for bread where it is short, a burial where there is a fever, drill
where there is a war, a speech for whatever the council has settled on (the louder side
gains a little by it), two who have fallen out having it out, two who are courting
out walking; and dancing, a goose at large, a cutpurse, a beggar, a prophet, a drunk.
You come upon them on foot as well, if not as often. In the console: `doings`, and
`doings speaker` and so on. To read an hour of it without playing:
`cargo run --release --example watch`.

### In the streets

Two of the town's people who have nothing to do will stop and have a word
(`src/game/streets.rs`). What they say is so: what is dear in that market and what
the council has decided, which of your quests is told and which giver is still
waiting (and where), the weather, a red moon, the day's celebration, and what they
think of you when you are standing near. When there is none of that, there is talk
of that land's own.

By day, in fair weather, two or three children play in the open near you: tag, a
hoop, or a kite (a dragon in China, a parrot in the hot countries, a star among the
elves). Speak to one and you may ask to join the tag. When the lamps are lit they are
called in. Nothing can harm them (blow, blast, poison or fall),
and they run from a fight.

In the console: `streets talk`, `streets tag`, `streets hoop`, `streets kite`.

### The daily round

The townsfolk have a day (`src/game/rounds.rs`). Each is up at an hour of their own
with the light, and about the streets as ever; at noon some go to the inn for a
bite, in the evening more of them do, and between nine and midnight they walk home
one after another, lie down, in a bed or on a straw mat, and sleep till morning.
Those who keep a shop sleep in it. A few sit late. Velaquara goes to bed later than
anywhere. On the day of a red moon everybody is indoors by dusk; for a celebration
they stay up.

Nothing is refused for the hour: speak to a sleeper and they get up, say what they
think of it, and sell, heal or tell their tale as by day. A blast or a fire wakes
them, and one in four sleeps lightly. The guards walk all night, and innkeepers
stay up to let rooms. Whoever a plan or a quest has named keeps to their own day.

It is walked when you may see it, and otherwise simply so; none of it is saved. In
the console `rounds` says who near by is up, at the inn or in bed, and when they go.

### Thieves in the night

When a town sleeps, somebody may come in from between the houses without a light,
let themselves into one of them and come out with a sack (`src/game/thieves.rs`).
Seen, they run: faster than you walk, slower than you run. Lay a hand on one and you
have the say: call the guard (a reward, and karma), have the sack put back, take half
and say nothing, or ask to be taken along.

Who is of the trade finds **Nobody** about the town of a night, by a dark lantern. He
has one house a night: a chalk mark before its door, and a strongbox inside, by the
wall, to be opened with a lockpick. Every step in there may wake the sleepers:
running most, walking less, hidden hardly at all, and Hiding helps. Woken, they
shout, and the watch comes at a run. Get away, or out of sight; whoever is caught
gives it all back, and a fine. The sack is sold to Nobody, or carried back to its
owner, who will not ask. After three jobs, and seven, your steps are softer; the
locks grow harder and the sacks fuller. Nobody is hurt in any of it, and under a red
moon not even thieves go out. The next day the town talks of it.

In the console, by night: `thief`, `thief join`, `thief job`. Who Nobody is, is told
in the quest *The First Thing He Stole*.

### The Sundered Sea

No moongate opens on it: **Perpetua**, beside the longship's jetty in the North,
sails there (`tp port sorrow`, `tp the lotus isle`, `tp reckoning`, `tp halcyon`,
`tp the locker`; `src/world/isles.rs`). White marble and lotus tanks on the Lotus
Isle; grey streets and eleven thousand ledgers in Reckoning; the pirates' port
between them; Halcyon, whose people were taken by pirates and liked it here; and the
Locker, where they are put who may be worth something. Boatmen row from one to
another. The library of the Lotus Isle has two old tales, of a bowl of rice and milk
and of a pearl in a water-clock (after two very old Indian ones), and a corrected
edition of both by the Emperor's Counting House.

The great portraits are painted by code: `docs/portraits.md` tells how, and
`tools/portraits/look.sh` shows them.
Somebody in a quest has one with `$portrait <name>` on their `folk` line (*Their
portrait* in the studio): it is shown while they speak.

The logo, the loading screen and the icon are painted by `tools/title/paint.py`,
which writes them to `web/title/` (they are pictures because they are looked at
before the wasm has come). There are seven lands, and it goes through them
all before it shows one again; `?land=ardun`, `lotus`, `desert`, `hrimland`, `velaquara`, `china` or
`nyanza` asks for one. The tips under the bar are in `web/title/tips.js`, some for
each land; a tap brings the next.

### The Bonemarch

The land where the giants lay down, by a moongate in the north-east of the
North (`tp bonemarch`, or `tp hargath`, `tp zhurr`, `tp ummat`, `tp the kiln`;
`src/world/march.rs`). Grey hills with pines, wolves and bears; a red steppe
with mammoths on it, and ribs that the road goes under; a black marsh.

- **Hargath**, the hold of the Boar clan: longhouses in a ring of stakes, and
  the **stone**. Old Durn minds it. Anyone may try to lift it (strength, and
  how often one has tried), and whoever has had it over his head is shown the
  **fury** (`src/game/fury.rs`): ten seconds in which one strikes half as fast
  again and a third harder, and is struck harder too; then 45 seconds without.
  FURY among the buttons of war, or V.
- **Zhurr**, the red city, and the **Bowl** (`src/game/pit.rs`): Orla One-Ear
  puts one in for twenty gold. Seven fights, each worse and worth more, the
  last with the champion. Nobody is killed: whoever goes down is dragged out
  by the heels. To walk out of the ring is to lose.
- **The Jaw**, an inn at the crossroads, by a skull with a lamp in it.
- **Ummat**, a ruin with steps as high as one's belt, stone wights, and one
  who is still sitting there.
- **The Kiln**, where Ishkeva the Potter makes men out of clay.

One may begin as a **barbarian**, with a great axe, a mantle of fur, and the
fury from the start. Console: `bowl [1-8]`, `fury`. Its things are in the
studio's list (`src/bake/march.rs`), its beasts on the wilds' sheet.

### Grumholm, which was on the charts as an island

Once in a week or two (`src/game/hill.rs`, its pictures `src/bake/hill.rs`) it gets up
and walks into some town by open water, more often than not the one the player is near.
It is as large as a market place, with six legs, a wreck on its back and the steeple of a
drowned parish with the bell still in it; it has heard another bell, and is going to see
who that is. Where its feet come down trees, stalls and fences go, people are thrown about, and
a house that is trodden on twice loses its roof (four of them at most). It sits down in
the square, tolls, listens, and goes home. All of it is mended in a day or so, as after a
tornado, and a town that has lost houses wants timber. It cannot be fought. Three
tunes played well near it, on a lute or a drum, send it home on the tips of its feet, and something
falls out of the ship. It is on the map while it is out, the crow goes to look at it, and
`hill [town]` in the console calls it. Why it does all this is the quest *The Other Bell*. By
its end one may have a bell to send it home with, or to call it by, by open water, to be carried
to another town; or it stays in the bay by the longship's jetty half the times it comes; or it treads
softly ever after, and is brought chairs.

### The night watch

The other side of it (`src/game/watch.rs`). Any guard in a town takes one on, and so
does Captain Ashlar at Duskhold; only not somebody of the thieves' trade. After the
bell, about eleven, a guard gives one a round: five watch-lamps about the town that
have gone out, to be lit one after another (the next is a gold dot on the radar). On
the way there may be a door left open, somebody who cannot find his house, and a
thief. The pay goes by how prompt one was, what one saw to, and how many rounds one
has walked; a thief handed over is worth more to one of the watch. After three
rounds there is a whistle, which stops a thief who runs for a moment. One round a
night, and none under a red moon. In the console, by night: `watch`.

## The beasts of the streets

The towns have their animals (`src/game/critters.rs`). Flocks of **pigeons**
peck about the squares of the town, Duskhold's market and castle bailey and
the southern cities, heads bobbing as they walk. Come close, or walk through
them, and the whole flock takes wing with beating wings and lands again a few
yards off. **Dogs** and **cats** live in the town, Duskhold, the village and
the south. Dogs roam the streets, sniff the ground, now and then trot along
at your heels a while, and chase the cats. They keep away from monsters but
bark at them. Cats sit a good deal, wander, and run hissing from the dogs.
**Hens**, brown, white, speckled and black, scratch and cluck about the back
streets of the town, Duskhold, the village and both southern cities.
In **Suryagarh** and **Kanakpur** humped white, grey and red **cows**, some
with painted horns, amble and graze in the streets. **Pigs**, pink, black
and spotted, root about and grunt.

Troops of **monkeys** keep to the temples of both cities, Suryagarh's square
and Kanakpur's bazaar: brown rhesus macaques with pink-red faces and short
tails, and pale Hanuman langurs with black faces and long tails arched up
behind them. They go on all fours, bound when they run, and spend most of
their time sitting on their haunches, chattering, grooming and looking about.
Dogs chase them and they flee, screeching. They are thieves: walk among them
with bread or fish in your pack (and no weapon drawn) and one may dart up,
snatch some and run, then sit down out of reach to eat it. Strike it and it
drops what it took; kill it and the food is on its corpse, but it costs you
karma. Only one of them robs you at a time, and a monkey that has eaten
leaves you be a while.

They live on guarded ground, out of doors, and the guards leave them be.
Struck, they run (a cow only walks off, and a pig squeals). Killing a dog, a
cat, a cow or a monkey costs karma, and none of them counts against the wild
in the world's chronicle. Each is a baked figure on its own rig: zebu with
hump, dewlap and horns, pigs with a snout disc and a corkscrew tail, dogs
with pricked or hanging ears and a curled tail, cats sitting with their tail
round their feet, pigeons that peck, walk and fly, and monkeys that sit with
their knees up and eat from their hands. Every kind comes in a few coats.

## The awakening of Cthulhu

Sunken R'lyeh lies in the bay below Kanakpur (`src/game/deep.rs`), and
every so many days the stars come right. Half a day before, the sleepers of
Kanakpur cry out in their dreams of a drowned city of green stone, and the
rumour spreads. Then **R'lyeh rises**: cyclopean blocks of dark green stone
set at wrong angles stand in the foam of the bay, with a great carved door
among them, and **Cthulhu** wakes and wades out among them, risen to the waist
from the sea. He has an octopus head with a beard of feelers and burning
eyes, rudimentary wings and clawed hands, and two great tentacles rise from
the water beside him. A storm breaks over the tropics, the folk of the
southern cities cry *Iä! Iä!*, and **deep ones**, hunched, scaled and
gill-eared, with spears, come ashore on the beaches round the bay.

He keeps to the sea but comes as close to the shore as the water lets him.
He strikes from three tiles off with claw and tentacle and casts from
further. Every so often his dreams flood the mind of anyone who looks on him,
halving their mana. You can fight him from the shore: in war mode you walk to
the water's edge nearest him. After a day R'lyeh sinks again, the deep ones
go back into the sea with it, and he sleeps. If you strike him down he is
driven into the deep at once and the sea casts up the treasures of R'lyeh
at your feet. But that is not dead which can eternal lie: he wakes again,
later. The timers are kept in the save.

## The dice

Every blow and every spell is rolled the Dungeons & Dragons way
(`src/game/dice.rs`), and the rolls go to the journal (the Journal's 🎲
button hides them):

- **Attack rolls.** A swing hits when d20 + attack bonus meets the
  defender's **Armour Class**. Your bonus is a tenth of your weapon skill
  plus your Strength modifier (Wrestling for a kick); your AC is 10 + a
  tenth of your weapon skill + your Dexterity modifier, +2 with a shield. A
  monster's bonus is a tenth of its skill and its AC 10 + the same. Armour
  still soaks damage after a hit.
- **Natural 20s and 1s.** A natural 20 always hits and is a **critical**:
  the damage dice are rolled twice. A natural 1 always misses.
- **Saving throws.** Struck by a spell or a dragon's fire, you or the
  monster roll d20 + save bonus against the caster's **DC** (10 + a tenth
  of your Magery + your Intelligence modifier; 13 for a monster's spell, 16
  for dragon fire). A save halves the damage. Magic Arrow never misses and
  allows no save.

Abilities run 10–100 here, so a modifier is (score − 40) / 20, from −1 to
+3. The odds come out close to the old ones, so the balance stands.

The dice can also keep you out of a fight:

- **Stealth.** At peace, a monster that might see you rolls Perception
  (d20 + a tenth of its skill) against your **Stealth** (10 + Dexterity
  modifier, +2 by night or in the Void's starlight, +2 under trees, −4 on
  a horse) every couple of seconds; it misses you until it makes the roll.
  Within two tiles, or in war mode, you are always seen.
- **Talking it down.** At peace, tap a monster that is after you to
  intimidate or persuade it: d20 + the better of your Strength and
  Intelligence modifiers + a point per 250 fame (up to 3), against 10 + a
  tenth of its skill. Make it and it lets you go for 45 seconds unless you
  strike it; fail and you may try again in three seconds; a natural 1
  enrages it past talking for half a minute. Slimes and the walking dead
  cannot be reasoned with.

## Farms

Farms feed the towns (`src/world/farms.rs`): a few steadings on open
ground south and east of the town and in the tropics, each placed where the
ground is clearest near where it is wanted, away from the lairs of the
wild. A farm has its fields, four furrowed plots with tracks between them
(a stream or a road may run through them), and its steading: the farmhouse
where the farmer and their hands are at home, a barn of hay and feed, a
fenced paddock of cattle or sheep, a pigsty, a yard of hens with a coop, a
well, a cart and a stack of fodder. The pens' gates are doors a person opens
and a beast can't, so the beasts keep to their pens. The northern cattle are
humpless, black-and-white, red-and-white or brown, unlike the south's zebu.
The sheep are woolly, some with black faces, and the hens plump with red
combs, a few of them let out of the coop to peck about the yard. They graze, root and peck, and moo, baa, grunt and cluck. No guards
keep a farm: a warband marching on the town may pass it by.

The fields go with the year (`src/render/farms.rs`). Wheat and barley lie
ploughed and bare in winter, come up in spring, stand green, turn gold over
the summer (barley a little sooner and paler) and are cut at harvest, their
sheaves stooked on the stubble. Flax flowers blue in June, and cabbages
stand in their rows through the summer. In the tropics the seasons are the
rains: sugarcane stands tall all year and is cut in the dry winter, maize
sends up its tassels in autumn, and rice grows green out of flooded paddies.
A standing crop is drawn as a mass of stalks lit on top, rows across it and
ears speckled over it, leaning in the wind.

## Lines at the pub

Every pub has a little table with a board of Lines on it, by the door.
Tap it and you sit down to a game of **Lines 98**: the game from
[mariuspaukste/lines-98](https://github.com/mariuspaukste/lines-98), copied
as it is into `web/lines98/` and put up over the world, dressed as pixel art
in the game's own style: stones in ramps of the world's palette with stepped
light and selective outlines, worn slate cells, the bronze frame and leather
panel of the game's windows, and its bitmap lettering, all drawn at art
resolution and scaled in whole device pixels (`web/main.js` does that from outside, so the
game's own file stays a plain copy: to update it, copy the repository's
`index.html` over it). Leave the table and come back and your game is still
there. The pub chalks your best score on its board (kept in the save), and
each time you beat it the barkeep, who has money on the regulars, stands you
a fifth of the new score in gold, up to 300 (`src/game/lines.rs`).

## The books of Ardun

When the King's library at Caer Ardun burned, five carts got away with what
could be lifted, and nobody has read all of it since. Three books each are in
the House of Records at Thornmere, the lore-hall of Starfall Vale, the Library
of Velaquara, the library of Kanakpur and the one in Chang'an: a school-book,
a gate-keeper's diary, a ship's log, letters, an invoice, a play. No two tell
it the same way; between them they do tell it. Tap a library's shelves, or ask
the librarian. Each book opens on a plate, painted by the game in pixels when
the book is first opened (`src/bake/plates.rs`), and what has been read
through is kept with the character. The text is `src/books/ardun.txt`, the
code `src/game/books.rs`. *The Ninth King*, from Ysolde Penhallow outside the
House of Records, is the quest that needs them; a quest can ask
`read "daybook"`, whether a book has been read, by its id in that file.

*The Stone in Her Shoe* follows from it: the Witch of Vathmor's side, down her
mine under the War-camp (its mouth is among the studio's *Great works*), with
three ends. In a scene, `picture "the workings"` holds a plate up over the
world (`PLATES` in `src/bake/plates.rs`; `picture()` puts it down), and one of
the plan's folk may go about in a creature's figure: `$as orc` (`$size 68`: a child).
`about(who, where, what, "key=An ending", …)` tells the list of quests who
begins it and where, a line of what it is about, and what each of its endings
is called (a third part, `key=An ending=the drums`, gives it a picture);
`finish(words, key)`, or `keep.ending = key` before it, says which one it was.
`eclipse(30)` puts the sun out for half a minute.
`picture "board:6k1/5ppp/8/8/8/8/5PPP/4R1K1"` shows a chessboard with the
pieces so (the first part of a FEN); `picture "mirrors:0:.a.*/..b."` a room
with light coming in at the left of row 0 and turned by its mirrors (a small
letter leans like `/`, a large one like `\`, `#` is a wall, `*` the lock);
`picture "shadow:113"` a lady on a shadow-player's cloth (her hair, how she is,
what she holds; `-` for what is not there yet); `picture "hands:cba"` three of
the dancers' signs (a lotus, b deer, c half moon, d bee, e flag, f river).

## The Library of Velaquara

On Lantern Quay, by the Grand Canal and beside the mage's, stands the
**Library of Velaquara** (on the map). Its shelves are full, and before the
librarian stands an easel with one of its pictures on it. Tap the easel and
the library's pictures go up over the world, as Lines does at the pub:
`web/library/index.html`, a page of its own that reads
`web/library/catalog.json`, dressed by `web/main.js` in the leather panel
and bronze frame of the game's windows. Turn through them with the buttons,
the arrow keys or a swipe; each is shown in whole device pixels per art
pixel, so it stays as crisp as the world (`src/game/library.rs`).

The pictures are **digital paintings made in code**, a script each in
`tools/art/`, painted at three times the size, brought down to art pixels
and put into the game's own 256 colours (`src/tex.rs`) with a light ordered
dither, so they hang in the same world as everything else:

- **I. The Dragon of the Crag** (`tools/art/dragon.py`): a wyrm on a crag
  of black rock at moonrise, roaring fire out over the southern sea, the
  blood-red moon glowing through the skin of its wings.

To add a picture: write its painter in `tools/art/` (dragon.py shows the
way: shapes, two lights, then the palette), run it to write its PNG into
`web/library/art/`, and add it to `catalog.json` (file, title, about).

## Talking, and the faces of the tellers

Speaking with someone is done as in Pagan: their words float over their
head, and the replies stand beside them as red keywords. Those who set the
tales (the old loremaster of Hollowmere, Gloamhold's castellan, the Rao, the
starwright, Savitri at the temple, the thane of Karak Dhum, Shabwa's
outfitter, the city's guards) and the pubs' minstrels show their portrait
beside the replies, as in the older Ultimas: small busts painted in code a
pixel at a time, five-step ramps shifted cool in the shadows and warm in the
light, lit from the upper left like every figure, sparingly dithered and
outlined, in a bronze frame (`src/bake/faces.rs`; `cargo run --release
--example faces_sheet` writes the sheet out to look at).

A teller with a tale under way speaks of it when you walk up (where to go,
how many yet), rather than of the weather, and is not talked over by their
own idle chatter while a line is being read. Walk out of earshot and the
conversation ends.

## Minstrels

Every pub and inn keeps a minstrel by the hearth. While anyone is there to
hear, they rest a while, strike up a tune on the lute, then stand and give a
verse of their own, a line at a time over their head, the title going into
the journal: of the lantern on the moor, of Hollowmere's sleepers, the
smith's daughter, the oldest mine, the salt road, the weaver of Asterhal,
the twelve who went down to Dolgrim, and more. Ask, and they give one at
once (`src/game/minstrel.rs`).

## The desert and Shabwa

South of the tropics the land runs on past where the old southern shore
was, into the desert (`src/world/desert.rs`). Past a belt where the jungle
thins to scrub, the ground turns to wind-rippled sand, and where it lies
higher to stony pavement that rises in flat-topped mesas between ledges.
The lakes that lay there are dry pans, the hills are bare rock with no snow
on them, and dead thorn trees, scrub, boulders and old bones stand about.
The sky is clear, now and then hazed with dust. Jackals run on the sand and
great scorpions lie up among the stones. A morning's walk east of the city
is the **oasis**: a spring-fed pool ringed with grass and date palms.

**Shabwa**, the stone city, stands on the sand in the west, after the old
cities of the Yemeni highlands (`src/render/desert.rs` draws it). A wall of
stone and mud brick with round towers and two gates goes round it. Inside
stand tower houses of dressed brown stone three to six storeys high, the
upper storeys of darker brick, each storey banded in white gypsum with a
little zigzag along it. Their windows are framed in white, with a half-round
fanlight of coloured glass (a qamariya) in the arch above, lit warm at
night. The roofs are flat, behind white parapets stepped along the top and
rising to a horn at each corner. The Qayl's tower, the tallest of all, stands
at the head of the city, the caravanserai and the moneychanger beside it.
In the middle are the square with its cistern and the souq round it: six
stalls under striped awnings (spices and herbs, bread, cloth, the
apothecary's simples), each keeper crying the wares from the end of the
counter while the townsfolk go from stall to stall, sacks and jars of
goods between them and a cart unloading. Lanterns hang along the streets,
the women go to the wells in the yards, date palms grow there, and the
streets have their beasts: pigeons on the souq, cats about the wells, a
dog at each gate, hens and fat-tailed sheep in the yards, and camels, a
caravan's string standing inside the east gate and more by the
caravanserai, chewing and groaning. Half the household's life is on the
roofs: washing flapping on lines between poles, water jars in a huddle,
dates and chillies drying on mats, pots of basil along the parapet, a
pigeon loft with its birds, a rug and cushions laid out round a brass tray
and the coffee pot, often under a striped awning, and rugs put out to air
over the front parapet. The people go in long white robes with a
headcloth wound about the head, the women in black veiled to the eyes, and
the Qayl's guard in indigo. They have their own names and talk of towers,
caravans and frankincense. The desert is a realm of its own: moongates lead
to it from the North and from the incense road out of Suryagarh's sea gate,
and a road with a guard post runs from the city's north gate towards them;
another runs out of the east gate to the oasis.

## Rome and China

Two empires, each a realm of its own: Rome (`src/world/empires.rs`), in the
west of a band of the map beyond Dolgrim's, and China (`src/world/china.rs`),
which has the last and widest band, 240 tiles by 240, to itself. Their
seasons do not turn the ground, and their winters bring rain, not snow.

**The Roman Empire** is a warm, dry land: tawny grass with poppies in it,
cypresses dark along the roads, olives and umbrella pines, the sea to the
west and south, the Alps along the north and the Apennines down the east.
The Tiber comes out of the hills, round the north of the city and away to
the western sea.

- **Roma**: a wall of red brick with square towers and three gates. The
  cardo and the decumanus cross in the **Forum**, paved in pale stone,
  colonnades of white marble columns down its sides, statues at its
  corners and a fountain. At its head stand the **Temple of Jupiter**,
  where the priest heals, and the **Basilica**, where the argentarius keeps
  the bank. The **Emperor's palace** of white marble stands in the north
  east among cypresses, by the **baths**; the faber, the augur, the
  mercator and a taberna keep shop under red tiles, and the insulae rise
  three and four storeys. In the south east stands the **Colosseum**, a
  ring of travertine three tiers of arches high round a floor of sand.
- **The aqueduct** strides on its arches from the springs in the hills to
  the city's north-east corner (`render/empire.rs` draws the arches).
- **The legion's camp** east of the city: a palisade square, tents in rows,
  the standards, the fire, legionaries.
- **The Via Appia** south to a **villa** among its vineyards and olive
  groves, sheep and pigs about it.
- **Barbarians** camp in the woods under the Alps; **brigands** haunt the
  southern hills; wolves.

Its people are olive-skinned and dark-haired, in tunics of undyed wool or
red, citizens of standing in white togas, the women in a long stola with a
palla over the shoulders or the head; the legionaries go in red under
segmented iron, a crested helm, the red scutum and the gladius; the
Emperor in purple and gold. The music is a lyre over a frame drum in the
city, a shepherd's pipe in the hills.

**The Chinese Empire** runs from the Gobi and the steppe down over two
rivers to a warm sea: dry grass and dunes in the north, deep green in the
south, pines, plum, cherry and maple, willows along the water.

- **Chang'an**: a square wall of grey brick, gates in three sides, two great
  avenues crossing under memorial arches, red lanterns along them. The
  **Imperial City** at its north is walled in red round the Emperor's hall
  under yellow glazed tiles, a terracotta watch down its court. The
  **pagoda** stands seven storeys high in the south-east. The examination
  hall, the markets, a lotus pond.
- **Suzhou**, the city of water, at the mouth of the Long River: white
  houses under black tiles, their gables stepped up over the roofs, along
  canals with humped bridges and sampans; dyed silk on the racks; and the
  **Garden of the Humble Clerk**, behind a wall with a round door.
- **Quanzhou**, the port, on the southern sea: red brick and swallowtail
  roofs, junks at three piers, twin pagodas, the foreigners' quarter with
  its haveli and its tower house, camels on the quay, a lighthouse.
- **Jingdezhen**, the kiln town between the rivers: three dragon kilns
  climbing the slope, fire in their mouths by day and night.
- **The Great Wall** crosses the north from the mountains to the sea, one
  gate in it, **the Jade Gate**. Beyond it lie the steppe, the **nomads'**
  camp, and in the dunes of the Gobi **Crescent Moon Spring**.
- **The Yellow Mountains** in the south-west: the **Cloud Monastery** among
  bent pines, the **Great Buddha** at their foot, rice in steps down to the
  plain, and the round earthen houses of the hill folk.
- The **tea gardens**, the **Grand Canal** between the two rivers, the
  **karst** standing in its drowned country in the east; **pandas** in the
  western bamboo, **tigers**, **bandits**, wolves on the steppe.

Its scenery (`src/bake/china.rs`) is on two sheets of its own, baked when
someone first sets foot there; the roofs are in `src/render/empire.rs`. All
of it is in the build studio, under China. A save, a rune or a studio plan
from when China shared Rome's band is moved along with it
(`china::moved`).

**The economy** (`src/economy.rs`): four cities of China and Velaquara make nine goods (grain,
silk, tea, clay & wood, porcelain, iron & tools, boats & carts, glass, salt)
out of one another. One production matrix says what is used up in making a unit of
each: porcelain wants clay, bread, tools and carts; carts want wood and
iron, and a little silk. From what the towns' people and the ships in port
ask for, the orders are x = A x + d, all that goes into the making counted
in. Once a game day each town makes what its hands, kilns, fields and
stores allow, eats, sets its prices by how full its store is, and sends
goods to where they fetch more than here and the freight; they are a day or
two on the way. A town short of bread loses people until there is some
again. Every thirtieth day or so a fleet lies at Quanzhou and buys
many times the usual porcelain, silk and tea.

The shops of the five cities go by it: bread, silk, tea, porcelain, wood,
boats and metal goods cost what they fetch there that day, each one bought
makes the next dearer, and when the store is empty there is none to be had.
Magic keeps its own prices, and so does the rest of the world. The
provisioners sell bread, tea, silk and porcelain, and buy anything the towns
make, so there is a living in it: porcelain from Jingdezhen to Chang'an or
Quanzhou, silk out of Suzhou. The head of a shop's window says what is dear
in the town and what is cheap. All of it is in the save. The console's
`economy` prints the books, `economy shut suzhou` cuts a town off (`open`
undoes it), and `economy run 60` runs the markets sixty days ahead.

**The goods are on the roads** (`src/game/cargo.rs`): all that one city sends
another in a day goes together, by day, and can be met with. Camels walk
between the capital, the kilns and the port; sampans go by the Yellow River
and the Grand Canal between Chang'an and Suzhou; junks sail between Suzhou
and Quanzhou. The way each takes is found on the map
(`Map::goods_way`: by the roads where there are any), and where it has got
to follows from the hour, so it has bodies only while the player is near.
What it carries is the economy's own: a caravan lost comes to no market, and
the price goes up where it was looked for.

- **Talk to the master** at the head: what they carry, for where, and, in
  the first half of the way, an offer: ride with them to the end for pay.
- **Bandits** wait for three caravans in ten, clear of the guards, and for
  more of those that hire. With the player by, there is a minute to drive
  them off, and thanks in gold; with nobody by, one in three is lost.
- **A camel can be killed for its load.** It costs karma, the pay if one was
  hired, and the city its goods.

The Chronicle lists who is on the way and where; the console's `caravans`
does too, `caravans 3` goes to the third and `caravans ambush` calls down
bandits. While the player is out of China the goods go safe. Nobody robs the
boats.

**Troubles** (`economy::KINDS`, `src/game/troubles.rs`): now and then
something goes wrong, for days or weeks: a drought, a flood, blight among
the silkworms, fire in the kilns, frost on the tea hills, a flooded mine,
rebels on a road, a silted canal, storms at sea, war in the north. And once
in a while a great harvest. While it lasts the town makes less of what was
struck, or asks for more, or a road is shut, and the prices do the rest, in
the other towns too. At most two at once (and fevers besides); what comes and when is drawn from
the world's seed. Shopkeepers and townsfolk speak of it, and the Chronicle
lists it with the days left.

- **Rebels** stand behind a barricade on the road between two towns. Pay
  their captain, or clear the road by force and be paid by the merchants.
- **A relief officer** has his stall in the middle of a town in trouble and
  says what would end it: bread in a drought, logs for the dyke, ingots for
  the pumps. Bring it all and it is over that day, for pay and good name.
- It rains on a flooded town and storms on a coast nobody sails from.
- **A fever** goes along the trade roads: see below.

**Fevers** (`src/economy/fever.rs`) begin in one of eight great towns, one in some
eight hours of play in each part of the world,, and then
go where the caravans go. The more are ill in a town, the likelier a load takes
the fever along, and it comes in with the load. Those who have had it are safe
for some weeks. The elves do not take it, nor a town founded in the studio.

What ends it is **medicine**: the potions on the town's shelves, and nothing
else. With none it lasts about three weeks, two in five are in bed at the worst
of it, and some are buried; with a draught for everybody it is over in nine days
and seldom goes any farther. If the medicine runs out half way, it is milder, and
drags on. The sick empty the shelves, the price goes up, and the brewers' towns
send what they have. So one may help at every step:

- **brew** and sell to any alchemist there, best of all before it comes;
- bring **cure potions** to the relief officer, five at a time and as often as one
  likes: each five take some of it away at once, more in a small town;
- see that the caravans with potions get through; and listen to the others. A
  driver out of a sick town **coughs**, and the Chronicle marks his caravan: two cure
  potions, and the fever goes no farther by that road.

The Chronicle's days are what is left if the shelves stay as they are. In the
console: `economy trouble fever town`, and `economy town` for how many are ill.

In the console `economy trouble` lists the kinds, `economy trouble drought
suzhou 10` brings one on, and `economy calm` ends them all.

A land can no longer run dry for good: tools are made with tools, and a
country that had once run out of them could make nothing ever again. Now
worn tools and bare backs slow the work and do not stop it, and people do
without what has become very dear. The tests strip all four cities bare and
see them on their feet again within four hundred days, and run three worlds
through a hundred years of troubles.

**Velaquara trades too.** Over the sea from Quanzhou, it makes **glass** and
**salt**, which China has little of, and wants its silk, tea, porcelain and
bread. Its own ships, white with a coral strake, go between its Harbour and
Quanzhou's quay: they sail off the edge of the one sea and in at the edge of
the other two nights later (`Map::sea_way`). A ship lies in port some
minutes before it sails, and its captain takes **passengers** for 60 gold:
two days go by, and one steps off at the other end. (The moongates are as
they were.) The chandlers buy and sell all that is traded. Hurricanes come
over it, and storms can shut the crossing.

**The warm lands have theirs**: Suryagarh and Kanakpur, Shabwa, Roma and
its port **Ostia** (`src/world/ostia.rs`), and five goods of their own.
Kanakpur grows pepper, Suryagarh spins cotton, Shabwa's frankincense goes
north by camel through the moongate, Rome drinks its own wine and Ostia
presses oil and lands the grain that Rome cannot grow. Elephants carry it
between the towns of the tropics, ox-carts up the road from Ostia, and
Rome's round ships between Ostia and Kanakpur, two nights over the open sea,
with a berth for whoever will pay (the bay is joined to the eastern sea by a
river). Locusts, the rains, sandstorms, dry wells, mildew on the vines,
dacoits, games at the Colosseum that drink the city dry, and a grain fleet
that does not come.

**The streets there** (`src/world/warm.rs`, `src/bake/warm.rs`,
`src/render/warm.rs`): markets in the Forum, Suryagarh's square and
Kanakpur's bazaar; a triumphal arch, an obelisk, a cook-shop's counter, a
lighthouse that burns all night; heaps of spice, dyed cotton drying, a snake
in a basket, cows in the way; rugs, censers, black tents by the oasis and
frankincense trees on the stony ground. And **what goes on in them**
(`src/game/shows.rs`): the legion marches between Roma and Ostia behind its
eagle, two men fight in the Colosseum all day before a crowd, Kanakpur's
temple sends its elephant down to the water at evening with drums and
lamps, and Shabwa's water-carriers go out and home.

**The North has its own** (`economy::REGIONS`: the parts of the world
trade each within itself). Its town, the city, the village and the dwarves'
hold (Thornmere, Caer Ardun, Hollowbrook and Greyhallow, in the Waning North)
make grain, **wool**, wood, iron, carts and salt. Hollowbrook has the sheep
and the corn, Greyhallow the iron and the salt.

- **Wagons** go between them by day, in place of the one caravan there used
  to be; ride with them, defend them or rob them as in China. It is
  **wolves** that lie in wait, and the more, the more restless the wilds are.
  A lost one leaves its wreck, and trade on the roads the poorer.
- **Raids burn real corn.** When a warband burns the farms, half the town's
  grain is gone and little grows for a week, unless someone brings the reeve
  logs for new barns.
- **The war is felt.** The stronger the Witch-realm, the more goes wrong:
  outlaws on the roads (with a barricade, to be paid or cleared), the muster
  at the city, mines fallen in, snow in the passes, murrain among the sheep.
- The North makes no silk, tea, porcelain or glass, and pays well for the
  little it wants of them. Nothing brings them but a traveller through a
  moongate.

**Every town has a council**, which sits once in three days and settles what the
town will do till the next time: guards on the roads (a third of the robbers), a
full granary, new fields, money lent to the workshops, open table for everybody,
higher tolls at the gate or none; and in a time of fever gates that are shut to the
sick, or medicine at the council's cost. They say so in the street, and `economy council`
in the console says what each has settled on. What it settles on is drawn by lot,
weighted by how the town stands. A **decision server** (`server/`, a small
Cloudflare Worker with a decision model) may do the weighing instead, if one is
set up: see `server/README.md`, and `mind` in the console. Nothing waits for it,
and when it is away or its free day is used up the dice take over. Each player has a
share of that day, so that no one uses up everybody's.

**Somebody rules it** (`src/economy/polity.rs`). Four houses share each council: the
**Guild** (open gates, workshops, pacts), the **Commons** (bread, fields, feasts), the
**Shields** (guards, tolls, embargoes) and the **Healers** (medicine, shut gates, help for
others). Money, hunger, trouble on the roads and fevers bring them in, in that
order, and nobody is thanked for long: a house rules for a month or two. What it likes
is settled on more often.

**The neighbours** think well or ill of one another. Trade brings them closer; tolls,
quarrels and a fever that came with a caravan do not. At each sitting a council also
looks at one of them, and may make a **pact** (low tolls between the two), an
**embargo** (next to nothing goes between them), or send **relief** to one that is hungry
or sick. The decision server is asked about that too.

**Cities**, beside the Chronicle, lists every town, who rules it and what it is about.
The page of each says how strong the houses are, how it is with its neighbours, and
what has happened there of late: what was settled, why, and how the bread and the purse
stood before and after. "It asked an oracle first" means that the decision server
answered. **Follow** a town and letters come of it wherever thou art. In the town
itself one may **back** a house with a hundred gold, once a day; and what the
council settles on is cried out in the street.

**Whence a fever came** (`src/economy/origin.rs`, `src/game/mystery.rs`) can be found out.
Each that begins of itself has a cause, another each time: the spy of a neighbour, an
alchemist with a full cellar, a foul well, or nobody at all. Ask by the yellow flag, or on
the page of any town that has it, who brought it; and so go back, by the road that
the caravans really took, to where nobody did. There, look into the well, the graves
and the alchemist's cellar (by night, or hidden), and hear the well-keeper, the clerk and
the porter. What is found is true; one of the three who speak is lying. Then say what it
was. The council pays, and wants to be shown; the street believes anything, and does
worse. One may name a neighbour who had nothing to do with it, and there may be war for
it; but it comes out. Or one is paid to say nothing, and then there will be another. The
trail is cold after forty days. For a picture: `SHOT_CASE=1` beside `SHOT_HALL`.

**One may speak to a council** (`src/economy/plea.rs`, `src/game/speak.rs`), in its own
town, once before each sitting: for one of the things it could do, with one of three
reasons. A reason is so, or it is not; it can be found out on the town's page and in
its streets. Who says what is not so is laughed at. Who says what is so may be heeded:
the likelier, the better the council thinks of him, and if its ruling house would like
it anyway. Ten days after it has done as one said it looks at what came of it, and
thinks better or worse of one. The decision server's word gives way to that.

**War** (`src/economy/war.rs`, `src/game/wars.rs`). An embargo between towns that hate one
another may come to war. Nothing but bread goes between them then; every few days
there is a raid, won by the stronger more often than not; stores burn, and people flee
to a third town. Either they tire of it and make peace, or one takes the other. A town
that is **held** pays tribute and is ruled by its lord's house, and grows more restless
by the day, till it rises and is free, after two months or so. About one war in three
ends so. The elves make no war, nor do towns founded in the studio. A council, or the
decision server, decides on war and on peace like on all else, and one may speak for
either. On the town's page one may also:

- **carry terms** from the one to the other: they are taken the more readily the longer
  the war, and the worse it goes;
- **ride with** a side: its enemies are on the road between the two, once a day (the
  Chronicle knows where), and a fight won wins it ground;
- **smuggle** a crate to a town that is shut out, to be handed over by its well. A guard
  who comes near may call out: then one has a few seconds to be somewhere else;
- **spy**: count their spears by the well, best hidden and by night, and come back.

A town gives one such an errand once a day. To see how it plays, `examples/life.rs`
(`deeds`) does all of it on foot and says how long each takes and what it brings, and
`examples/realm.rs` what there is to see and hear in each part of the world.

In a town with an enemy there are three **strangers**, and one is a spy: he has not
looked at the banners, and tells one wrong who rules. Speak to them, and call the guard
on the right one.

**And it is to be seen** (`src/game/halls.rs`, painted in `src/bake/halls.rs`). The
banners of the house that rules hang in the middle of every town: scales on purple,
a sheaf on green, a black shield on red, a candle on white. When the gates are shut
to a fever a striped pole stands at each road out, a fire of herbs smokes by it, and
two of the guard ask to see thy tongue. A council that pays for medicine has a table
of it in the street. In a fever there is a yellow flag with a bell; houses are boarded
up, some with a yellow cross, and dark at night; those who are ill keep their beds
all day; and when it is bad a cart goes round. Speak to any of it to read how the
council stands. A town at war has stakes in its square; refugees
stand by a barrow with the door of their house on it. For a picture:
`SHOT_HALL=town,house,move,ill,enemy` with the `shot` tool.

**And so have the far lands.** Nine more towns, and four goods that nobody
else makes: **emberspice** and **gold**, **furs** and **amber**.

- **Hrafnvik** in Hrimland trades with the North, through the moongate by
  Greyhallow: furs and amber come one way on pack ponies, corn, iron and salt
  go the other. Snow drifts over the gate, and some winters the traps are empty.
- **Skarvik** boils **whale oil**, and sends it over the fell to Hrafnvik by
  sledge, a reindeer before each; from there it goes to every lamp in the North,
  the dwarves' mines among them, for the mythril cannot be got in the dark. The
  whales may stay away, or eleven come ashore in a night, or the fell road be
  lost in the snow.
- **Hargath**, **Zhurr** and **the Kiln** in the Bonemarch trade with the North
  through the moongate, on **mammoths**: furs from the hold, salt from the
  steppe about the red city, and **red pots** out of the Kiln. The oil of
  Skarvik is sent in those pots, and moonpetals are kept in them, so that a
  crack in the one kiln is felt in every lamp of the North, and among the elves.
  A mammoth may lie down in the road; there may be a great fight at the Bowl, and
  every cup thrown; and what lies in wait under the Ribs is bone hounds.
- **Zafaran**, **Milh** and **Hajar** in the Burning Sea send one another
  emberspice, salt, and glass and iron, by camel. Now and then there is a worm
  asleep across the road, or raiders at the wells; or a great blow, and
  emberspice for the asking.
- **Dzimba** and **Samaki** in Nyanza have gold and corn, and want salt: it
  goes from Milh to Hajar, through the moongate, and round the lake on
  long-horned oxen, and is three times the price when it gets there. It is lions
  that lie in wait.
- These four sell for three times their price and more in China, Rome and the
  North, and nothing brings them there but a traveller.

A save from before them has its towns, markets and caravans as they were
(`economy::kept_as`): the new towns join in as in a quiet year.

**A caravan of one's own** (`src/game/vans.rs`). Any provisioner of a town
that trades has *Thy caravan* at the foot of the shop's window: beasts and a
carter for 500 gold, three at the most. Pick a town, fill it with what is in
the pack or straight from the town's store (*Fill* goes as far as room and
purse do), and send it off for the carter's wage. The window says what ten of
each fetch at the other end, and what the whole load should. It sells there,
each piece a little cheaper than the last, the gold goes to the bank, and it
comes home empty.

- It goes the same roads, among the same wolves and bandits, whether or not
  the player is by. A **guard** (40 gold) cuts the loss of an attacked load
  from one in two to one in eight; riding beside it and fighting, to none.
  Only the load is ever lost.
- It will not go where the road is shut. From Quanzhou and Velaquara it goes
  as hold-room in a ship, two nights each way and safe.
- A load that has just been sold has brought the price down: the same again
  tomorrow brings less. Every town has some trade worth making; the best at
  rest are porcelain out of Jingdezhen and silk out of Suzhou, and what comes
  from China through a moongate sells for three times its price in the North.

The Chronicle and the console's `caravans` say where they are.

What the towns do not make (magic, herbs, potions) still goes by the state of
trade on the roads, as told in the Chronicle.

**Money** goes the other way to the goods (`economy::Town::gold`). A load is
paid for when it comes in, half way between the two towns' prices, and what is
lost on the road nobody pays for. A town with a full purse buys more and is a
little dearer; one with an empty purse buys less and sells cheaper; one deep in
debt has no credit for anything but bread. So the money finds its way back, and
the great cities, that eat more than they make, live on the others' rents. What
the player buys and sells goes through the same purses.

It is to be seen in the streets (`src/game/purse.rs`). In a **rich** town a
money-changer has set up his table, who knows where else there is gold to be
had, and there are bales and chests in the way. In a **poor** one there are an
empty stall, somebody with a bowl, and the steward by the board of the town's
debts: one may **lend** the town 500, 2,000 or 10,000 gold, and it comes back to
the bank a little at a time, with a tenth over, once the town has it. The
head of a shop's window says how the town stands, and so do its people and
the studio's *Trade*. In the console, `economy purse roma -30` puts Rome in debt
by three tenths of what it usually has, and `economy purse roma 250` makes it
rich.

**The elves, and what the dwarves have to do with it.** Starfall Vale, Amberwood
and Swanhaven are in it too, and there are five goods that come from nowhere
but these and Karak Dhum: **moonpetals** (Amberwood), **starglass** (the Vale),
**mythril** and **dwarf clocks** (the Hold), and **moonsilver**, which Swanhaven
makes out of mythril and starglass. The dwarves cannot work it and the elves
cannot dig, so each has to put up with the other, by way of Thornmere.

- It goes on **white stags** with a lantern before them, that nothing on the
  road will touch; so there is nobody to defend, and no pay for it either.
- When the seam at the Hold gives out, or the smiths lay down their hammers for
  want of ale, there is soon no moonsilver. The stars can hide, the petals all
  come down at once, the elves stop to listen to something, or take offence at
  Thornmere, where somebody has whistled at a swan.
- **A song, a favour or a tale** will do instead of gold
  (`src/game/elftrade.rs`): talk to whoever keeps the shop, by the pale table.
  A lute or a drum, well played, gets moonpetals once a day in each town, and
  starglass from 70 in Musicianship. They have a wish each day (a coconut, some
  gingerbread, a mask) and give more for it than it costs. And for each quest
  that one has seen the end of they give starglass, once, to hear it told.

Its people go in long robes crossed at the breast and sashed, the men's
hair up in a knot with a pin through it, the field hands in blue cotton
under conical straw hats; the Imperial Guard in red lamellar, crested,
with halberds; the monks shaven, in brown and saffron; the Son of Heaven
in yellow. The music is a plucked zither and a woodblock in the city, a
bamboo flute in the hills.

The guards of each empire set their own **bounties** (barbarians, brigands
and wolves in Rome; nomads, bandits and tigers in China), and a treasure dug
up there is guarded by the empire's own outlaws.

## Velaquara, the city of a thousand canals

Over the southern sea, beyond the empires, lies one more realm: a single
city, from shore to shore (`src/world/vela.rs`, drawn by
`src/render/vela.rs` and `src/bake/vela.rs`). Velaquara stands in the tropic
sun on a grid of **canals** between quays of pink granite and **avenues**
paved in fans of dark basalt setts, carried over the water on arched stone
bridges; footbridges cross the canals between them. The **Grand Canal**
runs from sea to sea through the middle of it. Its walks and squares are
laid in a wave mosaic of cream and basalt; its lawns are full of flowers,
its garden paths of crushed shell, its floors of patterned tiles. Royal
palms stand along its avenues, coconut palms and flame trees in its
gardens, the traveller's palm spreading its fan, bougainvillea everywhere,
and cast-iron lamps with two lanterns to a post. It has the tropics'
weather: the rains, never snow.

- **Orchid Hill**, the north-west quarter: villas of pastel stucco under
  red tiles, two storeys, the tall windows shuttered and the upper ones
  opening onto iron balconies, each villa in its garden of palms with a
  pool of its own and a hedge of bougainvillea along the walk.
- **The Governor's Palace** at the head of the city, white and gold under
  a great dome of green copper with gilded ribs, its arched windows between
  pilasters; formal gardens either side with fountains in long pools, an
  avenue of royal palms down to the canal, and the Governor on his throne.
- **Moonrise Square**, where the gate from the North comes down among royal
  palms, statues, cafés and the watch; the domed **Temple of the Tides**,
  where the priests heal, beside it; the **Saltmarket** with its six
  stalls round a fountain below.
- **Spice Row** and **Lantern Quay**: shophouses painted every colour, two
  and three storeys, striped awnings over their shopfronts and flower
  boxes under their windows: the smiths, the conjurers, the chandlers, the
  moneychanger, and taverns that let rooms. Along the south side of the
  Grand Canal, café tables under striped parasols and boats tied up; on
  the palace's axis the canal opens out into the round **Mirror Basin**,
  the avenue striding over it on a bridge of many arches.
- **The Garden of a Thousand Birds**, the great park in the middle of the
  city: lawns, palm groves and flame trees, two ponds, benches by its
  fountains, a white iron bandstand under a green copper roof, and the
  canal running through it under footbridges. Flocks of
  **parrots** (scarlet, blue and gold, green, hyacinth) go up shrieking
  when you come near, monkeys steal what they can, and **capybaras** graze
  by the ponds and will not be hurried.
- **The Hives**: tenement towers four to six storeys high where most of the
  city lives, washing hung out of the windows and balconies crammed with
  pots, flat roofs with water tanks and gardens up on them; a hotel among
  them lets rooms.
- **Palm Strand**: the seafront promenade over the beach, kiosks of green
  iron and glass selling coconut water and ices, palms and parasols on the
  sand, boats drawn up; and **the Harbour** on the east shore, piers out
  into the sea with ships at them, the warehouses, and a red and white
  **lighthouse** on its mole at the mouth of the Grand Canal, its light
  turning over the sea all night.
- **The Sunken Ward**, in the south-west: an old quarter the sea took one
  night and never gave back. Its houses stand roofless in the shallows,
  its streets broken among the pools, and at night its last few lamps burn
  green. The watch keeps every other street of
  the city but not this one: rats in the rubble, cutthroats in the shells
  of the houses, slimes in the drowned cellars, and by night the rats come
  swarming out of the water. The gate from the Void
  comes down here, and opens only at night.
- **The Bellringer of the Sunken Ward**: ask the priestess of the Tide
  Temple of the bell she hears under the water at night. It is the bell of
  the sea-chapel that went down with the Ward, and Father Anselmo, who
  drowned ringing it for help, rings it still. Go to **the Drowned Chapel**
  after dark: the bell tolls, and the Drowned Bellringer climbs out of the
  ruin with the drowned about him. Bring back the bell's clapper for 500
  gold, sapphires, healing potions, fame and karma, and the Ward falls
  silent (`src/game/quests.rs`).

The city is full of people: over three hundred townsfolk stroll its
avenues, quays and parks, among nearly ninety houses, shops and towers, and
some hundred and fifty dogs, cats, pigeons, hens, monkeys, parrots and
capybaras live in its streets. To keep a phone cool, only the people
and beasts within a few dozen paces of the player go about their business;
the rest wait where they stand until the player comes. Its folk dress from
a dozen outfits, so a crowded street bakes few figures.

## The Powder Yard

On the block between the Sunken Ward's canal and the avenue, Velaquara's
arsenal tries its powder (`src/world/yard.rs`). A berm of sandbags rings a
yard of scorched earth, open to the avenue at a gate between two red flags.
Along its north side stand three **test walls**, of brick, of a log
palisade and of dressed stone, a powder keg set before each; along its
south, trestles and crates set out with bottles, bottles stood about on the
ground, a ring of ale kegs round another powder keg, and kegs stacked on
their sides. The **powder-master** keeps well back, behind the berm by the
gate: he sells **powder kegs** and **explosion potions** (and buys
sulphurous ash), and when the yard is a wreck he will have his lads set it
out again. Leave it alone a minute and they do it anyway. Townsfolk keep
out of it.

- **Light a keg**: tap a powder keg and you walk up and light its fuse. It
  sputters for five breaths, then goes. Or buy one, use it from the pack to
  set it down in front of you, anywhere, and light that.
- **Throw the purple**, as in Ultima Online: use an explosion potion and its
  fuse is lit, counting down over your head, and the cursor asks where to
  throw it. It flies in an arc, true or wide as your dexterity has it, and
  bursts where it lands (or, if you hold it too long, in your hand).
  Alchemists grind their own from three sulphurous ash.
- **Pick it up and throw it**: tap a loose keg, bottle, crate, brick, length
  of timber or a lit powder keg (away with it!) and you lift it over your
  head, if you are strong enough for its weight; tap where to throw it and
  it flies as far as your strength sends it, breaking what breaks and
  striking whoever it lands on. Cancel sets it down (`src/game/carry.rs`).
- **Shoot it**: at war with a bow in hand, tap a bottle and your arrow
  shatters it, tap a keg and it is knocked rolling, tap a powder keg and it
  goes up, from a safe way off; your Archery decides whether you hit.
  Arrows fly in an arc, rising and dropping onto their mark.
- **Kick** with no foe in reach and you boot the keg or bottle in front of
  you; walk into one and you shove it: a keg on its side rolls off, a bottle
  tips over.
- The **Explosion** spell throws things about where it lands, too.
- A blast sets alight what will burn close about it (see Fire).
- Out of doors it tears loose the stalls, carts, crates, barrels, fences,
  benches and lamps close about it and flings them.
- Its shock bends the trees and bushes about it away; they spring back,
  swaying past upright and settling (as they whip round in a tornado's wind
  and shake in an earthquake).
- A keg's worth of powder in or against a house (not a stone hall) blows
  its roof and upper storeys off in a burst of slates and timbers, and
  throws out the furniture near it, now under the open sky.
- A blast near enough **throws folk** off their feet and through the air,
  tumbling, to come down a few tiles off in a heap (`src/game/leap.rs`).

What a blast does (`src/game/blast.rs`): everything loose within its reach
is thrown outward and upward, harder the nearer and the lighter it is,
unless a wall stands between. Each thing is a small rigid body, a cylinder
or a box with its own weight, give and friction, turning as it flies: it
strikes the ground, the walls, the berm, the trestles and every tile's
column as a solid, bounces, slides, and comes to rest lying as such a
thing lies; a keg on its side rolls far, a brick settles on a face, things
knock into each other. Kegs and logs float in the canal and bob; glass,
brick and stone sink. Bottles shatter when they strike hard, or burst in
the blast itself; an ale keg struck hard enough bursts into its staves; a
powder keg caught near a blast, or struck hard, goes off too, so kegs
stood together go up together. The blast hurts and floors whoever stands
near (townsfolk it only knocks down, cursing), and heavy wreckage flying
into anyone hurts them. Each **test wall** takes a blast's worth by how
near it stands and what shields it: every blow knocks pieces off its top
and lowers it, cracked and blackened, and once it has had enough it comes
down, flinging all of it, brick by brick, log by log, block by block,
leaving a heap of rubble you can walk over. Brick falls to a single keg
close by, the palisade sooner, the stone wall wants two. The flash and the
fireball, a ring of dust along the ground, sparks, embers, smoke and the
scorch on the ground are drawn in `src/render/blast.rs`; the bodies are
drawn as the solids they are, lit from the upper left, with their shadows.

What has come to rest sleeps and costs nothing; only what is moving near the
player is moved, in steps of a ninetieth of a second, so a blast costs a
phone well under a millisecond a frame. Nothing of it is saved: a loaded
game finds the yard set out fresh.

## Steam carriages and the Proving Ground

Velaquara has steam carriages, and nowhere else does: the moongates are too
narrow and the North's roads too poor (`src/game/carriage.rs`). Its arsenal
tries them on **the Proving Ground** (`src/world/course.rs`), the two blocks
east of the Powder Yard either side of the canal, ringed by a berm of
sandbags. The north part takes in the avenue between its blocks: a long
straight of basalt setts from the gate on the avenue to a **crash wall** of
crates two high against the west berm, ale kegs before it and bottles along
its top; a **slalom** of red marker barrels down the straight; a **skid pad**
of setts kept oiled and wet; a stretch of **mud** and a pit of **sand**; and
at its east end a timber **kicker** at the quay's edge to jump the canal.
Across the canal the south part has the landing, a **banked turn** of
rammed earth with a red and cream kerb round its rim, and two small kickers
on the way back to its gate on the avenue, whose bridge leads round into the
north part again: a lap. The **engine-master** keeps by the north gate. His
two carriages stand ready on their stands for anyone to try (left about the
city, his lads bring them back), he sells them, sets the course out again,
and for a fee fetches, fishes out or mends the player's own.

- **The steam phaeton** (2200 gold): a gentleman's open carriage, lacquered
  oxblood and lined in gold, buttoned leather on the bench, big red-spoked
  wheels behind and small ones before, a brass boiler standing up at the
  back with its tall chimney, and a folding hood in the city's cream and
  teal stripes. Quick (half again as fast as a galloping horse) and light:
  it clears the canal off the kicker at full steam, slides on the wet, bogs
  in the mud and the sand, and a few hard knocks burst its boiler.
- **The traction engine** (1600 gold): the arsenal's hauler, a long
  green-black boiler banded in brass, the smokebox and a copper-capped
  chimney at the front, a flywheel at its side, great iron driving wheels
  with strakes across their rims, the driver standing on the footplate
  behind. Slow, heavy and strong from a standstill: its strakes grip the mud
  and the sand, it shoulders kegs and crates aside and goes through stalls,
  fences and lamps, and it will crawl up the kicker and topple off it into
  the canal.

**Driving** is as walking is. Tap a carriage to walk up and climb aboard
(or press E beside it). Then hold and drag towards where to go: it makes
for it, the further the drag the harder; let go and it coasts and stops;
point behind and it brakes, and from a standstill backs that way. Tap the
ground to drive there. JUMP (or Q, or F) blows the whistle; tap the
carriage or yourself, or press E, to get down (slow her first). The keys
steer too. Townsfolk in the way step aside, the driver whistling at them;
those who don't are knocked flying, cursing, and it costs a little karma.

**The physics**: each carriage is a body on four wheels, its weight shared
between its axles, the front pair steered. Each axle grips the ground
sideways as far as the ground lets it (setts, wet setts, mud, sand, grass,
the rain) and slides past that, so it drifts and can spin out, leaving its
marks on the setts and ruts in soft ground; the engine drives the back
wheels, strongest from a standstill as steam is, and spins them where the
ground will not take it, throwing up sand and mud. The ground's slope pulls
at it, so it slows up a kicker and is held into the bank; off a lip or a
quay it leaves the ground and falls under gravity, landing hard or soft. It
strikes the walls, the berm and the tree trunks as solids, glancing and
spinning off them; it tears loose and flings the stalls, crates, barrels,
benches and lamps it hits hard enough; it shoves the kegs, crates, bottles
and barrels of the course and the Powder Yard aside, flinging them the
harder the faster it comes, shatters bottles, bursts kegs and sets off a
powder keg it rams. Driven into the water it sinks in a cloud of steam
(the driver scrambles out); knocked about enough, its boiler bursts.
The carriages are baked as every figure is (`src/bake/carriage.rs`), in 32
headings, their wheels turning, the parts nearer the eye than the driver
laid over them so whoever drives sits in it; they smoke from the chimney
with every beat of the engine, and their lamps are lit at night
(`src/render/carriage.rs`). Only the carriages near the player move; one left
standing sleeps and costs nothing. Your own carriage is saved where you left
it.

## Storms: lightning and hail

A storm does more than rain (`src/game/storm.rs`). Every so often its
**lightning** comes down near you, and it seeks what stands tallest: a lone
tree, a lamp post, a flag, a tower's top, the Powder Yard's walls, or you,
if you stand out in the open, the more surely in mail or plate. The bolt
forks down from the clouds and the whole sky goes white; where it strikes it
bursts like a small keg of powder, throwing what lies about, setting off any
powder near and setting what will burn alight, and whoever it strikes is
hurt sorely and thrown down. A struck tree splits, its limbs flying, burns,
and stands black after; the rain soon beats the fire down. Leaves and chaff fly
past on its wind, fluttering. Some storms bring
**hail**: stones of ice that drum down on the ground and the roofs, bounce,
lie a moment and melt. They batter whoever is out in them (a helm helps),
and break bottles left out. The console's `strike` calls down a bolt beside
you and `hail` makes every storm hail.

## Tornadoes

Now and then a great storm spins one down (`src/game/twister.rs`, drawn in
`src/render/twister.rs`): a funnel of cloud and dust, narrow at its foot and
widening up into the cloud, bending and turning, a skirt of dust churning
about its foot (spray, over water), the light gone a sick green-grey and
its roar like a freight train. It comes across the country at a walking
pace, wandering, for a minute or two, then thins away. Its wind is a vortex:
the air about its heart turns at gale speed, fastest at the core's edge,
drawn inward and up. Everything loose is caught in it, whirled round and up
and flung out of its top to come down far off, a danger to whoever it falls
on. What it passes over it tears up: trees by the roots (a stump is left),
hedges and crops, fences, carts, stalls, tables, lamps, crates and barrels,
each becoming more of what it whirls. A house in its path loses its roof and
upper storeys in a burst of slates and timbers, then whatever stood inside;
the Powder Yard's walls are beaten down. Whoever it catches, folk and beasts
alike, is picked up, hurt and thrown; indoors, under a roof still standing,
you are safe a while. It comes down 25 to 35 tiles off and heads past you;
the console's `tornado [distance]` brings one in closer. Like the fires, the
ruin is not saved.

In the desert, on a clear day, **dust devils** whirl across the sands: the
tornado's small cousin, a thin, half-seen column of sand that lifts dust and
light things as it wanders, and tears nothing up. A boat under way leaves a
**wake** of rings spreading and fading behind it, and whatever floats rings
the water about it.

## Earthquakes

Seldom, the ground heaves (`src/game/quake.rs`). For some seconds everything
shakes: the view, and every loose thing about (kegs walk and topple, bottles
dance off their trestles and break), and folk are thrown off their feet,
crying out. Near its heart houses give way, the tall ones first (the Hives'
towers, storey on storey), their roofs and upper floors coming down in a
roar of brick and dust on whoever is inside, while stone halls mostly
stand; trees topple, the Powder Yard's walls crack and fall, rocks break off
the mountain faces and come bounding down, and the ground is left cracked.
It comes of itself once in a long while; the console's `quake [power]`
brings one. Its ruin, too, is not saved.

## Fire

Fire spreads (`src/game/blaze.rs`, drawn in `src/render/blaze.rs`). Every
tile that can burn has fuel by what is on it: a house's floor (more for each
storey over it, little in a stone hall), its furniture, stalls, carts,
crates and barrels, the woodpile, fences, hedges, bushes and crops, the
trees, a little grass. A tile alight grows hot over several seconds, burns
down its fuel and, the hotter it is, lights what is beside it: room to room
through a house, through a party wall into the house next door, out of a
window, and, from a great fire, an ember carried a few tiles downwind
across a lane. The wind turns through the day, and the flames lean on it.
Rain, a storm or snow beats down what burns in the open (a house burns on
under its roof). Smoke pours up off a burning roof, flames break through
it; when more than half a house has burnt the roof and its upper storeys
fall in with a roar and a shower of sparks, on whoever is still inside,
and a black shell stands roofless over a charred floor and the ash of its
furniture. Burnt trees stand black. A powder keg the flames reach catches its fuse
and goes up. Crates, kegs and timber lying in the fire catch, and once
caught burn on by themselves until they fall in to ash, lighting what will
burn beneath them: pick up a burning crate and throw it, and it carries the
fire where it lands. Water thrown on it, a dunking or hard rain puts it out,
charred. Whoever stands in the fire is burnt;
beasts and townsfolk run from it, and the townsfolk cry out.

Fire is set by a blast, by Fireball and Flame Strike and a dragon's breath,
and by hand: buy a **pitch torch** (provisioners, the powder-master), use
it and tap what to set alight; you walk to it and put the torch to it.
Firing a house that is not your own blackens your karma. **The town mends**
(`src/game/rebuild.rs`): what fire, a tornado, an earthquake or a blast has
wrecked stands open a while, then scaffolding of poles and planks goes up
about each ruined house, and within the day it has its roof and its
furniture again, its floor scrubbed; felled trees stand again, stalls and
fences are mended. It is done out of sight, never in front of you. **Putting fires
out** (`src/game/douse.rs`): buy a **bucket** from a provisioner, use it and
tap water, a well or a fountain to fill it, then use it again and tap the
fire: the water flies in a spray and hisses out a tile only catching, cools
one blazing and puts out a powder keg's fuse. In a town the townsfolk form
a **bucket brigade**: a few at a time run to the fire, throw their water on
the nearest flames and go again, calling for more; a small fire they put
out, a great one gets away from them. The fires and
their ruin are not saved: the town is rebuilt by the time you come back.

## The Ethereal Void

Below the land, beyond a gulf of nothing, the **Ethereal Void** hangs among
the stars (`src/world/void.rs`, `src/game/void.rs`): isles of pale violet
stone with sheer rock beneath them, joined by narrow starways, over a
starfield that twinkles and drifts as you walk. There is no weather and no
day there, only a cold violet starlight, and glowing crystals, boulders and
the statues of whoever came before stand about the isles.

The way in is a **moongate** (marked on the map): a ring of standing stones in the woods
between the town and Duskhold's eastern wall. By day the stones stand silent; at night a tall
oval of blue light turns between them, and stepping into it sets you down on
**the Isle of the Gate**, beside the gate that leads back, which never
closes. The isle is the crossroads of the realms: on its south side stand
two more gates, green to the tropics and amber to the desert, whose pairs
on the land open into the Void by night as the town's ring does. You go through on horseback or on foot, alive or as a ghost, and the
Gate isle has an ankh for anyone who dies out there. The journal names each
isle as you come to it: the Isle of Echoes, the Glass Shoals, the Hanging
Pillars, the Ember Reach, the Hollow Star and the Farthest Isle. Starbats,
star-stalkers (indigo hunting beasts flecked with starlight) and
voidwraiths (hooded things of bone that cast) live on them; none of them
counts against the wild in the world's chronicle.

Apart from the rest, on an isle no starway reaches, stands **Asterhal**, the
city of the star-folk (`src/world/astral.rs`). A gate of its own on the north
rim of the Isle of the Gate, burning silver-white, takes you there and back.
The star-folk are tall and pale and silver-haired, robed in the deep sky's
blue, and their halls are pale stone round a plaza with an orrery and a
fountain: a starwright sells reagents and scrolls, a lightmender heals, an
outfitter keeps lamp oil and rope, and the inn serves a wine that "tastes of
nothing, and then of everything". Wardens in silvered mail keep the gate.
Nothing hunts there. The starwright will ask for five **shrouds of the voidwraiths** that
haunt the other isles (they leave them only while she wants them); bring
them and she fills your lantern with **starlight**, cold white behind the
glass, which never needs oil again.

The big map marks where each tale under way leads with a gold star. The **journal** lists the tales under way (the Unquiet of Hollowmere, the
cellar at Gloamhold, the dacoits of the ghats, the starwright's shrouds)
and where each stands, and the ones you have finished.

The Void is in its own band of the map (rows 440–519, past the land's 400),
so walking, fighting, spawning and saving all work there as on the land;
out there the radar and the big map show the isles. The isles are left bare for
peoples to come: a world pack can rename an isle and settle a people on it
(see World packs).

## Saltgrave, the drowned town

On the eastern shore of the tropics, along an old unguarded track from
Kanakpur, lies **Saltgrave** (`src/world/drowned.rs`), a fishing town the
things of the sea have taken. Roofless cottages of grey stone stand broken
along a cobbled street down to a jetty, their walls fallen in places and the
tide standing in their rooms. Wrecked boats lie on the beach. In the square
stands an idol of the sleeping god, octopus-headed with green-lit eyes,
among skulls and black candles.

Its people are not what they seem (`src/game/saltgrave.rs`). By day they
pass for fishermen and their wives: pale, stooped, thin-haired, with wide,
unblinking eyes. They don't attack you. They stare, turn their backs and
mutter that you're not from here, shy away if you come close, and some of
them trail you down the street at a distance. Tap one and you only get a
muttered word. The longer you stay, the closer they watch. Night, the
idol, poking about their cottages, a drawn weapon and R'lyeh standing in the
bay all make it worse. First you feel eyes on your back. Then more of them
come out into the street, and none of them speaks. Then a bell tolls from
the square and they gather round you. Then **Saltgrave turns**: their faces
change, they take up spears, the whole town comes for you, and deep ones
rise from the sea to join them. Strike one of them and the town turns at
once. Get out and stay away a while, and Saltgrave falls quiet again: the
deep ones go back into the sea and its people go back to their nets as if
nothing had happened. A **priest of the deep** keeps the idol and preaches
until the town turns, and **great crabs** scuttle about the shore and run from
anyone who bothers them.

## Light and weather

A day runs through six periods (`src/game/sky.rs`). The afternoon ends in a
golden hour, a warm light low over the land; dusk turns it red and darkens
into night, when only lamps, hearths, fires and magic give light, and dawn
brings it back through blue and rose to a golden morning. The light's
colour is eased from key to key all the way, so it never jumps. The rose of the dawn
and the golden hour are low sunlight: the scene multiplied warm, so what is
lit glows and the shadows deepen, dulled under cloud.

At night every light cuts its pool out of the dark in stepped bands, as a
pixel artist paints lamplight, eased along a soft curve so it rises out of
the night with no hard ring; and it colours what it falls on (a multiply of
its own colour), so snow, plaster and faces go warm in a torch's light. The
lamps, braziers and windows in the street light the ground and what stands
on it, never the roofs above them: each roof keeps the plain dark of the
hour, and a light hidden under one (a window on a house's far side) hangs no
halo in the mist over it. What is up in the air (a fireball, a bolt, a
blast, flames) lights the roofs under it too. The big spells light the night
as they fly and burst. The moon waxes and wanes over eight days: full in a
clear sky it thins the dark and turns it a moonlit blue, so the land shows
in grey and silver; new, or behind cloud, the night is black (the HUD names
the full moon and the new). Windows keep their own hours: they come on one
by one at dusk, most burn through the evening, most go dark in the deep of
the night, and the early risers light theirs before dawn; a window on the
ground floor spills onto the street. A carriage under way throws a beam of
light along the road from its lamps, with a red lamp at its tail, and the
lighthouse's turning beams are shafts of light over the harbour. A lamp at
the water's edge lies broken in the water below it, wavering. The watch, the
bone-peddler and Greyveil's monks carry lanterns after dark that light their
way. In a storm the lightning draws the night back for an instant, and the
whole street shows in a cold blue light. On warm nights fireflies blink over
the grass. The street lamps are lit one by one as the lamplighter goes
round, and go out one by one at dawn. In the rain the wet stones at a lamp's
foot shine with its light; under the moon the sea and the canals glitter
silver; Velaquara's café tables each have a candle after dark. By day, on a
fair day, the shadows of clouds drift over the land with the wind. Under the ground there is no air full of light to
glow in: each torch lights its stretch of wall and floor, and the dark
between stays dark (`src/render/light.rs`, `night_layer` in
`src/render.rs`).

The weather turns twice a day and follows the season: showers
and thunderstorms with lightning in spring and autumn, fewer in summer, fog,
and snow in winter. It fades in and out, shows beside the hour in the HUD, and
the journal says when it turns. Indoors the house you are in is cut out of
the weather, so rain and mist go on in the street outside the walls but not
in the room. After dark the mist turns a deep blue-grey and every lamp and
fire hangs a soft halo in it. Trees and bushes bend in the wind, harder as the weather
worsens, and rain splashes rings on the ground. Walking into thick
forest dims the light to a green gloom, with sun coming through in patches.

## The seasons

The year turns through four seasons of three months each, and the North
shows every one of them (the tropics keep their rains instead, the desert
its dry, and the Void and the deeps under the ground no seasons at all):

- **Spring**: the grass comes up fresh and bright and starred with daisies,
  primroses, cowslips and violets, and the oaks are in new leaf, a lighter,
  younger green. The cherries flower in its first two months, clouds of
  pink blossom with petals drifting down from them on the wind and lying
  round their feet.
- **Summer**: the grass deep and olive, the woods dark green.
- **Autumn**: the grass goes tawny and dead leaves blow over it; oaks turn
  amber, birches butter-yellow, cherries crimson, the bushes rust, and
  leaves drift down from them.
- **Winter**: snow lies over the grass, a few dead stalks standing up
  through it, and the trodden earth of the paths is frozen hard, rimed, with
  snow in its hollows. Oaks, birches and cherries stand bare, snow along
  their limbs; pines are laden with it; bushes are snowy tangles, the
  flowers die back, and the turf roofs of the burrows are white. Snow lies
  on the roofs (`src/render/snow.rs`): over the houses' tiles and shingles,
  the chapel's and the abbey's slate and Gloamhold's keep, all but a ragged
  strip along each eave where it has slid, the courses showing through it
  and the roof itself in patches where it lies thin; on the ridges and the
  chimney caps (the flues kept clear by the fires), and on the tops of the
  turrets' cones. Icicles hang from the eaves that face the street. The
  halls under the mountain have the mountain for a roof, and stay bare.

The village's great oak turns with them (the elves' golden tree keeps its
gold). Cherries grow in the village, round the town and Duskhold and in the
elves' towns, and here and there wild in the woods. A season lasts three
months of the game's 30-day months, some twelve hours of play; the console's
`season` command goes straight on to the next one.

## Bounties

The guards of each realm's towns pay for the beasts and brigands that
trouble the roads (`src/game/bounty.rs`). Tap a guard and **Ask for work**:
they set a bounty on some creature of that realm (wolves at the flocks,
orc archers shooting at carts, the graveyard's restless dead, a tiger
taking goats at the jungle's edge, scorpions in the caravans' bedrolls) and
say how many and for what gold. Kills by you or your beasts count; the
journal keeps the tally, and any guard pays out when it is done. One at a
time; claim it and ask for another, or say it is not for you.

They judge who asks: a newcomer is sent after mongbats and slimes, one who
can fight after wolves, orcs and spiders, and only the hardened after trolls
and tigers. The guard says which way to look, for the nearest den with
nothing much worse beside it or on the way there.

`cargo run --release --example duel` shows how newcomers of each calling fare
against each creature, and `cargo run --release --example life -- 640 fight 3`
(or `trade`, or `vans`) plays a new character's first days, to see what there
is to live on.

## A house of your own

As in Ultima Online, you can own a house (`src/game/house.rs`,
`src/world/house.rs`). A provisioner sells the **deed** (2500 gold); use it
on open ground away from towns, roads and farms, and carpenters put up a
comfortable timber house with a garden before it, the gate a step in front
of you. They fell the trees, roll off the rocks and level the plot to the
ground before the gate (digging it into a rise or building it up on a
retaining wall where the land falls away, so a slope of a step either way
will do). If there is no room where you stand, you are told where the
nearest ground for a house lies. One house to a player; it is saved, and
put up again when you come back. The big map marks it (*Thy house*), and
the console's `house` says where it stands.

- **The hall**, through the double front door: a great stone fireplace on
  the back wall with a fire burning (it lights the room, and you can cook
  over it), its mantel set with candlesticks, pewter and a little clock,
  crossed swords above. Beside it a **tiger's head** snarls from its oak
  shield, and before it lies a **bear-skin rug**, head and claws and all,
  between two oxblood wing chairs. On the walls hang **paintings**: a
  ship in a gale under the moon, the mountains at dusk, a stern ancestor in
  his ruff; a stag's head, a suit of armour, a bookcase, a tall candlestand,
  and a table laid for supper.
- **The kitchen**, behind on the left: an iron range on a brick hearth
  with a pot on the boil and a copper kettle (cook here too), a dresser of
  blue-and-white plates and jugs, herbs drying, a scrubbed worktable with a
  loaf, onions and a cabbage, a still life over it, barrels and jars.
- **The bedroom**, behind on the right: a great four-poster under a blue
  canopy with a fur thrown over its foot, a washstand under a
  looking-glass, a wardrobe, a writing desk, a grey wolf's pelt by the
  bed, a portrait, and the **strongbox**, which opens on your bank box. Sleep
  here for nothing (see *The night, and sleeping*).
- **The garden**, fenced, down the path to the gate: roses against the
  wall, flowers, a straw beehive, a woodpile with its chopping block,
  raised beds of cabbages and of pumpkins and leeks, a bench and a well.

All of it is new pixel art, modelled and baked like the rest of the
furniture (`src/bake/home.rs`); each picture is painted cell by cell.
Furniture you make with Carpentry can be set down in any of the rooms.

## Cooking

**Cooking** is a skill: use a raw fish within two steps of a forge, a
campfire or a hearth and you cook it (hissing in the pan) rather than eat
it raw; the skill decides whether it comes off done or burnt to a cinder,
and rises as you cook. Cooked fish mends far more than raw (more still for
a good cook), and pets eat it too.

## The Undercroft

Gloamhold's cellar exists after all (`src/world/under.rs`,
`src/game/under.rs`). Once the thing that came up through the hatch is
dead, the hatch leads down: steps into **the Undercroft**, a realm of its
own under the land, halls hewn from the rock in a chain running east and
joined by passages, walled in black granite with a torch here and there.
Its walls are the faces of the rock itself: drawn only where they look
into a hall, running on from tile to tile without a seam, with the rock
lying solid and dark above them (no battlements under the earth).
It is never day there, so your lantern burns all the while (or drink a
nightsight potion); there is no weather, only water dripping somewhere in
the dark and the slowest, lowest music. Skeletons, zombies, great spiders,
slimes and trolls keep its halls, liches the far ones, and its strongboxes
hold gold, gems and now and then a fine weapon or a treasure map (full
again each time the world is loaded). A hatch in its first hall leads back
up into Gloamhold's keep, where somebody has laid the table again. At its far
east end a **crypt stair** climbs to a slab by the old graveyard, north of
the town, so the Undercroft can be gone through from end to end (and
entered from the graveyard before Gloamhold's cellar is dealt with).

Its strongboxes are locked, stay empty once emptied (through saves too), and
are filled again by whoever keeps the place every three days.

## Dolgrim, the forgotten dwarf city

Deep under the mountains lies **Dolgrim** (`src/world/dolgrim.rs`,
`src/game/dolgrim.rs`), a realm of its own in a band of the map below the
Void. Its way in is **the Dimgate**, an old dwarf door set in the foot of
the western range north-west of the town, rune-tree and stars drawn on it
in lines of pale light; tap it to take the long stair down (and tap the
stair's foot below to come back up). Drums answer from the deep.

- **The Old Delvings**: winding mine galleries with side chambers, ore
  carts left standing and the bones of miners, the rock veined with
  **iron, silver and gold**. Orcs, orc archers and a troll hold them now.
- **The Pillared Hall**: the city's great hall, rows of carved pillars
  banded in bronze (some fallen, their drums lying beside them), shafts of
  grey daylight slanting down from windows cut high in the mountain, and
  the fires the orcs keep burning there for their rounds (keep out of
  their light).
- **The Deep Street**: the old houses either side broken open and looted;
  a **forge yard** whose forges and anvils still work; and at the street's
  head the **Hall of Kings**, worn statues of the dwarf kings between its
  pillars, the bones of the last stand all about, a throne, and the last
  king's tomb with a locked strongbox (mythril ingots, now and then a
  mythril shirt, and arms with a virtue in them).
- **The Chasm**, crossed by one narrow bridge of stone.
- **The Pit of Flame** beyond it, its floor split by glowing fissures of
  molten rock, its walls veined with shining **mythril**: where the dwarves
  delved too deep and woke **the Bane of Dolgrim**, a horned and winged
  giant of shadow and flame with a burning blade, who cracks a whip of fire
  at those who come near and casts fireballs and flame strikes. Its hoard
  lies at the Pit's far side.

**The orcs and the dark.** The city itself is still: the orcs hold the
Old Delvings, between the stair and the city, and keep there. But every few
minutes the **drums** begin (the music quickens with them) and a
**war-band** of four or five orcs, an archer or two and now and then an
orc lord comes up out of the Delvings on its round: through the Pillared
Hall, up the Deep Street to the Hall of Kings, and back down again. In
Dolgrim **the dark is your friend**: shutter your lantern (use it from the
pack) and keep away from fires, the shafts of daylight and the glowing
rock, and the orcs see you only within three or four paces, and harder
even then; you hide more easily and stay hidden longer as you creep. The
status line says *In shadow* when you are. With the lantern lit or in the
light they see you as anywhere.

It is darker than the land but not as black as the Undercroft (the light
shafts and fires help, and the mythril shines of itself), and it has its own
music: a low horn over a drone and, far off, slow drums in the deep.

### Mining and mythril

The deep veins are mined like the mountains, with a pickaxe, but each metal
wants skill: **iron** any miner, **silver** 40 Mining, **gold** 60, and
**mythril** 85. A vein is worked out after a while and shows again later.
At a forge, *Smelt all ore* smelts every ore in the pack: iron to ingots,
silver to silver bars (the smith buys them well), gold straight to coin,
and mythril to **mythril ingots**. With mythril ingots in the pack the
smithing window offers a **mythril sword** (8 ingots, 85 Blacksmithy) and a
**mythril shirt** (14 ingots, 90): armour stronger than plate.

## The Scarlet Parrot, and the dancers of the Indian cities

In Velaquara, over the canal from the library (`tp the scarlet parrot`), stands
a revue house. From noon until three in the morning its dancers keep the stage,
to a drum and a lute, in three acts that take turns: the plumes, the silks, and
the low tide (`src/bake/revue.rs`, `src/game/shows.rs`). On its walls hang seven
paintings; tap one to see it from close to.

Before the great temple of **Kanakpur** and in the south square of
**Suryagarh** (`tp 38 276`), from morning until late, three classical dancers in pleated silk and ankle bells have
a stone floor of their own, with a drummer and a singer.

By the ghats of Kanakpur stands the **Hall of Mirrors** (`tp the hall of
mirrors`): two acts, the mirror-work skirts and the first rain, before a carved
screen with lamps behind it, and four portraits of Indian dancers on the walls.
The house itself is carved all over (`src/bake/mandapa.rs`), after the temples
of Belur and Halebidu: elephants, creepers and lions round its foot, dancers
and musicians in niches between turned pillars, and towers upon the roof. The
studio has the same walls, as *Carved dance hall*, and the statues. All the
dancers can be spoken to (`src/game/shows/patron.rs`): thrown a coin, or a
handful, for which a flower comes back; and asked for another of their acts,
or, at the two temples' floors, for one of three tales, danced while it is
sung. A house that has had a hundred gold dances what it is asked for nothing.

**The year.** The journal's third tab is a calendar (`src/game/fetes.rs`): each
month's days, the moon of each and the nights that it rises red, and seven
celebrations, each with a page and a way to it on the map. *The Night of Lamps*
(`src/game/feast.rs`) is kept at Kanakpur at every full moon: lamps drift out
upon the river, one of them the player's if they like, nine dancers share the
steps, and rockets go up from a raft. The others go by the date, the game's or
that of the player's own world: the *Lantern Festival* in Chang'an, with a
dragon and riddles (January), *Carnival* in Velaquara (February), the *Maypole*
(May), the *Midsummer Fire* at Maidenburg (June), *Harvest Home* (September)
and *Midwinter*, with a gift under the tree (December). Each is set out while
the player is near, and has somebody to speak to. All that day the town is
dressed for it (`src/game/decked.rs`): something by every door, something on the
lamp-posts, and swags along the houses. In the console: `calendar`,
and `festival lamps`, `lanterns`, `carnival`, `maypole`, `midsummer`, `harvest`
or `midwinter` to be there at once. What they are made of
(`src/bake/fetes.rs`) is in the studio.

In **Amberwood**, under the golden tree, stands the **Hall of the Evening Star**
(`tp the hall of the evening star`), which is the elves': white trunks that lean
together into arches, dancers in silver under them and blue glass that shines
by night (`src/bake/moonhall.rs`), three silver buds upon the roof with a star
in each, golden boughs come up through the corners, and a lake before the door
to see itself in. From noon until the
stars go in, two acts take turns before a white willow with the moon behind it:
the falling petals, and the evening star, who have the sky for a cloak. A harp,
a drum of glass, a pool with stars in it, and four paintings; and the dancers
take a coin and a wish, as the others do. All of it is in the studio.

The houses and the floors are laid out in the plan; the stage, the curtain, the
dancing-floor and the paintings are in the build studio, among the furniture.
Where a floor is taken up, nobody dances.

## Maidenburg

On the east coast, between the Vale and the elves' haven, stands a fortress
city in little, after Magdeburg on the Elbe (`src/world/magd.rs`): a curtain
wall with round towers under red tile, earth bastions thrown out in points
and a wet moat round them that runs to the sea. The road from the Vale to the
haven goes through it, by a gate and a bridge at each end.
Inside, a cathedral of pale stone with two great towers side by side, the
tallest things in the North (`src/render/dom.rs` draws them whole, even when
their feet are below the view); and before it the old market, where a
**Golden Rider** sits his horse under a canopy, with a smithy, a bank and a
tavern. It is guarded ground, and whoever keeps the cathedral can heal. Where
another seed's roads already run through the place, it is not built.

## Greyveil Abbey

High in the southern range, just east of the old pass road, the mountain
closes round **Greyveil Abbey** (`src/world/monastery.rs`): a cloister on
the topmost terrace, walled in by the rock, its gate looking south over
the slope below. Its **church** is soot-dark gothic stone under a spire,
the altar between candles and benches down the aisle; beside it the
**cellar**; in the middle the green **garth** with its well and herb beds,
the wine barrels stacked by the gate. It is guarded ground: nothing wild
comes into it or its vineyards, and its music is the eerie kind.

Its **monks** go about the cloister in grey shrouds of undyed linen, the
hood drawn so far forward the face is only a shadow; a lantern or a staff
now and then. They speak seldom and strangely (the bell that rang itself,
the stair with one step more going down, the door under the church that
is opened from the other side). Two or three of the brothers have been at
the barrels: hoods thrown back, red in the face, wine on their habits,
they lurch about the barrels talking nonsense, and will not stop.

Below the gate, on the terraced south-facing slope, are the **vineyards**:
rows of old gnarled vines trained on stakes and wires, a lane winding down
through them to the pass road. They follow the year, heavy with dark
grapes from midsummer to autumn, green in spring, bare canes in winter.
The **cellarer** sells the abbey's wine, *Greyveil red* (and bread): drink
it from the pack for a little health and a strange moment.

## Boats

A **small boat** (400 gold, from a provisioner) goes in the pack folded, as
a deed does in Ultima Online (`src/game/boat.rs`). Use it standing by open
water and it is launched, with you aboard: then the water is your way and
the land is not, rivers, lakes and the sea alike, and a tap on the shore
rows you there to step off, the boat folding back into your pack. You sit
in it as it bobs, its near gunwale over your legs. Horses will not board,
the realms' waters do not run together (the current turns you back at the
edge of yours), and a gate or a Recall folds the boat away. A save made
afloat is loaded afloat.

### Sea serpents

Out on open water, well away from any shore, a boat may draw up a **sea
serpent** (`src/game/serpents.rs`): a long dark neck and two coils breaking
the foam a little way off, and it comes for you. It swims and cannot leave
the water, so you can fight it from the boat (a bow serves well) or row for
the shore; once you're ashore and gone it sinks back into the deep.

## Mark and Recall

Two spells of travel, as in Ultima Online (`src/game/runes.rs`), their
scrolls sold by the mage with **recall runes**. Cast **Mark** (6th circle)
with a rune in your pack and it takes the place where you stand; cast
**Recall** (4th circle) from anywhere, even another realm, and the world
folds and sets you down there again, your horse under you and your
following beasts at your heel. One rune is kept marked at a time; marking
again moves it. Mark it in your house and home is always a spell away.

## Alchemy

**Alchemy** is a skill (`src/game/alchemy.rs`): buy a **mortar and pestle** from
an alchemist or a mage and use it from the pack. Its window has two pages. Under
**Recipes** each mixture thou knowest shows what goes into it and the chance of it;
the skill decides whether it takes or curdles (what went in is spent either way),
and rises with brewing. By a **cauldron** it goes better.

Six everybody knows: **heal** (ginseng and garlic), **cure**, **mana**, **nightsight**
(the dark thins for about a night), **poison** and the **explosion** potion. Seven are
to be **found out**: under **Mix something**, put two or three things into the mortar
and grind them. If it is a mixture, it is thine from then on; if not, the smell of
it says how many of those things belong together. They want goods from far away
besides reagents: pepper, tea, salt, wine, emberspice, moonpetals.

| Potion | What it does |
|---|---|
| swiftness | the arm is quicker, and the feet, for two minutes |
| strength | a quarter more harm done, for three |
| stoneskin | twelve more armour, for two and a half |
| greater heal | closes deep wounds |
| silver-tongue | a little off every price, and a little on what one sells, for five minutes |
| the unseen | one is not there |
| foresight | shows which goods from this town would fetch most, and where |

**Eight alchemists** keep shop: in Chang'an, Velaquara, the Town, outside the walls
of Duskhold, in Kanakpur, Roma, Zafaran and Samaki. They sell reagents, **bundles of
herbs** (to be sorted: use one from the pack) and potions, buy what thou brewest,
and each will teach two of the seven for gold. In the window is a **card** for what
the town is short of; it pays better than the counter, and there is a new one every
three days.

**It is all on the towns' books** (`src/economy.rs`): *herbs* and *potions* are the
twenty-seventh and twenty-eighth goods. Herbs grow at Jingdezhen, the Village, in
Amberwood, at Kanakpur and Dzimba; the alchemists of the greater towns boil them with
wood, and with glass where there is glass; and the caravans carry both. A **fever**
in a town empties its shelves and sends the price up (and goes on with the caravans:
*Fevers*, above), a **blight** in the herb
gardens is felt in every shop that they send to, and what one sells is there the next
day, and cheaper. A studio builder can put up an alchemist's shop (*Shops*) and set
what each town grows and boils (*Trade*).

## Treasure maps

Good fishers now and then pull up a stoppered bottle with a map rolled
inside it, and now and then an old boot. As in Ultima Online, the strong creatures of the land (orc lords, trolls,
ettins, liches, dragons, dacoit chiefs and the like) now and then carry a
**tattered treasure map** (`src/game/treasure.rs`). Read it from the pack and
it shows a spot somewhere in your realm, thirty to seventy paces off,
marked with a star on the big map and followed in the journal. Stand on it
with a pickaxe and dig (the journal's **Dig** button, or use the pickaxe from
the pack): an iron-bound chest comes up out of the earth with gold, gems,
scrolls and potions in it (and at the higher levels a fine weapon or armour),
and what guards it comes up too: skeletons, or a lich and an orc lord, or in
the tropics dacoits and a tiger. A map's level (1 to 3) says how rich and
how guarded. One map is followed at a time.

## Archery

**Archery** is a skill of its own: a **bow** (40 gold) or a **longbow** (80,
slower and harder-hitting) from the blacksmith, and **arrows** from the
smith or a provisioner. In war, a bow strikes from up to eight tiles off: you
stop where you stand and loose, the string twangs, and the shaft flies to
its mark and strikes when it gets there (a miss flies by). Each shot spends
an arrow; with none left you stop and are told so. The bow is drawn in your
hand in war. A woodsman can make their own with **Bowcraft/Fletching**: a
fletcher's kit from the blacksmith, used from the pack, turns logs into a
dozen arrows (one log), a bow (six) or a longbow (ten), the skill deciding
whether the wood is shaped or spoilt; a master's bows are sometimes fine
ones. The orc camp keeps **orc archers** now too, who stand off
at a distance and shoot (and drop arrows when slain). The new **Ranger** starts with Archery, Tactics and Animal
Taming, a bow and eighty arrows: an archer with a beast at heel.

## Hiding

At peace, with no creature close on your heels, press **X** (or Hide on the
Hiding skill in the skills window) to slip out of sight
(`src/game/hiding.rs`). Creatures after you lose you, and the rest don't spot
you; you show only as a faint shape and the HUD says Hidden. You may walk on
hidden, though each step risks showing yourself, the less so the better you
hide; running or riding, going to war, casting, speaking to someone or taking
a blow brings you out at once, and a creature that stumbles right onto you
finds you. The **Rogue** now starts with Lockpicking, Hiding and Poisoning.

## Magic arms

The fiercer creatures (the more fame they are worth, the likelier), the
Undercroft's strongboxes and the chests dug up with treasure maps sometimes
give up **magic weapons and armour** (`src/game/magic.rs`). A weapon's virtue
adds to every blow: *of ruin* +1, *of might* +3, *of force* +5, *of power*
+7, *of vanquishing* +9. Armour's and a shield's adds to its armour: *of
defence*, *of guarding*, *of hardening*, *of fortification*, *of
invulnerability*, three more each step. The pack shows the bonus, and a
merchant pays far more for them.

### Cursed arms

Not every virtue was worked kindly (`src/game/curse.rs`). Any magic piece
may be **cursed**, and those taken from the dead (skeletons, zombies,
liches, the Void's wraiths, Saltgrave's folk) nearly half the time; nothing
shows it until you put it on. Then the curse wakes: the hilt grows to your
palm, the mail closes like a cold hand. It **will not come off**, nor let
anything else take its place; every so often it drinks of you (never below
a quarter of your health), and out in the night the dead come for you more
than anything else. Its virtue still works. A **healer** can lift it
(*Lift the curse*, 100 gold and 100 more for each step of its virtue), and
what is left burns cleaner: a step stronger than it was. Death strips it off
with the rest, still cursed, and named so.

## The Grave Rot

A sickness of the dead (`src/game/rot.rs`), caught now and then from a
zombie's blow and from breaking open graves (twice as readily under the red
moon). It starts as a fever, then the rot spreads, then it is deep, a few
minutes a stage; while you have it your wounds will not close by
themselves, and once it spreads it eats at you (never below a tenth of your
health), the deeper the faster. The HUD names it. A healer cures it outright
(*Cure the Rot*, 60 gold); a cure potion or the Cure spell burns out the
fever but only beats deeper rot back a stage; a night under a roof sweats
out the fever.

## Karma, fair and foul

Karma's titles go down as well as up (`src/game/karma.rs`): below nought
you are *Dishonorable*, then *Dastardly*, *Wicked*, and at the bottom
*Dread*. From Dastardly down, merchants ask a quarter more of the likes of
you and healers will not raise you (an ankh shrine still will); but the
dead begin to take you for kin, coming for you less in the night and waking
less when you rob their graves, and the Wicked they leave almost wholly
alone. From Honorable up, the will-o'-the-wisps do not lead you astray, and
the Noble pay half for a room. The *Dread* have a price on their heads: out on
the roads by day, **bounty hunters** may come for them.

### The shrines, for the living

Tap an ankh shrine while alive (`src/game/shrine.rs`). The fallen (karma
below nought) may **atone**: 100 gold to the alms-box wins back 250 karma,
up to five times a day, and never above nought by gold alone. Anyone not
Dastardly or worse may **pray** once a day and is **blessed** until the
next dawn: wounds close twice as fast and the dead come half as often in
the night (the HUD says *blessed*). To the Dastardly the stone is cold.

## Vampires, and Castle Morvaine

South of the town, between the farms and the dragon's hills, **Castle
Morvaine** stands on a dead heath (`src/world/morvaine.rs`): black walls,
round towers under black slate flying blood-red pennants, bare trees and
bones in the grass about it. Inside, a courtyard gone to ruin (a little
graveyard of the Count's get, candles burning for no one, two gargoyles
over the path, a well that is not for water) and the keep, where **Count
Vharos** keeps his throne. Nobody keeps the peace here.

The vampires (`src/game/vampire.rs`) **drink as they strike**: half of
every blow comes back to them. Their grey **thralls** keep the castle with
them, and bats. **They sleep by day**: from first light till evening the
vampires and their master lie in the castle as still as the dead (only the
thralls keep watch), and a sleeper wakes only when struck, so a bold hand
may go in by daylight. **They hunt by night**: at dusk the stone lids grate
open, and at night they come for anyone within reach of the castle, and
walk the land about it, stepping out of the dark at travellers (more often
under the red moon). Caught out of doors by day away from their castle,
**the sun burns them** to ash.

A vampire's bite may give you **the Vampire's Kiss**. A healer can cleanse
it (*Cleanse the bite*, 80 gold), and a cure potion, the Cure spell or a
prayer at a shrine draws it out; left a few minutes, it **turns you**. A
vampire burns in the sun out of doors by day (never below a tenth of your
health: get under a roof), drinks a quarter of every blow it strikes, sees
in the dark, and the dead take it for one of their own. No healer can mend
it: only **the Count's death** frees his get, and he stays dead (and much
karma for it). The folk talk of Morvaine while he lives.

## The bone-peddler

Out on a road of the wild at night, now and then a lantern comes bobbing
along it: a hooded figure bent under a pack that clicks like bones
(`src/game/peddler.rs`). One a night at most, and gone at dawn or when you
leave the road far behind. **Grave dust**, scattered on yourself, hides you
from the dead till dawn (the night sends none of them, and the graves you
rob seldom wake); a **bane-lure**, burnt, calls your Nemesis to you wherever
you are; bloodmoss, nightshade and cure potions. The peddler buys gems,
and the skull of your bane.

## Grave-robbing

A pickaxe used beside a grave breaks it open (`src/game/graves.rs`): in
Hollowmere only after dark (by day the old mage is at his chapel door), in
the old graveyard of the wild at any hour. As often as not there are only
bones; else coins pressed into a dead hand, a gem where an eye was, or old
arms with a virtue in them, which off the dead are as likely as not cursed.
Every grave costs karma, and the dead do not always lie still while they
are robbed. The red moon makes the graves give up more, and wake more. An
opened grave is empty for a week. Rob three or more in a week and no bed is
safe: asleep at an inn or in your own house, you may wake in the black of
night to the smell of earth and **a revenant** at the foot of the bed,
come for what was taken.

## Camping

Out of doors, use **logs** from the pack (Kindle) to light a campfire on the
bare ground beside you (`src/game/camping.rs`). It burns about five minutes,
throws its light round about by night (and a halo into the mist), and fish
can be cooked over it. Camping decides whether the kindling takes, and a log
is spent on each fire that does; two may burn at once.

## The night, and sleeping

The night passes on its own, but slowly (`src/game/night.rs`). From first
light till evening the clock turns three times slower (`DAY_SLOW`), so a
day of play lasts about thirteen minutes before the evening comes on; the
evening passes as the calendar has it; and in the deep of the night the
hours crawl again (`NIGHT_SLOW`), some five minutes of dark for one who
stays awake, with something befalling them every minute or so out of
doors. Sleep and the night is gone: you wake at first light. As the light
goes the journal warns you to find an inn; when night falls it tells you
the hours will crawl; and if you see the dawn awake, it says so.

- **An inn.** From dusk, every barkeep and every inn's provisioner lets a
  room (20 gold, *A room* when you talk to them). Safe, and you wake whole.
- **Your own house.** Free and safe: the Sleep button, or Z.
- **Sleeping rough.** Out of the towns, beside a burning campfire, and
  not where it is too cold: never in the North's winter, nor up among the
  mountains. Free, but you wake with three-quarters of your health, and the
  dark may come to the fire first (less often with Camping, more on a road):
  a wolf pack or brigands at the edge of the firelight, the dead, a
  cutpurse gone with your gold, or the fire dead and the cold in your bones,
  with the night still to get through.

Awake out of doors at night, off guarded ground, something befalls you
every minute or so: a wolf pack (a tiger in the tropics, jackals in the
desert), brigands (mostly on the roads), the dead rising, bats, a stumble
in the dark (a horse may throw you), a cutpurse, the cold, a
will-o'-the-wisp that leads you astray and drains your mana, or only
something walking beside you. A lantern stops the stumbles and draws
brigands; a fire keeps off the cold and the stumbles and makes the beasts
warier; hiding makes you harder to find; the cold counts most in winter
and in the mountains. What the night sent goes back into it at dawn,
unless it is still upon you.

### The Blood Moon

Every seventh night the moon rises red (`src/game/bloodmoon.rs`). Through
the day before it the folk talk of little else; at dusk the sun goes down
in blood and the journal warns you to get under a roof. Then the dark
itself is red, and the night is worse in every way: its perils come twice
as often and seldom pass you by, each brings one more of its kind, the dead
are the likeliest of them, and all it sends is **blood-mad**, half as hardy
again. Sleeping rough under it is a poor gamble. But what you slay under the
red moon gives up twice its gold, and often bloodmoss still wet. The HUD
names it; the console's `bloodmoon` makes tonight one.

## The Nemesis

What kills you remembers you (`src/game/nemesis.rs`). When a creature of
the wild brings you down (not a fall, the cold, or a tale's own monster) it
takes a name and an epithet (*Skragoth Red-Maw*, *Heskul the Patient*),
tears half the gold from your corpse and carries it off, and keeps the
place of the killing as its **haunt**. It is your bane until it is slain:
- it goes off with its prize first: for some two and a half minutes after you
  are raised it is not there, and you can fetch your things;
- after that it is always about its haunt when you come near;
- each time it kills you again it grows (up to five times): hardier, its
  blows heavier, and it takes half of your gold again (from a newcomer it
  learns nothing, and stays as it was);
- out in the night, far from its haunt, it may pick up your trail and come
  for you, sooner under the red moon;
- the folk talk of it and say which way it prowls, and the big map marks
  its haunt.
- and each time it kills you again it **learns** something of it: to
  poison its blows (*venomous*), to heal on your blood (*ravenous*), to
  shrug off blows (*thick-hided*), or to hunt you the more often
  (*relentless*); the folk say what it has become.

Slay it and all the gold it took is on its corpse, with its skull for a
trophy (a merchant gives 250 for it), and great fame and karma. Its name,
strength, gold and haunt are in the save.

## Tracking

Press **T** (or Track on the Tracking skill) to read the ground
(`src/game/tracking.rs`): a window lists the creatures you find about you,
nearest first, each with which way it lies and how many paces off. The skill
widens how far you can read and how much you notice (big creatures near by
are easy, small ones far off want skill). **Follow** one to mark the way to
it on the ground. Each row, and the journal when you tap a creature at peace,
says how a fight with it would go by your reckoning: an easy kill, a fair
fight, dangerous or deadly (by your weapon and skill, or your spells).

## Carpentry

Buy a **saw** from the provisioner (`src/game/carpentry.rs`). Use it for
its window: stools, chairs, tables, bookshelves, dressers, writing desks,
wardrobes and weapon racks, each for so many logs, the skill deciding
whether the wood is shaped or spoilt. Use a piece of furniture from the pack
inside your own house and it is set down on the floor beside you; the
window can take it all up again. Furniture is saved with the house.

## Inscription

The librarian sells a **scribe's pen** and **blank scrolls**
(`src/game/scribe.rs`). Use the pen for its window: every spell in your book
can be written out as a scroll, for a blank scroll, the spell's reagents and
its mana. Inscription against the spell's circle decides whether the words
take; the skill rises with the writing, and the librarian buys the scrolls.

## Music

The barkeep sells a **lute** and a **drum** (`src/game/music.rs`). Use one
from the pack to play for a few seconds (you hear the tune). Played well,
Musicianship **soothes** the creatures about you: they forget their quarrel
for twenty seconds or more, unless you strike them again. The mindless dead
and slimes will not hear it, a creature too enraged to be talked down won't
either, and the fiercer a beast the harder it is to calm. Play at the pub
and the drinkers toss you a few coins now and then.
The new **Bard** starts with Musicianship, Swordsmanship and Healing, and a
lute.

## Poison

Spiders, scorpions and the Queen of the Dunes carry **venom**
(`src/game/poison.rs`): a bite may poison you, lesser, regular or deadly,
and the poison eats at your hit points every few seconds, through any
armour, until it wears off ("Poisoned" shows where an action would, and
your skin takes a sickly green). A **cure potion** draws it out: the healer
sells them, and an alchemist brews them from garlic and spider's silk. So
does the second-circle spell **Cure** (*An Nox*: garlic and ginseng), whose
scroll the mage sells. The other way about, an alchemist can
distil nightshade into a **poison potion**; use it with a blade or club in
hand to coat it (the **Poisoning** skill decides whether the coat takes),
and the next few strikes may poison what they cut, the deadlier the more
skilled you are.

## Tailoring

Buy **scissors** and a **sewing kit** from the provisioner
(`src/game/tailoring.rs`). Use the scissors beside one of the farms' sheep
to shear it for wool: it is left thin and pale, and grows its fleece back in
a while. Use the sewing kit for its window: spin two wool into a bolt of
cloth, cut a bolt into eight bandages, or sew eight bolts into a robe (a
master tailor's may come out fine). The provisioner buys wool and cloth.

## Lockpicking

The strongboxes of the Undercroft and the iron-bound chests dug up with
treasure maps are **locked** (`src/game/locks.rs`). Buy lockpicks from the
provisioner and tap the chest: you work at the lock for a few seconds, and
your Lockpicking against the lock decides whether it clicks open. A failed
try may snap the pick. The skill rises as you work, and some locks are
beyond a beginner's hand altogether.
The new **Rogue** starts with Lockpicking, Hiding and Poisoning, with picks
and poison in the pack. A custom character who picks one of the
newer crafts starts with its tools.

## Animal Taming

As in Ultima Online, a wild beast can be tamed (`src/game/pets.rs`). At
peace, tap one: its window says what skill it wants and offers **Tame**, and
you speak softly to it for a few seconds ("Will you be my friend?") before
it accepts you as its master, ignores you, or turns on you. Animal Taming
rises with trying, fastest on beasts a little beyond you. Rabbits and rats
are a beginner's; jackals and crabs want 30, wolves 45, pandas 60, spiders
65, starbats 70, tigers 75, the Void's stalkers 85, and a dragon 98.

Two may follow you at once. A pet fights whatever you fight and whatever
comes at you, and what it bites turns on it; it mends slowly, follows you
through the moongates, and is gone if it dies. Tap it for its health and to
bid it **follow**, **stay** or go free (**release**). A pet must be **fed** fish or bread
(its window has a **Feed** button): its loyalty falls slowly while it goes
hungry, you are warned as it grows restless, and a beast left unfed long
enough goes back to the wild. A meal mends it too. **Name** gives it a name
of your choosing. Pets are saved with you. The new **Tamer** starts with Animal Taming, Healing and Wrestling.

Bandages mend pets too: unhurt yourself, the Bandage button binds the
wounds of a hurt pet beside you, by your Healing.

## Sound

Everything you hear is made on the spot in the browser with the Web Audio
API (`web/audio.js`), from noise and oscillators shaped by filters and
envelopes: there are no sound files. The game only says what was heard and
where (`src/game/sfx.rs`), and it is played quieter with distance and panned
left or right as it lies on the screen: the whoosh of a swing, the thud of a
blow and the clang of one caught on a shield, death cries, the shimmer of a
spell and the rising chime of a heal, coins at the counter, a door, the axe
and the pick, the splash of a line, the rush of a moongate, the tick of a
skill rising, the guards' lightning, the toll for your own death, the groan
of the dead rising in Hollowmere, the creak of the hatch at Gloamhold, a bell
when a tale is done.

Your **footfalls** change with the ground (grass, stone, sand, snow, the
boards of a house or a bridge) and turn to hoofbeats in the saddle, and a
creature gives voice as it turns on you: wolves growl, skeletons rattle,
the dead moan, orcs, trolls and dacoits shout, spiders and scorpions hiss,
bats shriek, and tigers and dragons roar.

Under it runs the ambience, from where you stand: wind (stronger in storms,
snow and the desert), rain, and thunder rolling now and then in a storm;
running water near rivers and lakes; crickets by night and birds in the
woods by day; and in the Ethereal Void, no wind at all, only a low, slowly
beating hum. Indoors it is all muffled.

Over it plays a quiet **score**, also made as it plays: each kind of place
has its mode, pace and instruments, a melody wanders the mode in phrases
(often answered by a varied repeat) over a drone or slow pads, and a drum
keeps time where the place has one. The town has a lute in D Dorian; the
wild a lone flute over a drone; Hollowmere and Gloamhold slow bells in the
Phrygian dark; Karak Dhum low horns; the tropics' cities a sitar over a
tanpura with tabla in raga Bhairav, their wilds a bansuri in Kafi; the desert
an oud in Hijaz with a frame drum; the Void bells in Lydian, and Asterhal a
harp. By night it slows and drops lower; when something is on you the
fight's own drums and ostinato take over, and it all cross-fades as you
go. **U**, or the button in How to play, turns the music off and on. Sound starts with your first touch
or key (as browsers require); **N**, or the button in How to play, turns it
all off and on, and the choice is remembered.

## Art details

The ground is painted in two greens, a deep one and a sunlit olive, with
blades of grass, clover and the odd flower; tracks have pebbles, ruts and dry
grass at their edges; water swells and is painted in scattered wavelets
(low arches of pale crest over dark trough), paler and greener in the
shallows along a bank, with a line of foam where it meets it; rock is cracked and spotted with lichen. Woods mix
oaks, pines and white-barked birches, with cherries among them, and every
one follows the season (see *The seasons*). Trees are baked from clumps of small leaves, each leaf
lit as part of its clump (`src/bake/trees.rs`), so a crown reads as a few
solid masses: yellow-green where the light falls on their upper left, cool
and deep beneath, with glints and gaps between the leaves. Oaks stand on
flared roots and fork into limbs under their clumps; pines rise in tiers of
drooping boughs to a spire; birches carry light crowns with hanging ends;
cherries fling their limbs out wide and low under a broad flat crown; dead
trees fork crookedly twice over. Bare in winter, a broadleaf's limbs end in
sprays of forking twigs where its clumps would hang, snow lying along the
tops of the limbs that are not too steep for it and caught where the twigs
fan out. Hedges are banks of leafy clumps.

The mountains are broken into crags: each tile of rock is a 3x3 grid of
heights, pushed up and down by how deep into the range it lies (and not
at all at its edge, so the rock still meets the ground), cut into eight
small faces. Each face is lit in hard steps graded against level ground,
so the slopes turned to the light stand out from those turned away, and
is laid with bedded rock (`TEX_CRAG`: slabs wider than tall, lit along
their upper rims, dark clefts between) turned to run along the slope's
contour, so the beds go level round the mountain. Snow lies thicker the
higher above the season's line and the gentler the slope, the beds
showing through it on the steeper faces. Rock that stands between you
and the eye is cut back above your height to faint panes of glass, the
rock below you staying solid.

The desert's ripples meander and fork rather than running in straight
lines: each rises on a long lit slope to its crest and drops on a short
shadowed lee. The moongates' standing stones are baked props
(`P_MENHIR`, three shapes): rough-hewn blocks of the one stone, each a
little narrower and turned from the one below, spotted with lichen.

Houses have thin walls, as Ultima Online's do: a wall stands on the outer
edge of the house's footprint rather than filling a whole tile, so the rooms
run right up to it, furniture stands against it, and the doors swing in
from a doorway cut through it (the castle's keep, the fort and the burrows
keep their thick walls). Plastered houses are half-timbered; windows have frames, mullions, painted
shutters and, on the ground floor, boxes of flowers, and they glow warm after
dark. Roofs are laid tile by tile, a few darker, some green with moss, under
an eave that shades the wall below. Halls and houses have a woven rug on the
ground floor.

Floor boards are laid in lengths with staggered butt joints and a nail
by each. Every building sits in a soft shadow at its feet, reaching
furthest on the side away from the light. Smoke and fog banks are drawn
as soft haze (a radial fade, draw op 23), never as hard discs.

Timber and masonry are textured as they are baked: wood shows grain along
each board, dark seams between planks and the odd knot, and stone is laid in
courses of blocks, each its own shade, with mortar between. Houses are
furnished to suit who lives there (`src/bake/furniture.rs`): four-poster
beds under patchwork quilts, ladder-back chairs, tables laid for supper,
bookcases with gilt spines, jars, scrolls and a skull, iron-bound chests,
and chimney breasts with a mantel, candlesticks and a pot by the fire. Then
the trades: the smith shows a weapon rack and suits of mail, the mage brews
in a cauldron beside an armillary sphere, the healer hangs herbs to dry, the
banker and the librarian write at desks with pigeonholes, the pubs keep
dressers of crockery and jars of pickles behind the bar, and the small folk
have spinning wheels, wardrobes, dressers and potted plants. Iron
candle-stands light the halls, and the castle keeps its lord's arms and
armour. The burrow mounds catch the light on one side and fall into
shade on the other; their turf is the meadow's own grass, and their
earthen fronts are banks of stones packed in earth under a ragged lip of
turf, inked only along their outer edges so a row of them reads as one
bank. The village's great tree is baked like every other tree
(`bake::bake_great_trees`, in its own 256-pixel atlas): a thick bole on
spreading roots forking into seven great limbs under heavy clumps, some
three times an oak's size, with the lanterns strung through its boughs.

### Rooms and stairs

No two houses are laid out alike (`src/world/rooms.rs`). The homes, the
flats upstairs and the inns' rooms are furnished when the town is finished,
each its own way: a storey may be split by an inner wall, a low cut-away
wall in the house's own stone or timber with a beam or coping along its top
and an open doorway in it, so a kitchen, a workroom or a bedroom lies behind
the hall, a bedroom off the sitting room, a nursery with its cradle, a study,
or two guest rooms side by side over the inn. Each room is set out from its
own kit along its back wall and its left, with a table and its seats or a
worktable in it and a rug under what stands there, and each land keeps its
own ways: hearths, skins and hunting tapestries in the North; couches,
stools, jars and urns in Rome; folding screens of red lacquer and potted
plants in China; low seats, store jars and looms in the desert; great beds,
copper baths, longcase clocks and pictures in Velaquara. Every free tile is
still reached from the door, or the house is tried another way.

The stairs are fitted to each house once its rooms stand
(`src/world/stairs.rs`, drawn in `src/render/stairs.rs`): a flight along the
back wall or the left, one climbing out from a wall to it, a short one, or a
spiral in a corner, never where it would wall a room off. What they are built
as follows the house: timber with a handrail and balusters in the North,
dressed stone (the dwarves' granite, Rome's and the villas' marble, the
desert's mud plaster), stone spirals in the mage's tower and the dwarves'
halls, a timber spiral for the elves, wrought-iron spirals in Velaquara's
shops and towers, ladders to lofts and up the pagoda, and steep red-lacquered
stairs with gilt newels in China. Upstairs the flight below shows through its
stairwell.

Figures are lit warm on the lit side and cool in the shade, the top edge of
each shape catches the light, and outlines take a deep shade of the colour
they border rather than plain black. Orcs and trolls have tusks and wear
pelts over their shoulders, orcs a black topknot; elves have long pointed
ears. Giant spiders hunt the deep woods: eight jointed legs walking in two
alternating sets, a cluster of red eyes, fangs that open to strike.

## The market

Duskhold's square holds a market round the fountain: six stalls under
striped awnings, each with its keeper standing at the end of the counter: the
herb-seller (garlic, ginseng, mandrake, blood moss), the baker, the
fishmonger, the clothier (robes and leather), the alewife and the
apothecary (bandages and potions). Each keeper sells only what is on their own
stall, and cries it across the square. A crowd of townsfolk, many with
baskets on their arms, goes from stall to stall: they stop at a free one,
look the wares over, haggle with the keeper, and move on to the next, or
stroll across the square. After dusk the wares are covered, a lantern is lit
on each stall and the crowd only wanders. (`game/market.rs`,
`world::Map::market`.)

## The village and the rivers

Two rivers run through the land: one from the northern hills down through the
west to the sea, one from the eastern uplands to the south-eastern shore.
Where a road crosses one there is a bridge, and fords here and there keep the
land beyond them within reach.

A bridge (`src/render/bridge.rs`) is a deck of boards laid across the way, on
a beam and piles standing in the water with its shade under it, and a rail
down either side, the near one drawn before whoever is crossing. It is built
as the land builds: rough timber in the North, posts and slack rope in the
tropics, vermilion rails on stone piers in China, a stone parapet over arches
in the Roman land. Where a road crosses askew its steps are cut off and the
rail runs along the cut.

West of the town, along a lane, the small folk live in a village of burrow
houses: earthen walls dug into turf mounds, round doors and round lit windows,
a chimney pot smoking on each mound and a flower bed by every door. There is an
inn, a shop, a mill whose wheel turns in the river beside it, and a great tree hung
with lanterns over the tables on the green. The village is a peaceful place: a
thick hedge runs all round it, its gates are shut to beasts like any door, a
hayward keeps the gate, nothing spawns inside, and no Shadow falls there. The
small folk stand about chest-high to a man, barefoot and curly-haired, and talk
of gardens, elevenses and parties rather than war. (`world::Map::village`.)

## Doors and storeys

Doors are shut until someone opens them (`src/game/storeys.rs`). The player
and the townsfolk open a door by walking into it, and it swings shut by
itself a few seconds later once the doorway is clear; tap a door close by to
open or shut it. Beasts and monsters cannot open doors, so a shut door keeps
them out.

Some buildings stand more than one storey high: rooms over the inn and the
pubs, a ward over the healer's, a gallery over the library, and a three-storey
mage's tower in the town and in the city. Stairs in the back corner lead up;
walk onto them to climb, step off and on again to go down. Paths never take
stairs on the way somewhere else. Upstairs the view is cut away above the
player's floor: the storeys below show as a solid block under the floorboards,
the stairwell opens onto the flight below, and only those on the same floor
are seen. From outside, the walls rise a storey at a time, with a beam and
windows on each, under a roof raised to match. A building's upper floors are
`world::Floor`s (walls, furniture and stairs over its footprint); every
entity stands on a storey (`Ent::fl`), and the floor is kept in the save.

## Houses of more than one room

Not every house is a box. Some have rooms built on behind (`Map::annex`),
so they stand in an L, a T or a step, each part under its own hipped roof:
the banker's strongroom, a sickroom and a dispensary behind the healer's,
the pub's kitchen and the library's archive in the town, a store behind
Duskhold's smithy and two bedrooms behind its inn, and in Suryagarh the
smith's store and the jyotishi's chamber of charts. A door in the wall
between leads through, a wall with a door in it splits the larger ones in
two, and every room is furnished for what it is. The whole house's roof
lifts as one when you walk in.

## World packs

A **world pack** renames and re-flavours the engine's world without
touching the code: one text file, a small subset of TOML. The game plays one
world, **The Waning North** (`web/packs/waning-north.toml`, also listed in
`web/packs/index.json`): `web/main.js` fetches it at each start, keeps the
last copy for offline play, and keeps its hero under the pack's own save key.
There is no choice of world on the title screen.

The world:

- **The Waning North** (`web/packs/waning-north.toml`): an old northern
  kingdom in its last age. Thornmere at the crossroads, the King's seat at
  Caer Ardun, the Howe-king in the burial mounds and the Witch-realm of
  Vathmor sending its orcs over the fells.

```toml
[pack]
id = "my-world"              # lowercase letters, digits and '-'
name = "My World"
subtitle = "A grim little realm"
seed = 1409                  # optional: a fixed world seed

[mon.wolf]                   # monsters by id: name, color ("#rrggbb"), hp
name = "a warg"

[item.katana]                # items by id: name, icon, plural
name = "long knife"

[vendor.guard]               # smith mage provisioner healer banker guard folk
title = "the watchman"       # barkeep librarian lord stablemaster thane:
names = ["Ned", "Tom"]       # title, names, chatter, robe
chatter = ["All quiet."]

[spell.fireball]             # spells by id: name, words
[template.warrior]           # starting templates by id: name, desc

[void.echoes]                # an isle of the Void: gate echoes glass pillars
name = "the Isle of the Choir"   # ember hollow far: name, and a people to
folk = "orc"                 # settle there (any monster id) and how many
count = 6

[text]                       # exact replacements of any shown text
"Graveyard" = "Barrow-downs"

[words]                      # then replacements inside shown text, longest first
"ankh shrine" = "waystone"
```

Text spoken in the world uses the pixel font, so accented letters are shown
without their accents there (*Annúminas* → *Annuminas*). The rules —
stats, damage, prices, the map's layout — stay the engine's; a pack changes
names, words, colours and the seed, and may settle a people on an isle of the
Void. `src/pack.rs` has the format and parser, and
`cargo run --example pack_check -- my-world.toml` checks a pack.

## The living world

The world goes on without the player (`src/sim.rs`). A calendar runs with
the day cycle, one day per six periods. Each hostile place on the map
(graveyard, orc camp, troll hills, the lair and the wilds) has a strength
from 0 to 100 that sets how many of its creatures roam and how quickly they
return. Slaying them weakens the place, and clearing it empties it; left
alone, it grows back toward the strength of the power behind it, a region
off the map that drifts stronger or weaker day by day. Crossing a threshold
posts news to the journal, and townsfolk repeat the latest as rumours. The
**Chronicle** (C, or the tab beside the map) shows the date, every region
and place, trade, who is on the roads, and the news. All of it is kept in
the save.

The roads carry the world's traffic (`src/game/travel.rs`):

- **Raids.** A place at strength 60 or more sends a warband down its road
  toward the town, up to twice a day at full strength. It stops short of the
  guards and burns the outlying farms for a minute and a half; if it lives
  through that it marches home, the place and its region grow bolder, and
  trade falls. Cut it down first and the raid is broken: the region is
  shaken, and the town speaks of the one who did it.
- **Wagons.** The towns send one another what they make, by day, along the
  roads (see **The economy**). When the wilds are restless wolves may fall on
  them: drive them off within a minute (the carter pays for the help) or the
  load is lost, and trade on the roads with it.

**The Shadow** (`src/game/shadow.rs`). A region marked `shadow = true`
darkens the land around each of its places, further as the region and the
place grow strong, and draws back as they are cleared. The walls and hedges
of the town and city keep it out, road posts and waystones thin it. In it the
ground darkens and the fog and ash thicken, trees wither (and green again when
it lifts), the creatures of the dark mend their wounds, and the player's heal
slowly. The radar shows it, and the Chronicle tells how much of the land it
holds. The ground chunks under it are drawn again wherever it moves.

A world pack sets this up:

```toml
[sim]
start = "640-03-01"          # year-month-day; months are 30 days
era = "W.Y."
months = ["Frostmonth", …]   # all twelve

[region.vathmor]             # any id: name, strength, drift, min, rise, fall, shadow
name = "the Witch-realm of Vathmor"
strength = 62
drift = 4                    # tenths of a point a day
shadow = true                # its places cast the Shadow
rise = "{name} gathers its strength."

[site.orcs]                  # graveyard orcs hills lair wilds: name, region,
region = "vathmor"           # strength, base, regrow, rise, fall, and for raids
rise = "More orcs have come to {name}."   # raid, hit, broken ({town} too)
```

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --lib
cp target/wasm32-unknown-unknown/release/brodilka.wasm web/
python3 -m http.server -d web   # open http://localhost:8000
```

`cargo test` runs world, combat, magic and save tests natively, and CI runs
`tools/smoke.mjs` against the built `.wasm` in Node before deploying.
`cargo run --example dump -- /tmp/dump` dumps draw commands for inspection.
`cargo run --release --example props_sheet -- /tmp/props.rgba` bakes the prop
atlas alone and writes it as raw RGBA (it prints the width and height).
To see the world without a wasm build, `cargo run --release --example shot --
/tmp/shot "town - - 1" "peak 70 185 1 0 1.3"` dumps views (name, x, y, zoom,
floor, days; `SHOT_WEATHER=clear` and more in the example's source) and
`python3 tools/view.py /tmp/shot town peak` replays them through `web/main.js`
in headless Chrome with Playwright, writing `town.png` and `peak.png` there.
`cargo run --release --example minimap -- /tmp/mini.rgba` writes the whole
map's minimap colours (240 x 760 RGBA), for finding places to look at.

Pushes to `main` are built and deployed to GitHub Pages by
`.github/workflows/pages.yml`.

### Running cool

What keeps a frame cheap, to be minded when adding to the game:

- Those more than 30 tiles from the player, with no quarrel, have their time
  in tenths of a second, by turns (`FAR`, `FAR_BEAT` in `src/game.rs`): no
  one sees them, and they are most of the world's folk. The other realms
  stand still.
- Ask where someone is before anything else about them: most are nowhere
  near.
- A land's sheets of pictures are baked a few a frame (`bake::china::Sheet`),
  never all at once.
- A creature or a townsman gives up looking for a way sooner than the player
  does (`FOLK_MOST`).
- On a phone a change of canvas, a copied pixel and a gradient made afresh are
  dear. The circle of transparency copies only what is under it, once for a
  whole run of things in front (`render/see.rs`); soft lights and smoke come
  from one sheet of ready-made rounds (`soft` in `web/main.js`); the layer of
  words is touched only when they change.
- `cargo run --release --example perf` says what a frame costs, and which
  were the slowest; `PERF_AT=x,y` starts it elsewhere.
