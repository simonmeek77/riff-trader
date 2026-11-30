# Riff Trader

A call-and-response jamming partner for guitar. A click track counts you in, you play a phrase
(1, 2 or 4 bars), and the app plays back a twisted version of it in the next phrase: displaced
off the beat, backwards, upside down, sequenced up the scale, regrouped in threes, side-slipped
outside the key, and so on. Then it's your turn again, round and round.

Everything is in one file, `index.html`. No build step, no server code, no data leaves the device.

## Tempo, time and phrase length

The strip under the phrase roll sets them, and you can change them while you play:
the change waits for your next turn and gives you a bar of count-in at the new setting.

- **Tempo:** 40–240 BPM. Type it, tap − or + (hold to keep going), or Tap it in.
  It counts quarter notes, or dotted quarters in 6/8, 9/8 and 12/8.
- **Time:** 2/4, 3/4, 4/4, 5/4, 5/8 (counted 3+2), 6/8, 7/8 (counted 2+2+3), 9/8, 12/8.
  The click is on the beats; 8th-note meters add a quiet 8th pulse.
- **Bars each:** 1, 2, 4 or 8 bars per phrase.

## How it works

1. **Listening.** The mic signal is recorded on the audio clock. When your turn ends, the app finds
   note starts (loudness and pick-attack jumps), reads each note's pitch (YIN pitch detection) and
   snaps it to the 16th-note grid.
2. **Key sense.** It guesses a key (minor or major flavour) from the notes you played.
3. **The reply.** Your phrase is split into its rhythm (where the notes land and how long they
   last) and its notes (the pitches in order). Each is changed separately, then the notes are put
   back on the rhythm. Two knobs set how far each one strays:
   - **Rhythm**, from Mirror to Free. At Mirror it copies your rhythm exactly. Turning it up adds
     small edits (a long note split in two, a hit left out), then displacements (a 16th, an 8th,
     a beat late, starting from a different hit, played backwards), then bigger changes (double
     or half time, regrouped in threes, a new rhythm just as busy).
   - **Notes**, from Mirror to Free. At Mirror it keeps your notes. Turning it up moves them up
     an octave or a scale step, then reverses, inverts, rotates or sequences them, then writes a
     new melody in your key or goes outside it.
   Near Mirror, most replies stay exact and only some get a small edit. Your own notes, blue
   notes included, are never "corrected" to the key; only notes the reply invents are kept in key.
   It plays with a plucked-string, electric-piano, vibes or synth sound.

4. **Swing.** The Swing knob runs from Straight to Hard, shown as the share of each pair the first
   note takes (50% straight, about 66% triplet swing, 75% dotted). Choose whether it swings
   8ths or 16ths. With swing on, the click adds quiet ticks on the swung offbeats. Your playing is
   read on the swung grid, so swung notes land on the right 16th, and the reply plays swung.
   "Your feel" shows how swung your own offbeats were. **Follow me** sets the knob from that
   each phrase, so the reply settles into your groove.

5. **Style.** Preset buttons at the top of the rack: Open, Jazz, Blues, Funk. A style sets the
   swing and the reply sound (you can still change them), the note palette, and which moves the
   reply leans on:
   - **Jazz:** swung 8ths, vibes; enclosures (circle a target note from above and below, then
     land on it), anticipations, sequences, chromatic notes.
   - **Blues:** shuffle, blues scale (with the flat 5); a three-line form across rounds: an
     answer, the same line again up a fourth (the IV chord), then an answer that comes home to
     the root.
   - **Funk:** light 16th swing, electric piano, short notes; ghost notes before your hits,
     hitting the one every bar, small changes.
   - Any style can also lock the reply to a **son clave** (3-2 or 2-3; 3+3+2 in other meters) or
     play a **tihai** (a fragment three times, landing on the one) when Rhythm is turned up.
6. **Memory.** The reply remembers the jam: your phrases, its own replies, the best short
   fragments of each, and which moves it used. Now and then it brings an earlier riff back:
   opening or ending with it (as it was, or moved to fit), or building a reply on its rhythm.
   The Memory knob sets how often. It also steers away from repeating itself: moves used last
   round are much less likely, a fragment comes back at most twice and not within three rounds,
   and a reply identical to one of the last four is thrown out and redone. Recalled notes have a
   white outline in the phrase roll.

The "What the reply did" panel names the rhythm moves and the note moves it made each round.

## Running it

**On the PC:** open `index.html` in Chrome or Edge and allow the microphone. Use "Demo riffs" to
hear it trade without a guitar.

**On a phone:** browsers only allow the microphone on `https://` pages (or `localhost`), so the file
needs to be hosted somewhere with https, such as GitHub Pages. Then open the link and use
"Add to Home screen" to get it like an app.

## Tips

- Headphones, or the phone a little away from the amp, stop the reply being heard as you.
- Press **Measure** next to Mic delay once per setup (phone, interface, Bluetooth all differ):
  hit muted strings on the 8 clicks and it sets the delay so your notes land on the right beat.
- If "You played" misses notes, raise sensitivity; if it hears notes you didn't play, lower it.
- Single notes track best. Chords give one pitch (roughly the strongest note).
- Space bar starts and stops on a PC.
