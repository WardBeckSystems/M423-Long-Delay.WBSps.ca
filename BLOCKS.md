# Block diagrams: Long-Delay.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M423 Long Delay

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m423/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m423/pre_gain_db` `racks/m423/pre_drive` |
| DELAY RING | delay | Per channel, as long as the longest tap needs (up to 60 s); filled even when IN is out | – |
| SELECTED TAP KEYS | control | TIME and LEVEL work on tap 1 to 4 | `racks/m423/sel` `racks/m423/ms` `racks/m423/level_db` |
| DUMP AND REBUILD | control | DUMP cuts every tap by the shortest delay; rebuilds 0.02 s per second; REBUILD lamp | `racks/m423/dump` `racks/m423/rebuild` |
| SPLICE SEARCH | detector | During rebuild: finds the 5 to 20 ms lag that correlates best | – |
| DISTANCE SCREEN | meter | Selected tap as samples, metres and feet at -20 to 50 degrees C (readout only) | `racks/m423/temp_c` `racks/m423/samples` `racks/m423/metres` `racks/m423/feet` |
| TAP 1 READ | delay | 0 to 60 s, third order Lagrange; 10 ms raised cosine crossfade on a change; level -60 (off) to +6 dB | `racks/m423/ms1` `racks/m423/level1_db` |
| TAP 2 READ | delay | 0 to 60 s, third order Lagrange; 10 ms raised cosine crossfade on a change; level -60 (off) to +6 dB | `racks/m423/ms2` `racks/m423/level2_db` |
| TAP 3 READ | delay | 0 to 60 s, third order Lagrange; 10 ms raised cosine crossfade on a change; level -60 (off) to +6 dB | `racks/m423/ms3` `racks/m423/level3_db` |
| TAP 4 READ | delay | 0 to 60 s, third order Lagrange; 10 ms raised cosine crossfade on a change; level -60 (off) to +6 dB | `racks/m423/ms4` `racks/m423/level4_db` |
| TAP SUM | mixer | The taps added | – |
| IN | switch | IN out: the input passes straight through | `racks/m423/insert` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m423/out_drive` `racks/m423/out_db` |
| DELAYED FLOW | output | The output flow of the module | – |

## M423G Ganged Delay

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through when out (host: Audio Tap racks) | – |
| PRE GAIN AND DRIVE | gain | Host preamp of the M423 engine M423.201 to M423.208 | – |
| DELAY RING | delay | The M423 engine's ring, up to 60 s | – |
| TAP 1 READ | delay | The controller sets tap 1 to the channel delay; crossfaded on a change | – |
| BYPASS | switch | BYP sets the engine's IN out: straight through | – |
| DRIVE OUT AND TRIM | gain | Host output stage of the engine | – |
| DELAYED FLOW | output | One of eight ganged outputs | – |

## M423M Master Delay

Read from: [web/gang-delay.ts](web/gang-delay.ts), [web/gang-arithmetic.ts](web/gang-arithmetic.ts)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| MASTER DELAY | control | 0 to 60000 ms | – |
| FOLLOWED LATENCY | detector | Latency of chroma key, scaler, dynamic range or frame rate converter, read every 250 ms (host gang.rs) | – |
| 5 ALIGNMENT DELAYS | control | Engaged ones add their own time, or the followed latency | – |
| TAKE AV SYNC | control | Master shortened by the X768 analyzer's measured audio minus video offset | – |
| COMMON DELAY | mixer | Master plus engaged alignment delays | – |
| 8 CHANNEL OFFSETS | control | Common plus offset per channel, held in 0 to 60000 ms, sent to the engines | – |
| 8 BYPASS KEYS | control | Each takes its engine out | – |

## M423K Delay 1 to 1000 ms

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/dly-1k/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/dly-1k/pre_gain_db` `racks/dly-1k/pre_drive` |
| DELAY LINE | delay | 1 to 1000 ms to the sample, a change jumps (code: Plugin-Core inserts/src/delay.rs) | `racks/dly-1k/ms` |
| IN | switch | IN out: straight through | `racks/dly-1k/insert` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/dly-1k/out_drive` `racks/dly-1k/out_db` |
| DELAYED FLOW | output | The output flow of the module | – |
