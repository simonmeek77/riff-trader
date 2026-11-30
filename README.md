# Riff Trader

A call-and-response jamming partner for guitar. A click track counts you in, you play a phrase
(1, 2 or 4 bars), and the app plays back a twisted version of it in the next phrase: displaced
off the beat, backwards, upside down, sequenced up the scale, regrouped in threes, side-slipped
outside the key, and so on. Then it's your turn again, round and round.

Everything is in one file, `index.html`. No build step, no server code, no data leaves the device.

## Freeform, sessions and songs

The bar at the top picks how you're jamming:

- **Freeform:** just play. Settings stay as you leave them; nothing about the jam is kept.
- **Session:** a named set of jam settings (tempo, time, bars, style, knobs, swing, sound),
  saved as you change them. Pick one from the list, rename it in place, or make a new one,
  which starts from your current settings. Mic, sensitivity and mic delay belong to the
  device, so they aren't part of a session.
- **Song:** a session that also learns its riffs.
  - A phrase you play once is a *new idea*. Play it again on a later turn (in the same time
    signature and length) and it becomes one of the song's riffs: Riff A, B, C… (rename them).
  - After that, when you play it, it's recognised, and small listening mistakes are corrected
    against it: a note a 16th off, an octave slip, a note a semitone off, or one note it missed.
    Deliberate changes (more than one note different) are left as you played them.
  - Each riff keeps the notes you play in at least half of its plays, so it settles over time.
  - The song's key is set from its riffs, and the reply can bring the riffs back
    ("Ended with Riff B"), from the first round of every jam.
  - The Song riffs panel lists them, with how often each was played; remove any you don't want.

Everything is kept in this browser. **Export** saves sessions and songs to a file and
**Import** loads one, to move them between phone and PC.

## Tempo, time and phrase length

The strip under the phrase roll sets them, and you can change them while you play:
the change waits for your next turn and gives you a bar of count-in at the new setting.

- **Tempo:** 40–240 BPM. Type it, tap − or + (hold to keep going), or Tap it in.
  It counts quarter notes, or dotted quarters in 6/8, 9/8 and 12/8.
- **Time:** 2/4, 3/4, 4/4, 5/4, 5/8 (counted 3+2), 6/8, 7/8 (counted 2+2+3), 9/8, 12/8.
  The click is on the beats; 8th-note meters add a quiet 8th pulse.
- **Form:** a round is a pair, your bars then the reply's bars, and a form is a list of pairs
  that repeats. The strip on the stage shows the form and lights the round you're in.
  - *Even trades* (you and the reply take the same number of bars), *Call, short answer*
    (the reply takes half), *Short call, long answer* (the reply takes double): set the
    length with **Bars** (1, 2, 4 or 8).
  - *Trading 4s, 2s, 1s* (as in jazz), *Build up: 1, 2, 4 bars*, *From the song's riffs*
    (one round per riff, as long as the riff), *Random* (a new pattern each time you start),
    and *Your own* (add, change and remove the pairs).
  - A shorter answer plays the busiest bars of its reply; a longer one plays more takes on
    your phrase.
- **Beat:** *Click all the time*, *Count-in, then silence* (the click only counts you in, and
  again after a change), or *Drum kit (808)*: synthesised kick, snare, clap, hats and ride,
  with a pattern for the time signature and style and a short snare fill into your turn.
  The Beat knob sets its volume.
- **My beat:** tap your own. **Make a beat** opens four pads (Kick, Snare, Hi-hat, Open hat;
  keys 1–4 or Z X C V on a computer). Press Record: a bar of clicks, then the loop goes round
  with a quiet click and each tap is snapped to the nearest 8th or 16th (your choice).
  *Layer each time round* keeps adding until you press **Use this beat**; *One pass, then loop*
  records once and plays it back. 1 or 2 bars long. Tap a square on the grid to add or remove
  a hit; **Undo last pass** takes back one time round. The beat is kept with the session or
  song, for its time signature (in another one, the drum kit plays instead).

## Your instrument and the reply's sound

- **You're playing** (Setup): Guitar, Bass, Keys (single notes), Voice or horn, Anything.
  It sets the pitch range it listens for and keeps the reply in your instrument's range.
  Bass listening is a first version: some short low notes can be missed.
- **Reply plays** (rack): *Single notes* or *Chords*. Chords go on the longer and
  on-the-beat notes, voiced by style: stacked 4ths for Jazz, thirds for Blues, triads
  otherwise; under the melody, or over it when it's low.
- **Expression** knobs (rack), on the reply only:
  - **Bend:** slides up into some notes, bends some long notes up to the next scale note,
    and adds vibrato on long notes. More Bend, more of them.
  - **Wah:** a wah that opens over each note.
  - **Tremolo:** volume pulsing in time, one pulse per 8th note.

## Playing live: timing, leading and the play view

- **Play view:** pressing Start fills the screen with the turn display, the form strip and the
  phrase roll, with Stop at the bottom. On a landscape phone your bars and the reply sit side by
  side; on a portrait phone your lane is on top and the reply's underneath. **Controls** goes
  back to the full page without stopping.
- **Answer on time** (Setup, on by default): the mic and the listening take a moment, so the
  reply is decided just before your turn ends. The last few notes it couldn't hear yet are
  guessed from a song riff or one of your recent phrases that started the same way (or, in a
  phrase of 2 bars or more, the bar before). Once it has heard everything it checks the guess
  ("2 of 2 right") and keeps what you really played. With it off, it waits until it has heard
  everything, and the start of the reply can be late.
- **Check mic delay from the count-in** (Setup, on by default): without headphones the mic hears
  the count-in click, so it sets the mic delay from that. With headphones, or if you play over
  the count-in, it leaves the delay alone.
- **Lead** knob: how often the reply starts an idea of its own instead of answering, a short
  motif stated, sequenced and rounded off, which it develops in later rounds ("Developed my
  idea from round 2: turned upside down"). If you're quiet, it always leads.
- **Who starts:** You, or the app, which then opens with an idea of its own for you to answer.
- **Beat** is now three buttons (Click, Count-in only, Drums), and the K S H lights by the beat
  lights flash with the drum kit. The version number is in the top corner.

Later idea: a foot pedal (for example a Bluetooth page-turner) to say "my turn" and
"your turn" instead of fixed bar counts.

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

## The installed app (Windows and Android)

`app/` wraps the same web app in [Tauri 2](https://tauri.app), so it installs and runs offline on
a Windows laptop and an Android phone or tablet. `app/scripts/build-web.mjs` copies `index.html`
into `app/dist` and swaps the Google Fonts link for bundled fonts (`@fontsource`); the web
version on GitHub Pages carries on as it is. Nothing in `app/dist`, `node_modules` or build
output is kept in Git.

Build it (from `app/`):

```powershell
npm install
npx tauri build                       # Windows installer: src-tauri\target\release\bundle\nsis\
npx tauri android build --apk         # Android: src-tauri\gen\android\app\build\outputs\apk\
```

Android needs the Android SDK and NDK (`ANDROID_HOME`, `NDK_HOME`) and Rust's Android targets
(`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`).
**Android signing:** release builds are signed with a key kept outside the project, in
`%USERPROFILE%\.android\riff-trader\` (`riff-trader-release.jks` plus `keystore.properties`,
which holds its location, alias and password). `app/build.gradle.kts` reads it from there; if
it's missing, the release APK comes out unsigned. Every update must be signed with this same
key, so keep both files backed up somewhere safe; never put them in Git.

The app icon is drawn in `app/icon.svg`; `npx tauri icon icon.svg` makes every size from it.

The Windows installer isn't code-signed yet, so Windows shows "Windows protected your PC" the
first time: More info, then Run anyway.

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
