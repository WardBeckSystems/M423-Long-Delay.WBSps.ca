# M423-Long-Delay.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M423 Long Delay

```mermaid
flowchart LR
    M423__input(["RECEIVER"])
    M423__rack{{"RACK ON"}}
    M423__pre[/"PRE GAIN AND DRIVE"\]
    M423__ring["DELAY RING"]
    M423__keys[["SELECTED TAP KEYS"]]
    M423__dump[["DUMP AND REBUILD"]]
    M423__splice>"SPLICE SEARCH"]
    M423__distance>"DISTANCE SCREEN"]
    M423__tap1["TAP 1 READ"]
    M423__tap2["TAP 2 READ"]
    M423__tap3["TAP 3 READ"]
    M423__tap4["TAP 4 READ"]
    M423__sum(("TAP SUM"))
    M423__in{{"IN"}}
    M423__post[/"DRIVE OUT AND TRIM"\]
    M423__output(["DELAYED FLOW"])
    M423__input --> M423__rack
    M423__rack --> M423__pre
    M423__pre --> M423__ring
    M423__keys -.-> M423__distance
    M423__splice -.-> M423__dump
    M423__ring -.-> M423__splice
    M423__ring --> M423__tap1
    M423__tap1 --> M423__sum
    M423__keys -.-> M423__tap1
    M423__dump -.-> M423__tap1
    M423__ring --> M423__tap2
    M423__tap2 --> M423__sum
    M423__keys -.-> M423__tap2
    M423__dump -.-> M423__tap2
    M423__ring --> M423__tap3
    M423__tap3 --> M423__sum
    M423__keys -.-> M423__tap3
    M423__dump -.-> M423__tap3
    M423__ring --> M423__tap4
    M423__tap4 --> M423__sum
    M423__keys -.-> M423__tap4
    M423__dump -.-> M423__tap4
    M423__sum --> M423__in
    M423__in --> M423__post
    M423__post --> M423__output
    M423__pre --> M423__in
    M423__rack --> M423__output
```

### M423G Ganged Delay

```mermaid
flowchart LR
    M423G__input(["RECEIVER"])
    M423G__rack{{"RACK ON"}}
    M423G__pre[/"PRE GAIN AND DRIVE"\]
    M423G__ring["DELAY RING"]
    M423G__tap["TAP 1 READ"]
    M423G__in{{"BYPASS"}}
    M423G__post[/"DRIVE OUT AND TRIM"\]
    M423G__output(["DELAYED FLOW"])
    M423G__input --> M423G__rack
    M423G__rack --> M423G__pre
    M423G__pre --> M423G__ring
    M423G__ring --> M423G__tap
    M423G__tap --> M423G__in
    M423G__in --> M423G__post
    M423G__post --> M423G__output
    M423G__pre --> M423G__in
    M423G__rack --> M423G__output
```

### M423M Master Delay

```mermaid
flowchart LR
    M423M__master[["MASTER DELAY"]]
    M423M__follow>"FOLLOWED LATENCY"]
    M423M__named[["5 ALIGNMENT DELAYS"]]
    M423M__sync[["TAKE AV SYNC"]]
    M423M__common(("COMMON DELAY"))
    M423M__offsets[["8 CHANNEL OFFSETS"]]
    M423M__bypass[["8 BYPASS KEYS"]]
    M423M__follow -.-> M423M__named
    M423M__named -.-> M423M__common
    M423M__master -.-> M423M__common
    M423M__sync -.-> M423M__master
    M423M__common -.-> M423M__offsets
    M423M__offsets -.-> M423G__tap
    M423M__bypass -.-> M423G__in
    M423G__tap["M423G · TAP 1 READ"]:::outside
    M423G__in["M423G · BYPASS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M423K Delay 1 to 1000 ms

```mermaid
flowchart LR
    M423K__input(["RECEIVER"])
    M423K__rack{{"RACK ON"}}
    M423K__pre[/"PRE GAIN AND DRIVE"\]
    M423K__line["DELAY LINE"]
    M423K__in{{"IN"}}
    M423K__post[/"DRIVE OUT AND TRIM"\]
    M423K__output(["DELAYED FLOW"])
    M423K__input --> M423K__rack
    M423K__rack --> M423K__pre
    M423K__pre --> M423K__line
    M423K__line --> M423K__in
    M423K__in --> M423K__post
    M423K__post --> M423K__output
    M423K__pre --> M423K__in
    M423K__rack --> M423K__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M423 Long Delay** | FOUR DELAYS OF UP TO 60 SECONDS | [#longdelay](https://xtm.wbsps.ca/#longdelay) | new module | [wbs-m423](https://github.com/WardBeckSystems/M423-Long-Delay.WBSps.ca/tree/main/rust/src) |
| **M423G Ganged Delay** | EIGHT DELAYS ON ONE CONTROLLER | [#gangdelay](https://xtm.wbsps.ca/#gangdelay) | new module | [wbs-m423](https://github.com/WardBeckSystems/M423-Long-Delay.WBSps.ca/tree/main/rust/src) |
| **M423M Master Delay** | ONE COMMON DELAY FOR THE EIGHT GANGED DELAYS | [#gangdelay](https://xtm.wbsps.ca/#gangdelay) | new module | [web/gang-delay.ts](https://github.com/WardBeckSystems/M423-Long-Delay.WBSps.ca/blob/main/web/gang-delay.ts) |
<!-- /made:top -->

The **M423 Long Delay** of the Ward-Beck XTM (EFFECTS → LONG DELAY, beside the REVERB bucket's M423K): up to four taps
of 0 … 60 s on any flow, read between the samples, with the distance at a temperature and DUMP for a call-in show. A
bucket of ten. New in 2026|59 (DSP audit of 2026-12-13, [issue #128](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/128);
was DLY-60), numbered in the M42x range.

Purpose on a job: stadium delay towers set in metres or feet, the fractional alignment of two microphones, a programme
delay up to 60 s with DUMP.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

- M423 Long Delay
- M423G Ganged Delay
- M423M Master Delay

### M423 Long Delay

#### What it is for

The M423 makes a sound late by up to 60 s, in up to four taps. Use it for a call-in show with a DUMP key, for loudspeaker towers, or to line up two microphones. It can delay a picture with the sound.

#### How it works

The Audio Tap runs the M423 as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Delayed at the end; the source flow does not change. Each tap has a time and a level, and the output is the sum of the taps that are on. DUMP throws the sound that waits away, and the delay then grows back slowly without a change of pitch.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Delayed, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **KEY** | In the drawer under the bottom screw. Selects the cover sound that COVER sends while DUMP rebuilds the delay. |
| 3 | **◄ and ►** | Select the tap, 1 to 4, that TIME and LEVEL work on. The screen between them shows it. |
| 4 | **Time screens** | Show the delay of the tap in ms and in samples. |
| 5 | **Distance line** | Shows how far sound travels in that time, in metres and in feet, at the temperature that TEMP sets. |
| 6 | **−1, +1, −.01, +.01** | Change the delay of the tap by 1 ms or by 0.01 ms. |
| 7 | **TIME** | Sets the delay of the tap, up to 60 s. Tap 1 starts at 100 ms. |
| 8 | **LEVEL dB** | Sets the level of the tap, from OFF to +6 dB. Tap 1 starts at 0 dB, and the others start at OFF. |
| 9 | **TEMP °C** | Sets the temperature of the air for the distance line, from −20 to 50 °C. It starts at 20 °C. It does not change the delay. |
| 10 | **DEPTH** | The bar shows the delay that the module has now and the delay that you set, in s. |
| 11 | **REBUILD** | The amber lamp lights while the delay grows back. |
| 12 | **DUMP** | The yellow key drops the delay at once. The sound that waits never comes out. |
| 13 | **IN lamp** | The red lamp lights while the module is in. |
| 14 | **DLY** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |
| 15 | **COVER** | With this white key in, the KEY flow goes out while the delay grows back. It starts out. With no KEY flow, the output is silent. |
| 16 | **PICTURE** | Selects a video flow that the module delays with the sound. It starts at none. |
| 17 | **COVER picture** | Selects the picture that goes out while the delay grows back: none, black or a video flow. |
| 18 | **PICTURE ALARM** | The red lamp lights when picture and sound are more than one frame apart, or when there is no picture. The text beside it says why. |

#### How to protect a call-in show from bad words

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push DLY until the IN lamp lights.
3. Turn TIME to 10 s.
4. Wait until DEPTH shows 10 s.
5. Send the .Delayed flow to air.
6. Push DUMP as soon as a caller says something bad.

**Result:** The bad words never go to air. REBUILD lights until the delay is complete again.

#### How to send something else while the delay grows back

1. Push the bottom screw and pick the cover sound at KEY.
2. Push COVER in.
3. Push DUMP to test it.
4. Look at REBUILD, and listen to the .Delayed flow.

**Result:** The cover sound plays until REBUILD goes out, then the programme comes back.

#### How to delay a loudspeaker tower

1. Set TEMP °C to the temperature of the air.
2. Turn TIME until the distance line shows the distance from the stage to the tower.
3. Push −1 or +1 to correct it.
4. Pick the .Delayed flow at the feed of the tower.

**Result:** The sound from the tower arrives together with the sound from the stage.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| DUMP does not protect a second time at once. | The delay grows back by only 1 s in 50 s. | Wait until REBUILD goes out, or use COVER. |
| LEVEL and TIME change nothing that you hear. | The screen shows a tap that is OFF. | Push ◄ until the screen shows TAP 1, or turn LEVEL dB up. |
| You hear the sound twice. | Two taps are on. | Step to the second tap and turn LEVEL dB to OFF. |
| After DUMP the output is silent. | COVER is in and KEY has no flow. | Pick a cover sound at KEY, or push COVER out. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The bucket has ten M423 modules.

### M423G Ganged Delay

#### What it is for

The M423G is one of eight delays that move together with one master. Use the rack to line up eight sounds with a picture and to keep small differences between them.

#### How it works

The Audio Tap runs the M423G as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Delayed at the end; the source flow does not change. The delay of the module is the COMMON DELAY of the M423M at the right end, plus its own OFFSET. The sum never goes below 0 ms or above 60 s.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Delayed, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **OFFSET screen** | Shows the offset of this delay in ms, with its sign. |
| 3 | **DELAY screen** | Shows the whole delay of this module in ms. |
| 4 | **−1, −.01, +.01, +1** | Change the offset by 1 ms or by 0.01 ms. |
| 5 | **−FR and +FR** | Change the offset by one frame. The M423M sets the frame rate. |
| 6 | **OFFSET** | Moves this delay alone, from −500 to +500 ms. It starts at 0 ms. |
| 7 | **Masking tape** | A strip to write on. Click it to write, to colour it or to draw on it. |
| 8 | **BYP** | The yellow key sends the sound straight through with no delay. It is lit while the bypass is in. It starts out. |

#### How to line up one microphone that is too early

1. Push the bottom screw, pick the microphone at RECEIVER, then push the screw again.
2. Click the tape and write the name of the microphone.
3. Push +1 until the microphone agrees with the picture.
4. Push +.01 or −.01 for the last correction.

**Result:** OFFSET shows the difference, and the other seven delays do not move.

#### How to compare the sound with and without the delay

1. Listen to the .Delayed flow.
2. Push BYP until it is lit, and listen again.
3. Push BYP again.

**Result:** You hear the difference that the delay makes.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The module has a delay, but OFFSET is 0. | The M423M adds the COMMON DELAY to all eight modules. | Read COMMON DELAY on the M423M. |
| A minus OFFSET does nothing more. | The whole delay is at 0 ms, and it cannot go lower. | Turn MASTER on the M423M up. |
| One sound is early and the others are correct. | BYP is lit on that module. | Push BYP until its light goes out. |
| DELAY shows a time, but no sound comes out. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The eight modules and the M423M work as one rack.

### M423M Master Delay

#### What it is for

The M423M sets the common delay of the eight M423G delays in its rack. Use it to line up all sound with a picture that arrives late.

#### How it works

The M423M has no RECEIVER and no sound of its own. The COMMON DELAY is MASTER plus each ALIGNMENT that is on. An ALIGNMENT can follow the delay that a video function of this Tap reports. Each M423G then adds its own OFFSET.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **COMMON DELAY** | Three screens show the common delay: in ms, in frames (FR) and in samples (SMP). |
| 2 | **MASTER** | Sets the delay of all eight modules, from 0 to 2 s. It starts at 0 ms. The screen at the left shows it. |
| 3 | **−1, −.01, +.01, +1** | Change MASTER by 1 ms or by 0.01 ms. The keys go up to 60 s. |
| 4 | **◄ and ► at FPS** | Select the frame rate for the frame screen and the frame keys: 23.976, 25, 29.97, 50 or 59.94. It starts at 29.97. |
| 5 | **−FR, −SMP, +SMP, +FR** | Change MASTER by one frame or by one sample. |
| 6 | **ALIGNMENT 1 to 5** | Each white key adds the time of its line to the common delay. It is lit while it adds. 1 to 4 start in, and 5 starts out. |
| 7 | **MAN, CHR, SCL, HDR, FRC** | The small key selects what the line follows. MAN is its own time. CHR is the chroma keyer, SCL the scaler, HDR the dynamic range converter, FRC the frame rate converter. |
| 8 | **ALIGNMENT screens** | Show the time of each line in ms. |
| 9 | **−FR, −1, +1, +FR** | Change the time of the line by hand. The line then goes to MAN. |
| 10 | **SYNC** | Moves MASTER by the offset that the AV sync analyzer X768 measures. |

#### How to line up all sound with a late picture

1. Set the frame rate of the picture with ◄ or ►.
2. Look at the lips of a talker.
3. Push +FR until lips and voice agree.
4. Push +1 or −1 for the last correction.

**Result:** COMMON DELAY shows the delay of the picture, and all eight delays follow it.

#### How to keep a fixed delay for one piece of equipment

1. Push the small key of ALIGNMENT 5 until it shows MAN.
2. Push +FR of this line until its screen shows the delay of the equipment.
3. Push ALIGNMENT 5 when the equipment is in the picture path.
4. Push it again when the equipment is out of the path.

**Result:** One push adds or removes the delay of the equipment on all eight modules.

#### How to use the measured offset

1. Measure the offset of picture and sound with the X768.
2. Push SYNC once.
3. Measure again.

**Result:** MASTER moves by the measured offset.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| COMMON DELAY is more than MASTER. | One or more ALIGNMENT keys add their time. | Read the ALIGNMENT screens, and push out the keys that you do not need. |
| An ALIGNMENT stays at 0. | The video function that it follows reports no delay. | Push the small key until it shows MAN, then set the time by hand. |
| SYNC does nothing. | The Audio Tap does not run, or the X768 has no measurement. | Start the Ward-Beck Audio Tap, and measure with the X768 first. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M423 Long Delay" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LONGDELAY in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M423 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#longdelay](https://xtm.wbsps.ca/#longdelay) and [#gangdelay](https://xtm.wbsps.ca/#gangdelay). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

The steps of each job are in the [Manual](#manual).
<!-- /made:use -->

In the XTM, open EFFECTS → LONG DELAY. Push the screw below a module, pick a source at RECEIVER, and turn TIME. The
delayed sound is the flow `<source>.Delayed`: pick it in the router.

- **A delay tower:** set TEMP to the air temperature, then turn TIME until the line reads the distance in metres or feet.
- **A call-in show:** set TIME to 7 … 10 s. DUMP drops what was said; REBUILD stays lit until the delay is back.
- **More echoes:** go to TAP 2, 3 or 4 and turn its LEVEL up from OFF.

## Controls

| Control | |
|---|---|
| ◄ TAP n ► | the tap the keys work on, 1 … 4 (OFF when its level is) |
| screens | its time in ms, and in samples (red dot matrix) |
| distance line | the time as metres · feet at TEMP |
| −1 +1 −.01 +.01 | fine keys, ms (0.01 ms is about half a sample at 48 kHz) |
| TIME | 0.1 ms … 60 s, log |
| LEVEL | the tap's level, OFF … +6 dB (tap 1 0 dB, the others OFF to start) |
| TEMP | −20 … 50 °C: the speed of sound, 343 m/s at 20 °C (the venues') |
| DUMP (the large key) | drops the delay at once (the shortest tap to 0), sound and picture; REBUILD lights while it grows back |
| DEPTH | how much of the delay is there now, of the delay set (the shortest tap) |
| IN | in / out (out: straight through; the ring keeps filling) |
| COVER | lit: while DUMP rebuilds, the KEY flow goes out in place of the sound; silence with no KEY flow |
| PICTURE, COVER (lists) | the video flow delayed with the sound, and what covers it while DUMP rebuilds: nothing (the delayed programme), black, or a video flow of the same size |
| PICTURE ALARM | picture and sound delays more than one frame apart, or no picture; the line beside it says which |

**Fractional.** Every tap is read by a 3rd-order Lagrange interpolator over four samples: exact on whole samples, a
0.5-sample delay is the analytic one (weights 5/16, 15/16, −5/16, 1/16; phase delay 0.5 sample at 1 kHz).

**DUMP.** All taps drop by the shortest tap's delay within the block: what was held back is never aired, by any tap. Then the delay
rebuilds by 0.02 s each second (a 10 s programme delay is back in about 8 min), the REBUILD lamp lit till then. **The
pitch is kept:** the read runs at the rate of the write, and the delay grows in splices of 5 … 20 ms, each placed where
the sound matches itself (a whole pitch period of a voice) and crossfaded over 10 ms. The tests hold a tone to within
0.1 % of its pitch during a rebuild. All channels splice together.

**A change of TIME** is click free and keeps the pitch: the read crossfades over 10 ms from the old delay to the new
one. A longer TIME plays on at the old delay until the ring holds enough sound for the new one (REBUILD lit), then
crossfades, so there is no silence and no hard edge: the longer delay is there after the difference of the two times.

The ring is in memory and only as long as the longest tap (11 MB a channel for a minute at 48 kHz); the CLD keeps the
hours on disk. Output flow `<source>.Delayed`.

**Picture** (XTM.WBSps.ca#282). The Audio Tap delays one video flow (v210, progressive, on the same computer) with the
module, in a process of its own (`utils/video-delay` of the Audio Tap). This module's DSP is the one source of truth: the
picture follows the sound's delay, grows with it, and is dumped with it (no picture from before the DUMP goes out
again). Output flow `<source label> DELAYED`. The pictures are held in memory, not compressed: 4096 MB at most
(`WBS_VIDEO_DELAY_MEGABYTES`), about 30 s of 1920 × 1080 at 25 frames a second; a longer delay raises the alarm and the
picture is black. A picture that is not held, and a picture whose sound has stopped, is black.
`POST /api/racks {"id": "M423", "video": {"source": "<flow id>", "cover": "" | "black" | "<flow id>"}}`;
`GET /api/racks/video` lists the flows; `racks.M423.meters.video` says both delays and the alarm.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M423 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M423 | out | `wbs-rack-m423`, named `<source>.Delayed` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m423/ms` is `GetRacksM423Ms` and `SetRacksM423Ms`; by OSC, the address `/racks/m423/ms`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M423.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M423",
  "module": "M423",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "sel": 1,
    "ms": 100,
    "level_db": 0,
    "temp_c": 20,
    "dump": false,
    "samples": 4800,
    "metres": 34.3,
    "…": "14 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M423","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M423","settings":{"ms":100}}'
curl -s localhost:8467/api/racks -d '{"id":"M423","on":false}'   # out: straight through
```
<!-- /made:api -->

### Request fields for the M423

`POST /api/racks` body: `{"id": "M423", "on": true, "source": "<flow identifier>", "settings": {…}}`. Send only the
fields that you change.

| Setting | Value |
|---|---|
| `insert` | `true` (delayed) or `false` (straight through) |
| `sel` | the selected tap, 1 … 4 |
| `ms`, `level_db` | time (0 … 60000) and level (−60 = OFF … +6) of the selected tap |
| `ms1` … `ms4` | time of each tap |
| `level1_db` … `level4_db` | level of each tap |
| `temp_c` | air temperature, −20 … 50 |
| `dump` | `true`: DUMP |
| `cover` | `true`: while DUMP rebuilds, the KEY flow goes out in place of the sound (`POST {"id": "M423", "key": "<flow id>"}`) |

The settings `samples`, `metres`, `feet` and `rebuild` are read only. A bad value changes none of the settings.

`GET /api/racks/M423?ms=500` also changes a module (the control URL (Uniform Resource Locator) in its SDP (Session
Description Protocol) uses it). Do not use this path to only read.

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m423/on` | M423 · IN | bool | true, false | – | – | get, set |
| `racks/m423/insert` | M423 · INSERT | bool | true, false | – | – | get, set |
| `racks/m423/sel` | M423 · SEL | number | 1 … 4 | – | 1 | get, set |
| `racks/m423/ms` | M423 · MS | number | 0.1 … 60000 | – | – | get, set |
| `racks/m423/level_db` | M423 · LEVEL DB | number | −60 … 6 | – | – | get, set |
| `racks/m423/temp_c` | M423 · TEMP C | number | −20 … 50 | – | – | get, set |
| `racks/m423/dump` | M423 · DUMP | bool | true, false | – | – | get, set |
| `racks/m423/samples` | M423 · SAMPLES | number | – | – | – | get, set |
| `racks/m423/metres` | M423 · METRES | number | – | – | – | get, set |
| `racks/m423/feet` | M423 · FEET | number | – | – | – | get, set |
| `racks/m423/rebuild` | M423 · REBUILD | bool | true, false | – | – | get, set |
| `racks/m423/ms1` | M423 · MS1 | number | – | – | – | get, set |
| `racks/m423/level1_db` | M423 · LEVEL1 DB | number | – | – | – | get, set |
| `racks/m423/ms2` | M423 · MS2 | number | – | – | – | get, set |
| `racks/m423/level2_db` | M423 · LEVEL2 DB | number | – | – | – | get, set |
| `racks/m423/ms3` | M423 · MS3 | number | – | – | – | get, set |
| `racks/m423/level3_db` | M423 · LEVEL3 DB | number | – | – | – | get, set |
| `racks/m423/ms4` | M423 · MS4 | number | – | – | – | get, set |
| `racks/m423/level4_db` | M423 · LEVEL4 DB | number | – | – | – | get, set |
| `racks/m423/pre_gain_db` | M423 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m423/pre_drive` | M423 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m423/out_drive` | M423 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m423/out_db` | M423 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-m423`](https://github.com/WardBeckSystems/M423-Long-Delay.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const TAPS: usize = 4` | The most taps. |
| `const LONGEST_MILLISECONDS: f64 = 60_000.0` | The longest delay, milliseconds. |
| `const OFF_DECIBELS: f64 = -60.0` | A tap at or below this level is off, decibels. |
| `const HIGHEST_DECIBELS: f64 = 6.0` | The highest tap level, decibels. |
| `const SOUND_SPEED_AT_20_CELSIUS: f64 = 343.0` | The speed of sound at 20 °C, metres a second. |
| `const DUMP_SPEED: f64 = 0.02` | The delay gained per second of a rebuild, seconds a second (the programme runs 2 percent longer). |
| `fn sound_speed(celsius: f64) -> f64` | Gives the speed of sound at `celsius` °C, metres a second. |
| `fn lagrange(position: f64) -> [f64; 4]` | Gives the four third-order Lagrange weights for reading `position` (0 … 3) samples after the first of four. |
| `struct LongDelay` | The M423: the taps, the ring of every channel and the write count. |
| `const MOST_SAMPLES: usize = 1 << 29` | The most samples that the rings of all channels hold together: 2 gigabytes. |
| `fn new() -> LongDelay` (`LongDelay`) | Tap 1 at 100 milliseconds and 0 decibels, the others OFF; 20 °C; IN. |
| `fn rebuilding(&self) -> bool` (`LongDelay`) | Gives true while a tap is below its time (after a DUMP). |
| `fn covering(&self) -> bool` (`LongDelay`) | Gives true while a DUMP is rebuilding (a longer TIME waiting for sound is not one). |
| `fn programme_seconds(&self) -> Option<f64>` (`LongDelay`) | Gives the delay the programme has now, seconds: that of the shortest tap that sounds (what DUMP removes), 0 when OUT or with a DUMP waiting; None before the first block. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`LongDelay`) | Runs one block: each channel written into its ring, then the taps read back between the samples and summed. |
| `fn process_keyed(&mut self, sample_rate: u32, channels: &mut [&mut [f32]], key: &[&[f32]])` (`LongDelay`) | Runs one block with the KEY input beside it: as `process`, and with COVER the KEY goes out while a DUMP rebuilds. |
| `fn keyed(&self) -> bool` (`LongDelay`) | Gives whether the KEY input is used. |
| `fn settings(&self) -> Value` (`LongDelay`) | Gives the settings. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`LongDelay`) | Changes settings; all checked first (a bad value changes nothing). |
| `fn meters(&self) -> Value` (`LongDelay`) | Gives the meters. |

Insert id: `M423`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `rebuild`, `now`.

### Face

| Export | File | What it is |
|---|---|---|
| `m423(id)` | [web/M423.ts](web/M423.ts) | Makes an M423 face with id `id`. |
| `const LONGEST_MILLISECONDS` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The longest delay, milliseconds: the longest of the M423 Long Delay engine (rust/src/lib.rs LONGEST_MILLISECONDS). |
| `const CHANNELS` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The delay channels, and the named delays of the controller. |
| `const FRAME_RATES` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The frame rates of the frame readout and the frame keys, frames a second. |
| `const SAMPLE_RATE` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The sample rate of the sample readout and the sample keys, samples a second. |
| `const FOLLOWS` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | What a named delay can follow: the word on the Tap, and the key's legend. |
| `const newGang` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | A new bucket: no delay anywhere, 29.97 frames a second. |
| `const namedDelay` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The time of one named delay: its own, or the latency it follows. |
| `const commonDelay` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The delay every channel follows: the master and the engaged named delays. |
| `fields(gang)` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The settings as POST /api/racks/gang names them. |
| `handOver(gang)` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | What a browser that kept a bucket of before hands to a Tap that has none yet: its master, offsets and BYPASS keys, and the named delays that it used, each with … |
| `take(gang, answer)` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | Takes what GET /api/racks/gang answers into `gang`. |
| `const channelDelay` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | The delay of one channel: the common delay and its offset, never below 0 and never above the engine's longest. |
| `const frames` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | Milliseconds as frames at the bucket's frame rate. |
| `const oneFrame` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | One frame, milliseconds. |
| `const samples` | [web/gang-arithmetic.ts](web/gang-arithmetic.ts) | Milliseconds as samples. |
| `const GANG_DELAY_FACES` | [web/gang-delay.ts](web/gang-delay.ts) | All the faces of the bucket, in bucket order: the eight delays, then the controller. |
| `class GangDelayView` | [web/gang-delay.ts](web/gang-delay.ts) | The GANGED DELAY view. |
| `const LONG_DELAY_FACES` | [web/index.ts](web/index.ts) | All the faces of the LONG DELAY bucket, in bucket order. |
| `class LongDelayView` | [web/index.ts](web/index.ts) | The LONG DELAY view. |
| `tapIdentifier(id, consoleName)` | [web/picture-delay.ts](web/picture-delay.ts) | Gives the name the Audio Tap knows a face by: in a console's window the module is the console's own (`M423@Pauline`), as `racks.console` says … |
| `depthOf(now, settings)` | [web/picture-delay.ts](web/picture-delay.ts) | Gives the depth meter: the share of the set delay that is there now (0 … 1), and both in words. |
| `videoOptions(name, flows, chosen)` | [web/picture-delay.ts](web/picture-delay.ts) | Gives the entries of a picture list: [value, words]. |
| `pictureStatus(video, source)` | [web/picture-delay.ts](web/picture-delay.ts) | Gives the picture's line: the alarm, else the delay it has; '' with no picture chosen. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `sel`, `ms`, `level_db`, `temp_c`, `dump`, `insert`.

`data-*` handles (the code looks for them): `data-gang`, `data-gang-follow`, `data-ir-face`, `data-ldl-heard`, `data-ldl-listed`, `data-ldl-video`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-step`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-m423 = { git = "https://github.com/WardBeckSystems/M423-Long-Delay.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Delays one click by 500.01 milliseconds (a place between two samples), on one channel, with no Tap.
use serde_json::json;
use wbs_m423::LongDelay;

fn main() {
    let mut delay = LongDelay::new();
    delay.set(json!({"ms": 500.01}).as_object().unwrap()).expect("good settings");
    let mut sound = vec![0.0f32; 48_000];
    sound[0] = 1.0; // the click
    delay.process(48_000, &mut [&mut sound]);
    let at = (0..sound.len()).max_by(|first, second| sound[*first].abs().total_cmp(&sound[*second].abs())).unwrap();
    assert_eq!(at, 24_000);
    println!("the click comes out at sample {at}: {} m away", delay.settings()["metres"]);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a face**: the XTM mounts this repo as `SUB MODULE - Long-Delay.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(longdelayStageElement, () => import('../SUB MODULE - Long-Delay.WBSps.ca/web'), (loaded, element) => new loaded.LongDelayView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **As a crate:** `wbs-m423` needs only `serde_json`, no Tap and no sound card: `LongDelay::new`, `set`, `process`,
  `settings`, `meters`. `rust/examples/use_it.rs` delays one click by half a second and about half a sample.
- **As an insert:** Ward-Beck-Plugin-Core carries it as `M423`, for the Tap and for a web page (WebAssembly).
- **As a face:** `m423(id)` in `web/M423.ts` is the panel as data; `LongDelayView` in `web/index.ts` draws ten.
- It has no VST3 or CLAP plugin yet.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Long-Delay.WBSps.ca
```
<!-- /made:test -->

## Files

| Path | |
|---|---|
| [rust/src/lib.rs](rust/src/lib.rs) | `wbs-m423`: the Lagrange weights, the DSP (`LongDelay`) and its known-answer tests |
| [rust/examples/use_it.rs](rust/examples/use_it.rs) | a small program that uses the DSP |
| [module.json](module.json) | the card of the module: its board, its guide and the checks read it |
| [web/M423.ts](web/M423.ts) | the face, as data for the XTM's `src/modules/insert-rack.ts` |
| [web/picture-delay.ts](web/picture-delay.ts) | the depth meter and the picture's words (test: [test/picture-delay.test.mjs](test/picture-delay.test.mjs)) |
| [web/index.ts](web/index.ts) | the bucket of ten (`LONG_DELAY_FACES`, `LongDelayView`) |
| [web/long-delay.css](web/long-delay.css) | the tap picker, fine keys, distance line |

[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `inserts` wraps the crate as the
insert `M423`; the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it
(`apps/racks`, `/api/racks`), where this repo is also mounted at `modules/Long-Delay.WBSps.ca`.

## Install

The Audio Tap contains the plugin of this module. The XTM contains the face. You do not install the module alone.

```sh
git clone --recursive https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap.git
bash Ward-Beck-Audio-Tap/linux/install.sh
```

The installer asks for a profile and shows each change before it starts.

## MIDI (Musical Instrument Digital Interface) 2.0

The draft profile is in [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json).
`midi2_profiles.py` writes these files. Do not edit them.

The inserts are one Tap plugin, `racks`. The profile thus lists the parameters of all inserts. The M423 parameters
start with `racks/m423/`.

## Ganged Delay (M423G)

TIMING → GANGED DELAY (`#gangdelay`): eight delays and one controller, ten modules wide
([XTM issue 274](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/274)). Each delay is an M423 engine
(`M423.201` … `M423.208`); each gets `master + engaged ALIGNMENT delays + offset`, from 0 to 60 s. A change of time is
click free, as the M423's.

The Audio Tap holds the controller and sets the engines, so the delays follow with no page open
(`GET` and `POST /api/racks/gang`, kept in `gang.json`; every setting is a parameter `racks/gang/…`, so presets and the
control protocols have it). With a Tap of before, the browser keeps the settings and sends the totals itself.

Each named delay has a key that says what it follows:

| Key | ALIGNMENT follows |
|---|---|
| MAN | its own stored time |
| CHR | the chroma keyer (`vmix/chroma/alignment_milliseconds`) |
| SCL | the scaler |
| HDR | the dynamic range converter |
| FRC | the frame rate converter |

As new, ALIGNMENT 1 … 4 follow CHR, SCL, HDR and FRC and are engaged: a function that is off reports 0. The SYNC key (TAKE SYNC) moves
the master by the offset that the AV (audio and video) sync analyzer X768 measures.

Tests: `node --experimental-strip-types test/gang-arithmetic.test.mjs` (the page) and `cargo test -p wbs-racks gang`
in the Audio Tap (the controller).

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
