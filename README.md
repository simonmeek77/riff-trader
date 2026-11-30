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
3. **The reply.** It picks one to three transformations, more when "How far it wanders" is high,
   applies them, keeps the result in key (unless it chose to go outside), and plays it with a
   plucked-string, electric-piano, vibes or synth sound. Now and then it mixes your opening with
   the ending of its own last reply, so ideas carry between rounds.

The "What the reply did" panel names the moves it made each round.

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
