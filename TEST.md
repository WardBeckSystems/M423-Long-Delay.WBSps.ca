# Test: M423 Long Delay

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP, in `rust/` of this repo, in a checkout of its own or the XTM's (the Audio Tap's workspace does not list the crate,
so `-p wbs-m423` does not find it there): `cargo test`.
Known answers (48 kHz):

- **lagrange_weights_are_the_analytic_ones**: at mu 1.5 −1/16, 9/16, 9/16, −1/16; at 0.5 5/16, 15/16, −5/16, 1/16;
  whole mu exact; DC gain 1.
- **a_half_sample_delay_matches_the_analytic_response**: the impulse through 0.5 sample is those weights; phase delay
  at 1 kHz 0.5 sample (± 0.0005), gain 0 dB (± 0.001).
- **whole_samples_and_long_times_are_exact**: 10 ms → sample 480; 60 s → sample 2 880 000.
- **four_taps_sum_at_their_levels**: taps at 1, 2, 3 (OFF), 4 ms at 0, −6, OFF, +6 dB.
- **dump_removes_the_delay_within_one_block_and_rebuilds_at_2_percent**: 2 s of delay, DUMP: the next block's first
  sample is the input itself; the delay then grows 0.02 s each second, in splices; back at 2 s and the lamp out 100 s
  later.
- **the_rebuild_keeps_the_pitch**: tones of 97.3, 131, 219.7 and 997 Hz during a rebuild: pitch within 0.1 %, no
  sample step above 1.1 times the source's.
- **no_tap_airs_what_was_held_back_and_channels_stay_together**: after DUMP a second tap plays nothing from before it;
  two equal channels stay equal through a rebuild.
- **distance_at_a_temperature** (100 ms: 34.3 m at 20 °C, 33.11 m at 0 °C), **settings_round_trip_and_bad_values_change_nothing**,
  **out_is_straight_through**.

- **a_longer_time_outside_a_rebuild_jumps**, **the_programme_delay_dumps_at_once_and_grows_back** (what a picture delay
  follows), **cover_sends_the_key_only_while_a_dump_rebuilds**.

The face's words: `node --experimental-strip-types test/picture-delay.test.mjs`. Picture and sound together, through real
GStreamer and MXL (Media eXchange Layer) flows in a private folder, is an ignored test of the Audio Tap:
`apps/racks/src/video_tests.rs` (`picture_and_sound_together`).

The insert wrapper and its golden file: `cargo test -p wbs-inserts` in Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Long-Delay.WBSps.ca
```

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, EFFECTS → LONG DELAY.

1. Pick a flow on the RECEIVER. TIME to 100 ms: the screens read 100.00 ms and 4800.0 SMP, the line 34.30 m · 112.5 ft.
2. TEMP to 0: the line shortens (33.11 m). The fine keys move the time by 1 ms and 0.01 ms.
3. ► to TAP 2, LEVEL to −6 dB, TIME 250 ms: a second, quieter echo.
4. A programme delay: TIME 10 s. DUMP: the output is live at once, REBUILD lights; the delay creeps back over minutes.

### The picture with real video equipment (XTM.WBSps.ca#282)

Not done yet with real equipment. Needs: a camera or player whose picture and sound reach this computer as one v210
progressive MXL (Media eXchange Layer) video flow and one audio flow, a picture monitor and a loudspeaker on the two
delayed flows (`<source label> DELAYED` and the module's output), and something that shows picture and sound at one
moment: a clapper board, or a sync test clip (a flash with a beep). A lip sync analyzer (the X768) gives numbers.

1. Feed the flash and beep clip. On the RECEIVER pick its sound. In PICTURE pick its video flow. TIME to 5 s.
   Check: after 5 s the monitor shows the picture; the line beside the lamp reads PICTURE 5.00 s; PICTURE ALARM is out.
2. Watch flash and beep on the delayed outputs. Check: they come together (the analyzer reads under one frame). Note the
   reading.
3. Push DUMP while a person counts aloud in front of the camera. Check: picture and sound jump to live at the same
   count; the last 5 s are never seen or heard; REBUILD lights; PICTURE ALARM stays out.
4. Watch flash and beep while the delay grows back (about 4 minutes for 5 s). Check: they stay together at each look,
   the picture does not freeze for longer than one frame at a time, and the line counts up to PICTURE 5.00 s.
5. COVER picture to black, DUMP. Check: black on the monitor until REBUILD goes out, then the delayed picture. Then
   COVER picture to a second video flow of the same size, DUMP. Check: that flow shows while REBUILD is lit.
6. Pull the video source (stop the sender). Check: PICTURE ALARM lights within 1 s, the line reads NO PICTURE FROM THE
   SOURCE, the output is not a frozen old picture for longer than that. Start the sender again. Check: the alarm goes
   out by itself.
7. Unpatch the sound on the RECEIVER. Check: the picture goes black (NO SOUND: THE PICTURE IS HELD BACK), so a picture
   never goes out with no delay.
8. In a console's window (a member's console with an M423 in a strip): pick a PICTURE there. Check: the M423 of the
   ordinary EFFECTS rack still shows PICTURE: none, and `GET /api/racks/video` lists two different `… DELAYED` flows when
   both have a picture.
9. Leave it one hour at TIME 10 s with a 1080p source. Check: the Tap's memory stays level (about 5 MB a picture, 25 a
   second: 1.4 GB for 10 s), and step 2 still holds.
