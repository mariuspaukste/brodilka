# How the portraits are made

The great portraits (Empress Sujavani Lilavati, Kamakshi, Ozmar Vanth, Bettany
Fathom, Bellwether Moss) are painted by code, in `src/bake/portraits.rs`. No
picture files. This is how Sujavani came about, and how to make the next one.

    tools/portraits/look.sh sujavani kamakshi     # paints them side by side

It takes a few seconds: nothing of the game is compiled. Change, look, change.

## The painter

A portrait is 150 by 186 pixels, but it is painted three times as large, and
softly, like oils. Only at the very end is it taken down to pixels.

| Stroke | What for |
| --- | --- |
| `fill`, `on` | a shape; `on` keeps what is painted next inside it |
| `soft` | an oval that fades out: nearly all light and shade |
| `smudge` | the same along a line: the side of a nose, a fold over an eye |
| `stroke` | a hard line, thick and thin: lashes, hair, a hem |
| `bead`, `gold`, `pearl`, `chain` | round things, lit from the upper left |
| `about` | what follows is a little larger or smaller, about a point |
| `push` | the wet paint is moved: a jaw narrower, an eye wider |
| `finish(colours, grain, block)` | down to pixels, in a palette of its own |

`finish(120, 4.0, 1)` suits a face: with 40 colours the lips turn to skin.

## What happened, in order

1. **A face drawn from the front came out a doll.** Large eyes, black
   lines round them, a stripe for a nose. Different clothes did not help.
2. **Different pictures helped more than different clothes**: from the side, on
   a throne, a flat poster, far off on an elephant. (Four are kept: `profile`,
   `throne`, `poster`, `elephant`.)
3. **Then a face with real proportions.** Lay a grid over a good reference and
   write down where things are: corners of the eyes, wings of the nose, the line
   between the lips, where the jaw turns. The head is a little turned and a
   little tilted, and the two eyes are NOT the same.
4. **Light, not lines.** Nose, cheeks and eyelids are `soft` and `smudge` only.
   The one hard line in a face is the lash line, and the one between the lips.
5. **Then she was made somebody else** with a `Made`: skin, eyes, brows, lips,
   clothes, and a list of `push`es.
6. Six people at a time, side by side, with numbers; and then "the face of that
   one, the eyes and the clothes of this one".

## What pleases here

- Warm, natural faces; hardly any paint on them; thick brows, nearly straight.
- A real smile, shut or with teeth. Eyes half a shade narrower than one thinks.
- Hair dark and heavy, parted to one side; flowers, one thin chain.
- Real colour in the clothes, a quiet place behind them.

And what does not:

- A pinched chin, a tiny nose, brows high up on the forehead. **Push little, and
  push everything at once**: under 6% on the jaw, under 25% on the nose or eyes.
- The whites of the eyes white (they are the colour of old paper).
- A lit nose drawn as a stripe; hard lines from nose to mouth.

## Making somebody new

Copy a `Made`, change it, and give it a name in `portrait()` and `PORTRAITS`:

- `back`: 25 a wall in the sun and a mango tree, 26 gold rays, 27 lamps by night
- `skin`: `FAIR`, `LIGHT`, `GOLDEN`, `WARM`, `DEEP`, or six colours of one's own,
  from the deepest shadow to the light, and then the blush
- `iris`; `lips`: `ROSE` or `PLUM` (plum on dark skin); `teeth`
- `brow`: 0 straight, 1 an arch, 2 up at the ends; `thick`
- `veil`: dark, light, hem, or `None`; `sari`: dark, light, hem, blouse
- `head`: 0 nothing, 1 jasmine, 2 marigolds, 3 a crown; `ring`; `grey` hair
- `flip`: she looks the other way
- `push`: `(x, y, reach, right, down, wider, taller)`, on the painting before it
  is flipped. Useful places: the chin (66, 116), the cheeks (47, 90) and
  (91, 94), the nose (64, 88), the eyes (52, 71) and (84, 76.6), the mouth
  (65, 106)

## Somebody who is not like her

A `Made` always has the Empress's bones, however it is pushed: put three side by
side and they are sisters. For anybody else there is `Look`, and `of_velaquara()`,
which build a face from nothing: its outline, how the eyes are cut, the length and
the bend of the nose, the mouth, years, weariness, freckles, hair, a beard. All of
it is numbers, so three faces for one person cost little; paint them, number them,
and let somebody choose.

- **Change the bones first**: `shape`, `nose` and `eye` make somebody else; skin and
  hair only make a cousin.
- Eyes: how far apart (10.4 to 13), half as wide, how open (2 to 3.5), `+` for down
  at the far end, and how much lid is seen (tired, or old: over 3).
- `turn` is which way the nose goes; 5 to 8 is enough, and the ear and what is worn
  in it are on the other side.
- A woman wants some `lash`, a brow under 3 thick, and lips over 2.
- What tells people apart at the size of a phone is on their heads: a cap, a comb and
  lace, goggles, spectacles, a feather, straw. Give each one such thing
  (`worn_by_the_five()`), and keep a secret out of the picture.
- `trade` is their clothes and what is behind them; a new one is a few strokes in
  `clothes()` and a `behind_...()`.

To show one: a window's `plate` of `"portrait:<name>"`, or in a quest
`picture "portrait:<name>"`. To give one to somebody who speaks in quests: `$portrait
<name>` at the end of their `folk` line, or *Their portrait* in the studio.

A man, a child or an old face with other bones wants its own outline and its own
measurements: begin at step 3. Vanth, Fathom and Moss are painted by hand like
that, each in a function of its own.

**Real people.** A photograph may be measured for proportions. But nobody's
likeness goes into the game, or into this repository, unless they have said yes;
and photographs never go in at all. If somebody would be recognised, push on.

## Smaller pictures

- **Plates** (`src/bake/plates/`, 176 by 104) are for books and quests: flat
  shapes, one light, one thing happening. Look at them large, and then at the
  size of a phone.
- **Things that stand about** (`src/bake/isles.rs` and its like) are built of
  balls, rods and boxes, lit once, and baked. No more than three colours to a
  thing, and one bright spot.

## More people, ready to be used

Made for Sujavani, and not chosen. Each is a whole `Made`.

**Round in the face, laughing, marigolds**

```rust
Made { back: 25, skin: WARM, iris: 0x5c3418, lips: ROSE, brow: 1, thick: 1.0, teeth: true, veil: None, sari: [0x0c4c50, 0x3cac98, 0xf0b850, 0xd0905c], head: 2, ring: false, grey: false, flip: false,
    push: &[(66.0, 110.0, 40.0, 0.0, -3.0, 1.06, 0.95), (48.0, 96.0, 24.0, -2.4, 1.0, 1.0, 1.0), (92.0, 98.0, 26.0, 3.0, 1.0, 1.0, 1.0), (64.0, 88.0, 17.0, 0.0, -2.2, 0.76, 0.84), (52.0, 71.0, 13.0, 0.0, 0.0, 1.12, 1.22), (84.0, 76.6, 15.0, 0.0, 0.0, 1.1, 1.22), (65.0, 107.0, 20.0, 0.0, 0.0, 0.9, 1.06)] }
```

**Long and quiet, a straight nose, an ivory veil**

```rust
Made { back: 25, skin: FAIR, iris: 0x7c5428, lips: ROSE, brow: 0, thick: 0.86, teeth: false, veil: Some([0xb8a48c, 0xfffaf0, 0xe0a840]), sari: [0xb8a48c, 0xfffaf0, 0xe0a840, 0x7c2c3c], head: 0, ring: false, grey: false, flip: true,
    push: &[(68.0, 118.0, 34.0, 0.0, 4.4, 0.92, 1.03), (66.0, 92.0, 44.0, 0.0, 2.0, 0.95, 1.06), (64.0, 88.0, 17.0, 0.0, 1.0, 0.7, 1.04), (50.0, 70.6, 13.0, -0.8, 0.0, 1.14, 1.0), (86.0, 77.0, 14.0, 0.8, 0.4, 1.14, 1.0), (65.0, 106.0, 14.0, 0.0, 0.4, 0.88, 1.12)] }
```

**Cheekbones, eyes that go up at the ends, jasmine, by night**

```rust
Made { back: 27, skin: WARM, iris: 0x8c5c28, lips: PLUM, brow: 2, thick: 0.95, teeth: false, veil: None, sari: [0x7c1440, 0xe84c78, 0xf4c458, 0x5c1c4c], head: 1, ring: true, grey: false, flip: true,
    push: &[(45.0, 86.0, 18.0, -1.6, -1.0, 1.0, 1.0), (93.0, 88.0, 20.0, 2.0, -1.0, 1.0, 1.0), (66.0, 116.0, 32.0, 0.0, 1.0, 0.93, 1.0), (44.6, 69.6, 11.0, -0.6, -2.0, 1.0, 1.0), (93.0, 77.6, 12.0, 0.8, -2.6, 1.0, 1.0), (52.0, 71.0, 12.0, 0.0, 0.0, 1.04, 1.18), (84.0, 76.0, 13.0, 0.0, 0.0, 1.04, 1.18), (64.0, 89.0, 16.0, 0.0, -0.6, 0.82, 0.94), (65.0, 106.0, 15.0, 0.0, 0.0, 0.96, 1.2)] }
```

**Darker, a broad smile, a ring in her nose, an orange veil**

```rust
Made { back: 25, skin: DEEP, iris: 0x4c2814, lips: PLUM, brow: 1, thick: 1.1, teeth: true, veil: Some([0xb04c0c, 0xfcac3c, 0xc42c4c]), sari: [0xb04c0c, 0xfcac3c, 0xc42c4c, 0x8c2440], head: 0, ring: true, grey: false, flip: true,
    push: &[(65.0, 106.0, 18.0, 0.0, 0.0, 1.1, 1.04), (64.0, 90.0, 15.0, 0.0, -0.8, 1.0, 0.86), (66.0, 116.0, 30.0, 0.0, -1.0, 0.97, 0.98), (52.0, 71.0, 13.0, 0.0, 0.0, 1.12, 1.16), (84.0, 76.6, 14.0, 0.0, 0.0, 1.12, 1.16), (90.0, 96.0, 22.0, 1.8, -1.0, 1.0, 1.0)] }
```

**Crowned, darker, and thinking**

```rust
Made { back: 26, skin: DEEP, iris: 0x7c4c20, lips: ROSE, brow: 2, thick: 1.0, teeth: false, veil: None, sari: [0x3c1454, 0xa054b8, 0xf4c458, 0x5c2c14], head: 3, ring: false, grey: false, flip: true,
    push: &[(67.0, 116.0, 34.0, 0.0, 2.6, 0.95, 1.02), (49.0, 101.0, 9.0, 0.6, 2.0, 1.0, 1.0), (81.0, 103.6, 9.0, -0.6, 2.0, 1.0, 1.0), (65.0, 106.4, 14.0, 0.0, 0.0, 0.9, 1.26), (64.0, 88.0, 17.0, 0.0, 0.0, 0.84, 1.0), (52.0, 71.0, 13.0, 0.0, 0.0, 1.14, 1.12), (84.0, 76.6, 14.0, 0.0, 0.0, 1.14, 1.12)] }
```

## Elves

`src/bake/portraits_elves.rs`: the same `Look`, but painted by `face()`, for elves are to
be beautiful. What makes them so, learnt by getting it wrong first:

- No lines and no weariness: light is laid on softly, and nothing dark goes under the eyes.
- Large almond eyes that turn up at the end; the iris a little hidden by the lid (a whole
  circle stares), dark above and lit from below, with two lights in it.
- One tapering stroke for a brow, and that at rest; high ones look surprised.
- A small nose, that is nearly all light; full lips, shut, and turned up a very little.
- An oval, with a round chin. Slim ears, close to the head: big ones make a goblin.
- Hair is most of it: `strands()` draws it lock by lock between two edges, with the light
  across all of them at the one place. The top of the head is round, the hairline low.

## Kanakpur

`src/bake/portraits_kanakpur.rs`: people, painted with the elves' soft light (`elves::face()`)
and with round ears. `years()` is laid on afterwards, by `age`: laughter first (beside the
mouth, at the ends of the eyes), and the brow only over 0.6. An old face keeps bright eyes.
What tells them apart: how the jasmine is worn, the gold, the turban; and the place behind.

## The alchemists

`src/bake/portraits_alchemy.rs`: eight, from as many lands, painted as in Kanakpur. One
thing on the head for each (a jade pin, a comb and one eyebrow, a cap, hair that has been
blown up, cinnamon, a tower of curls, a turban, a tied cloth), and one thing at the back
that is only theirs. They are shown in the shop, and not in quests alone: anybody whose
talk window is a `tale` one can be, by `portrait_of()` in `src/ui.rs`.

Two more in the same file are of *Good for Everything*: Amabel Fairweather (a dead man's
hat, sat upon, with a bottle in its band; his coat) and Tobit Crouch (a knitted cap with a
hole in it, a grey beard, the barrel). A hat has to end below y = -58, or its crown is cut off
by the top of the picture and it reads as a cap.
