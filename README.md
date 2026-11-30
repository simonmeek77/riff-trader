# Riff Trader

A call-and-response jamming partner for guitar. A click track counts you in, you play a phrase
(1, 2 or 4 bars), and the app plays back a twisted version of it in the next phrase: displaced
off the beat, backwards, upside down, sequenced up the scale, regrouped in threes, side-slipped
outside the key, and so on. Then it's your turn again, round and round.

Everything is in one file, `index.html`. No build step, no server code, no data leaves the device.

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
