# Riff Trader

A call-and-response jamming partner for guitar. A click track counts you in, you play a phrase
(1, 2 or 4 bars), and the app plays back a twisted version of it in the next phrase: displaced
off the beat, backwards, upside down, sequenced up the scale, regrouped in threes, side-slipped
outside the key, and so on. Then it's your turn again, round and round.

Everything is in one file, `index.html`. No build step, no server code, no data leaves the device.

## The screen: tabs, no scrolling

The page never scrolls. Under the title are six tabs, and Start (with Rec and the input level) stays
pinned at the bottom whichever is open:

- **Jam:** the turn display, the form strip and the phrase roll, with tempo, time, form, bars and beat
  underneath.
- **Reply:** the rack. On a wide screen it's all on one screen; on a phone it has three sub-tabs:
  *Character* (style, what the reply plays, Rhythm, Notes, Swing), *Levels & expression* (Memory, Lead,
  Beat, Reply, Bend, Wah, Tremolo) and *Musicianship* (the three pedals).
- **Loops:** the looper and the loop bank (see *The looper* below).
- **Songs:** Freeform, sessions and songs, Export and Import, the song's loops and its riffs. The chip by the title
  says which one you're in (tap it to come here).
- **Heard:** what you played, the key and chords, your feel, and what the reply did.
- **Setup:** sub-tabs for *Instrument*, *Audio*, *Listening*, *Record*, *MIDI* and *Pedals*.

The tab (and each sub-tab) you were on is remembered on the device. If a screen is too small for a tab
(a very small phone, or a phone on its side), that tab scrolls on its own; the rest of the screen stays put.

## Two looks: as before, or Loud

*Setup → Instrument → Look* switches between the look as before and **Loud**, David Carson's poster
redesign ("Reply, same map, louder"). Every control stays where it was and does the same thing; only the
styling changes. In Loud:

- The giant cropped **RIFF** masthead, the open tab as a skewed cream block, and a torn yellow **Start**
  poster pinned at the bottom.
- Impact and Arial Black for what you act on, Georgia italic for names, Courier for notes and readouts.
  Values that matter mid-gig (the Reply level, Rhythm's word, Zappa's BYPASSED) are set big; things that
  are off are crossed out rather than greyed.
- One hero per tab: the turn on Jam (READY, YOUR TURN; on the reply's turn the whole stage floods teal and
  the type goes black), a ring counting the bars on Loops, the song's name on Songs (each riff's plays as
  tally marks), the key on Heard, and the chosen instrument, the sensitivity number and a big input meter
  on Setup.
- Pop-ups (Skills, Make a beat, Sound banks, the loop bank's dialog) are a sheet of paper over the dimmed
  screen, with the title crashing through its top edge.

It starts off. The choice belongs to the device (like the tab you were on), not to a session or song.
Impact, Arial Black, Georgia and Courier New come with Windows; on Android, where they're missing, Anton and
Archivo Black stand in (bundled in the installed app, from Google Fonts on the web).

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
**Import** loads one, to move them between phone and PC. The loops your songs use go in the file
too (their audio included), so a song arrives with its loops.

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
- **Input device, Input channel, Output device** (Setup): pick the mic or audio interface
  (a USB mic, a Focusrite Scarlett…), and on an interface *Input 1* or *Input 2* on its own,
  at full level (*Both* mixes them, at half level each). Choosing an input opens it, so
  the level meter by Start shows it working. Output sends the reply and the click to the
  chosen speakers or headphones; it's hidden where the system can't choose (some Android
  versions). The choices belong to this device, not to a session or song. A saved device
  that isn't plugged in stays listed and the default is used until it's back; it's found
  again by name if its id changes.
- **Reply plays** (rack): *Mono*, *Poly*, *Chords* or *Mix*. Mono is single notes.
  Poly plays two notes at once on most notes (double stops: 3rds and 6ths, 4ths for
  Jazz, thirds for Blues, 4ths and 5ths for Funk). Chords go on the longer and
  on-the-beat notes, voiced by style: stacked 4ths for Jazz, triads otherwise. Mix
  changes texture a beat at a time: single-note runs, double stops, and chords on the
  strong notes. Harmony sits under the melody, or over it when it's low.
- **Talk over** (rack, off by default): the app also listens during its own reply. However
  much of it you play over, it plays over your next turn about as much: a quieter run from
  its last phrase, coming in on a beat. The "Ideas" row says how much each way. Its own
  talk-over notes are left out of what it hears from you, and notes that line up with its
  reply are left out of what you played over it, but it works best with headphones. Mic
  only (not Demo riffs).
- **Expression** knobs (rack), on the reply only:
  - **Bend:** slides up into some notes, bends some long notes up to the next scale note,
    and adds vibrato on long notes. More Bend, more of them.
  - **Wah:** a wah that opens over each note.
  - **Tremolo:** volume pulsing in time, one pulse per 8th note.

## Skills

**Add skills** (rack, by Talk over) opens a panel of habits from improvisation teaching.
Each makes the reply more considered, and you can switch on as many as you like. They run
after the reply is composed, so they work with every style and knob setting. The *Skills*
row under the stage says what each one did. They're saved with a session.

- **Question and answer:** if your phrase ends away from the root (a question), the reply
  comes home to the root on a beat. If you ended on the root, it ends open (the 2nd, 5th or
  6th): a question back to you.
- **Pick up your last idea:** opens with the rhythm and shape of your last two or three
  notes, moved a step or a third, then carries on, as players do when trading fours.
- **Land on chord tones:** notes on the beats move to the nearest root, 3rd or 5th of the
  key; the notes between stay free. Deliberate colour notes (blue notes, outside notes)
  are left alone.
- **Approach notes:** up to two strong notes with room before them get a half step from
  below, or an enclosure (scale step above, half step below, land).
- **Leave space:** if you played more than about one and a half notes a beat, it keeps
  about two thirds of its notes (the ones on the beats, the long ones, and the last one)
  and starts after an 8th rest. If you played very little, it fills a gap or two.
- **Shape the line:** folds leaps bigger than a 6th back by an octave, follows a big leap
  with a step the other way, and if the high point is at the very start or end, puts one
  about two thirds through.
- **Build and release:** a four-round arc: low and quiet, a little more, higher, then the
  peak (busier, an octave up if it was low, louder), then back to the start.

The Blues IV line (the second line of the AAB form) is a deliberate repeat, so skills
leave it alone.

Where the ideas come from: motivic development and antecedent/consequent phrasing;
targeting chord tones on the strong beats, approach notes and enclosures (bebop teaching);
using rests as part of the phrase; melodic contour and "gap-fill" after a leap; and how
improvising systems trade fours, such as GenJam, which works from the player's last four
bars rather than parroting them back.

## The reply chain: Musicianship → Zappa → Kraftwerk

The Musicianship section of the rack is drawn as three pedals wired in a row, from *In* to
*Out*, because that's the order the reply goes through them: **1 Musicianship** (the Theory
knob and Add skills) decides how much it knows, **2 Zappa** (a stomp switch) breaks the rules
it knows, and **3 Kraftwerk** (the Machine knob) puts the result on the sequencer. A pedal's
light is on when it's changing the reply; Zappa and Kraftwerk dim when bypassed (Zappa off,
Kraftwerk at 0). The line under the pedals says what the chain is doing. Turn all three and the
stages build on each other: a Zappa quintuplet, snapped back onto the grid by Kraftwerk and
looped as an 8-step pattern, is something none of them makes alone.

## Musicianship and Zappa mode

The **Theory** knob (rack, Musicianship) sets how trained the reply is and how much theory
informs it. It works like the path from playing by ear to mastery: a self-taught player works
from shapes they know, a schooled one from the scale and chord tones, and a master has more
to draw on and uses it more freely.

- **By ear** (0–19): it keeps to the notes it heard you play. Each skill you've switched on
  fires only a quarter to a half of the time.
- **Self-taught** (20–44): it stays mostly in the pentatonic box. Skills fire more often than not.
- **Schooled** (45–69, the default 50): the full scale, and the skills you've switched on every time.
  This is how it behaved before the knob existed.
- **Pro** (70–89) and **Master** (90–100): on top of your skills, theory of its own, more often
  the higher it goes (at most two a reply): *voice leading* (the reply starts a step from your
  last note, in the octave nearest you), a *suspension* (a long note on the beat held a step
  above and resolved down), and *ending on the 3rd* (only when Question and answer is off,
  because that skill wants the root).

**Zappa mode** (the second pedal's stomp switch) turns the skills on their head: learn the rules, then break them
on purpose. Each reply it takes one or two of your skills (all of them if none are on) and
does the opposite:

- Question and answer → answers a question with a tritone, or stops mid-sentence when you came home.
- Pick up your last idea → your last notes upside down, squeezed into one beat.
- Land on chord tones → tensions on the beats instead (#4, 7th, 9th).
- Approach notes → comes at the beat notes from a tritone away.
- Leave space → three long notes when you're busy; a beat of six notes when you leave space.
- Shape the line → every other note an octave away: wide and angular.
- Build and release → no arc, just sudden changes of subject (an octave up, or low and quiet).

Most replies also get one of: a **quintuplet** (five in the space of a beat) or **septuplet**
(seven across two beats); **xenochrony**, after Zappa's studio technique of laying a solo from
one recording over another, here one of your phrases from a few rounds back laid in at 3
against 2 or 2 against 3; or the **Lydian #4** (in minor keys, the Dorian raised 6th).

The Theory knob decides how masterful it is. From Schooled up it sometimes breaks every rule
and then lands exactly home on the beat, more often the higher it's set. Below Self-taught
it's just wrong notes, which shows why the theory matters. Tuplet notes keep their exact
off-grid timing.

## Kraftwerk

The **Kraftwerk** pedal's Machine knob (rack, the third pedal, off by default) brings the sequenced computer back
into the mix. It's the very last stage, after the style, skills, Zappa mode, chords and
expression, and it reshapes the phrasing toward the step sequencers and early electronic
instruments of the 1970s: Kraftwerk worked with custom sequencers that quantised pitch, with
synths like the Minimoog, and later with a Texas Instruments talking language translator, and
built their music on repetition and machine regularity. The higher it's set, the more of
this it does:

- **Tight** (from 1): velocities evened out toward one machine level.
- From about 25: **tuplets** (from Zappa mode) **quantised back onto the 16th grid**, and bends
  and vibrato dropped, more often the higher it goes.
- From about 35: every note **gated** to an 8th (to a 16th from 70), like a sequencer's gate.
- From about 40: more and more often, a **short pattern looped** as an 8-step sequence (sometimes
  16 steps from 75), taken from the busiest stretch of the reply; with four or more passes it
  often moves **up a fourth on one pass**, as a sequencer's transpose would.
- From 50: played **dead straight on the clock**, even when the beat and the Swing knob swing.
- From 70: only **four pitches**, like a sequencer with a handful of knobs.
- From 85: often an **octave bounce** filling the empty 8ths.

The Skills row lists what it did, each starting "Kraftwerk:".

## Sound banks (a sampler from your own playing)

The reply can play with notes of your own instrument. **Setup → Sound banks** opens the panel;
choose **My sound bank** as the Reply sound (or *Use as the reply sound* in the panel).

- **Record notes:** play single notes, one at a time, letting each ring (up to 40 seconds).
  It finds each note and its pitch, cuts it out, and keeps the cleanest take of each pitch,
  replacing a weaker one. Clipped or very quiet notes are skipped.
- **Collect from my turns:** while you jam with the mic, it does the same with what you play on
  your turns. The Ideas row says how many notes it sampled.
- The notes show as chips: tap one to hear it, × to remove it. A bank holds up to 40; past that it
  thins out where notes are packed closest. A reply note with no sample of its own uses the
  nearest one, repitched.
- **Patch** (per bank), like a small modular synth: Attack, Release, Sample start, Filter (low-pass)
  and Resonance, Filter envelope, an LFO (rate, depth, routed to pitch, filter or volume), Drive,
  Sub octave, Detune (two copies spread apart), Octave, Reverse, and Sustain (loops the middle of
  the sample for long notes). Bend and vibrato from the Expression knobs work on it too.
- Banks are kept on this device (in the browser's or app's own storage, not in a session file).
  **Export** saves one as a `.json` file (16-bit audio inside), **Import** loads one back, on this
  or another device. New, rename (type in the name box), and Delete (tap twice).
- With no bank, or an empty one, the reply plays the plucked string.

## The looper (the Loops tab)

A looper like a Ditto pedal, to lay down a backing that you then play (and trade) over, and a bank to
keep the loops you like.

- **Record** (or tap the footswitch while the Loops tab is open). With a set **Loop length** (1, 2, 4 or
  8 bars) you get a bar of count-in at the tempo, and it starts looping by itself at the end of the last
  bar; press again to close it early, at the next bar line. With **Free** it starts at once and closes when
  you press again, like a Ditto: that length sets the loop's tempo (read as 1, 2, 4, 8 or 16 bars, whichever
  is nearest the song's tempo), and *Set the tempo to…* makes the jam follow it.
- It records **your instrument only**: the same input the reply listens to (the demo riffs with Demo
  riffs on), never the click or the reply. The mic delay is taken off, so the loop sits on the beat.
- **Overdub** (tap the footswitch while it loops) adds a layer from press to press; it can start and end
  anywhere and wraps round the loop. Each layer has its own lane: **M** mutes it, **×** takes it out, and
  **Undo layer** takes the last one off. **Stop** (or hold the footswitch) stops it; **Play** starts it again.
- **Click:** *Off*, *Recording* (only while recording) or *Always*. The count-in always clicks.
- **Loop length**, Click and **Loop level** are kept with the session or song, so each song can have its own.
- **Keep in bank:** name it, tag it (Clean, Driven, Funk, your own…) and tick the songs it belongs in. It
  always goes in the loop bank; one loop can be in many songs. Changing a kept loop (an overdub, a mute)
  asks to *Save changes*.
- **The loop bank** (on the right, or underneath on a phone): find loops by name or tag, or show one
  song's loops. ▶ plays a loop on the deck; tap a loop for *Load onto the deck*, *Name, tags and songs*,
  *Put in / Take out of* the song you're in, *Use as the jam's backing*, and *Delete*. **Export** saves the
  loops shown to a file (16-bit audio inside) and **Import** loads them, on this or another device.

**In a jam (the Jam tab):** the **Backing loop** strip, above the phrase roll.

- Switch it on and choose a loop: it comes in after the count-in and plays under the trade. The session or
  song remembers it, and a song takes a loop chosen this way into its own loops.
- Choosing another loop while you play lines it up: it swaps in at the **Next bar**, or at the **End of
  loop**, with a clean cut. *No loop* stops it the same way.
- **Capture** grabs your next bars (the loop length, or 2 bars with Free) from the next bar line, and loops
  them under the trade straight away, with no loop made beforehand. It goes into the loop bank (and the
  song you're in) as *Jam capture* with the date; rename and tag it on the Loops tab.
- A loop playing on the Loops tab when you press Start carries on in time, and the count-in starts on its
  next bar line (if the tempo and time signature match; otherwise it starts again after the count-in).
- A loop made at another tempo is sped up or slowed down to fit (so its pitch moves too); one in another
  time signature, or too far from the tempo, is left out with a message. Overdubs need the loop at its own
  tempo.
- With Rec on, the loops are in the recording, on the app's side.

Loops are kept on this device (in the browser's or app's own storage, like the sound banks). On the Loops
tab the footswitch works the looper (tap: record, close, overdub, finish the layer, play; hold: stop);
elsewhere it does what it always did. Still to come: songs that run through a chain of loops by themselves,
fades between loops, and the expression pedal on loop pitch and speed.

## Playing live: timing, leading and the play view

- **Play view:** pressing Start fills the screen with the turn display, the form strip and the
  phrase roll, with Stop and Rec at the bottom. On a landscape phone your bars and the reply sit side by
  side; on a portrait phone your lane is on top and the reply's underneath. **Controls** goes
  back to the tabs without stopping.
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

## Hearing models

Setup → Listening → **Hearing** chooses how it listens, so a newer model can be rolled back:

- **Sharper (v17)**, the default: as v14–v16, and also
  - follows the pitch through each note, so **hammer-ons, pull-offs and slides** are heard as notes (a new
    pitch that holds for 60 ms; a bend on its way, vibrato or an octave slip don't count);
  - **plays down overtones** when reading a chord (a partial on the 3rd, 5th, 6th or 7th harmonic of a
    strong lower one counts for much less), so fewer wrong roots and single notes aren't called chords;
  - knows **6th, minor 6th, half-diminished (m7♭5), augmented, add 9 and 7sus4** chords.
  On 399 synthesised guitar chords it named 74% of the v16 shapes right (v16: 61%), and of 135 single notes
  it called 1 a chord (v16: 6). Not yet tried on a real guitar.
- **Chords (v14–v16):** single notes and strummed chords, as before.
- **Single notes (v13):** no chord hearing; a strum is heard as one note.

It belongs to the device, like the mic settings.

## MIDI out and MIDI clock

Setup → MIDI. **Turn on MIDI**, then choose a **MIDI out** and what it sends:

- **Notes:** the reply's notes (chords and double stops too, and its talk-over notes) on the channel you
  choose, with velocity. Turn the Reply knob down to hear only your synth.
- **Clock:** MIDI clock, 24 a quarter note, with Start at the count-in and Stop when you stop; it follows
  tempo changes. Swing doesn't move the clock.
- **Notes and clock** (the default).

Everything is timed to sound with what you hear; **Timing** nudges it if your synth is a little late or
early. Notes wait in a queue and go out about a tenth of a second ahead, so Stop (or taking over with the
pedal) still cancels ones the reply hasn't played. MIDI works in Chrome and Edge (PC and Android phone) and
in the installed apps (the Android app through the phone's own MIDI, as its window has no Web MIDI).

## Footswitch and expression pedal

Setup → Pedals. For a USB MIDI pedal board (such as a DOREMIDI MPC-10) on a PC or a phone:

- **Footswitch:** press **Learn**, then the switch. It works with a switch that sends a CC (down at 64 and
  up), a note, or a program change. A computer key can be the footswitch too (press Learn, then the key),
  so a Bluetooth page-turner pedal works. **Hold** means down while held; **Tap on, tap off** suits a
  latching switch.
- **Expression pedal:** press **Learn** and move it. Choose what it moves: by default the *reply
  character* (Rhythm and Notes together, from Mirror to Wild), or Rhythm, Notes, Theory, Kraftwerk, Lead,
  Wah, Bend or Reply volume. The knob turns as you move the pedal (experimental).
- The lights by each show it working, and the last message heard is shown underneath.

**Form: Pedal** (Jam → Form) makes the turns follow the footswitch: hold it and it's your turn; let go and
the reply takes over and keeps playing, a new take each phrase, until you press it again. Each change
happens at the next bar line ("Over to you at the next bar"). Your turn can be any length: it listens to the
last 8 bars of it, and each phrase of the reply is as long as your turn, up to 4 bars. Pressing the
footswitch when stopped starts the jam. With *The app* starting, it plays ideas of its own until you come
in. In the other forms the footswitch starts and stops the jam.

## Record the jam

**● Rec** by Start (and in the play view) records what you hear and what you play into a WAV file; it shows
the time and size as it goes, and stops (and saves) when you stop the jam. Setup → Record:

- **Everything, mixed**, or **You left, app right** (your playing on one side, the reply on the other).
- **16 or 24-bit**, at the audio device's sample rate (Setup says the format and how many MB a minute:
  about 11 MB at 48 kHz, 16-bit). **With the beat** puts the click or drums in too.
- Your playing reaches the app late by the mic delay, so the app's side is held back by the same amount
  to line them up.
- **Where it goes:** in the installed app, a folder you choose (Music\Riff Trader at first; on Android,
  Music/Riff Trader). In Chrome or Edge on a PC, a folder you choose (**Choose folder**), written as it goes;
  without one, your downloads. On a phone's browser it's kept in memory and saved as a download when you
  stop: Setup says how long it can be, it warns at three quarters, and it stops and saves before the phone
  runs short (a share of the phone's memory, about 12%).
- The click in Headphones mode (a second output device) isn't recorded.

## The native audio engine (installed app)

Setup → Audio → **Audio engine: Native (low latency)**, in the Windows and Android apps. It plays the
reply, the click and the drums, and hears your instrument, straight through the audio device with small
buffers, all on one sample clock:

- **Windows:** **ASIO**, an audio interface's own driver (Focusrite USB ASIO and the like; the app talks to
  the driver directly, and *ASIO settings* opens the driver's panel), or **WASAPI** for any other device.
  *Automatic* picks an interface's ASIO driver if there is one.
- **Android:** **AAudio**, the phone's low-latency audio.
- **Buffer:** 32 to 512 samples (128 by default; at 48 kHz, 128 is 2.7 ms). Setup shows what it's running
  at, the delay out and in, and glitches (try a bigger buffer if there are any).

The page still decides everything: it sends each note with the time it's due, and gets your playing back
stamped with the engine's clock, so listening, guessing the end of your phrase, the reply and the timing work
as before, only with less delay to cover. The sounds (plucked string, electric piano, vibes, synth, your sound
bank, click, 808 kit, wah, tremolo, room) are the same ones made natively, and the looper's loops play
in the engine too, on the same clock. Recording happens inside the engine.
Press **Measure** (Mic delay) once with it. Only one program can use most ASIO drivers at a time, so close a
DAW using the interface first. **Browser** goes back to the page's own audio.

## Hearing chords, and latency

**Chords.** Strum a chord and it's heard as one: major, minor, 7th, minor 7th, major 7th, sus4, sus2,
diminished, and power chords (no 3rd). "You played" shows it in brackets, like `[Am]`, and "Sounds
like" lists the chords. A strum counts as one note in your rhythm, on its root. The chords then:

- count toward the key (all their notes, the root most);
- decide which notes are chord tones for the reply: *Land on chord tones* and the Pro and Master
  suspensions use the chord you were playing at that point in your phrase (your chords are assumed
  to carry on under the reply), not just the key's home chord.

How: when a note start has no clear single pitch, or a note rings on, it measures how strong each of
the 12 note names is a little after the strike (an FFT over that note only), and matches the shapes.
Low partials count more and the bass note helps pick the root, so overtones don't add notes that
aren't there (a 3rd's overtone reads as a major 7th). A note with a clear single pitch is only called a
chord if its 3rd is strong, because one note's overtones give a 5th but rarely a 3rd. Tested on 17
synthesised guitar voicings (all right) and 39 single notes (none mistaken for chords); not yet tried
on a real guitar. It needs a strum that rings at least about a tenth of a second.

**Latency.** Three things cut how much of your phrase it has to guess:

- Pitch reading uses an FFT version of the same YIN maths (the same answers, about 4–5 times faster),
  and each reading is remembered, so a warm-up pass about 0.6 s before your turn ends reads the notes
  so far and the decision at the end only reads the newest.
- It decides the reply as late as this device allows: from how long listening takes here and how late
  the timers fire, between 35 and 150 ms before your turn ends (it was a fixed 70 ms).
- The mic audio arrives in smaller pieces (256 samples, about 5 ms), and the mic is asked for its lowest
  latency. Only audio that has actually arrived is read, so a late piece can't be heard as silence.

Setup (under Mic delay) shows where the delay goes: the device's own output delay, the mic delay, and how
close to the end of your turn it decides. It warns when the output delay is high (over 80 ms), which is
usually Bluetooth.

The native audio engine (RFT-15) is now in the installed apps (see above). Still to come: machine-learning
pitch detection (RFT-12), which would add a model of several megabytes.

## When the mic shows nothing

Setup shows a small level for Input 1 and Input 2 under the channel buttons, whatever is chosen, and
the app sorts out the usual reasons the meter stays still:

- **The channel is remembered per input device**, so Input 2 on the Focusrite doesn't follow you to a
  laptop's own mic (a device it hasn't seen starts on Both).
- **Input 2 on a one-channel mic** has nothing on it: it switches to Both and says so.
- **Laptop mic arrays** sometimes send two channels that cancel each other out when mixed: it hears
  that and listens to Input 1 only.
- **Sound on the other input only**: it says which input to choose.
- **Pure silence** usually means Windows is blocking the mic (Settings → Privacy & security →
  Microphone, including access for desktop apps) or it's muted; **very quiet** means the level in
  Windows Sound settings is down.

## Click in your headphones, reply to the PA

Setup → **Click and drums go to** sends the beat somewhere the audience doesn't hear it:

- **Together**: everything from one output, as before.
- **Left only**: the click and drums on output 1 (left), and the reply and demo riffs on output 2 (right),
  both in mono. Use it with a stereo interface or mixer where output 1 feeds your headphones or in-ears and
  output 2 feeds the PA.
- **Outputs 3–4**: on an interface with four or more outputs, the click and drums go to 3–4 (often the
  headphone feed) and the reply to 1–2. On a two-channel output it says so and plays everything together.
- **Headphones**: the click and drums go to a second output device (pick it below), and the reply stays on the
  output device above. Each device has its own clock and delay, so it lines them up so they sound together,
  and **Click timing** nudges the click if it still feels early or late. Very slow headphones (Bluetooth) get
  a warning: they can't keep up. This needs output choice (Chrome, Edge and the Windows app), so the option
  only shows there.

The count-in latency check listens for the click, so with the click off the PA it does nothing (as with
headphones before). Use Measure instead.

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
7. **Loops in time.** Your input is kept, stamped with the audio clock, for the last 75 seconds, so a loop
   is just the input between two bar lines, moved back by the mic delay. Bar lines are worked out a moment
   ahead (the jam's, or the looper's own clock when there's no jam), and each time round is started exactly
   on its bar, so loops never drift and a swap lands on the bar line. When a recording closes, the part
   already heard starts playing on time and the rest follows as soon as it arrives, so the loop comes round
   straight away. Overdub samples are laid at their place in the loop; layers are mixed into one sound for
   playing (in the page's audio, or sent once to the native engine and played there).

The "What the reply did" panel names the rhythm moves and the note moves it made each round.

## The installed app (Windows and Android)

`app/` wraps the same web app in [Tauri 2](https://tauri.app), so it installs and runs offline on
a Windows laptop and an Android phone or tablet. `app/scripts/build-web.mjs` copies `index.html`
into `app/dist` and swaps the Google Fonts link for bundled fonts (`@fontsource`, including Anton and
Archivo Black for the Loud look); the web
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

**Updates:** the Windows app checks GitHub for a newer release a few seconds after it opens (and every
10 minutes while it's open),
downloads it quietly, and shows **Update ready · Restart** at the top. Pressing it installs and
reopens on the new version; during a jam it asks first. Settings, songs and sound banks stay. The
Android app can't replace itself, so it only says when a newer version is out. The web version
needs none of this.

To release a version, bump it (`APP_VERSION` in `index.html`; `0.N.0` in `app/package.json`,
`app/src-tauri/tauri.conf.json` and `app/src-tauri/Cargo.toml`), push, then from `app/`:

```powershell
powershell -File scripts\release.ps1
```

That builds the installer, signs the update, and publishes it with `latest.json` as a GitHub
release (`gh`). Updates are signed with `%USERPROFILE%\.tauri\riff-trader-updater.key` (its public
half is in `tauri.conf.json`). Keep it backed up with the Android key and never put it in Git:
without it, installed copies can't be updated and everyone has to reinstall by hand.

The app icon is drawn in `app/icon.svg`; `npx tauri icon icon.svg` makes every size from it.

**The app's own code** (`app/src-tauri/src/`): `engine.rs` and `dsp.rs` are the native audio engine and its
sounds; `asio.rs` drives ASIO drivers directly on Windows (no ASIO SDK needed to build); `native.rs` holds the
commands the page calls (the engine, writing recordings, choosing a folder); `midi.rs` is MIDI through the app
(midir on the desktop). Android's MIDI is `gen/android/app/src/main/java/app/rifftrader/jam/MidiPlugin.kt`.
To try a build without touching an installed copy's settings, give it its own identifier, for example
`TAURI_CONFIG='{"identifier":"app.rifftrader.test"}'` before `cargo build` (a test build's WebView keeps its
data under that name).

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
- For the least delay in the Windows app with an audio interface, use Audio engine: Native with its ASIO
  driver, and Measure the mic delay once.
