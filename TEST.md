# Test: M404F FIR Filter

## Automated

DSP, in [`rust/`](rust): `cargo test --release`.

| Test | Holds |
|---|---|
| `equals_direct_convolution_to_minus_120_db` | the issue's known answer: for 1, 255, 256, 257, 3000 and 16384 imported taps (decaying noise, a room), two channels in uneven blocks (1 … 3000 samples), the output equals the direct convolution 256 samples later to **under −120 dB** of its peak; the first 256 samples are silent; the latency reported is 256 |
| `designer_is_linear_phase_and_meets_its_corner` | 1023 taps at 1 kHz, 48 kHz: symmetric (linear phase), −6.02 dB at the corner, flat ± 0.01 dB in the pass band and under −80 dB in the stop band (outside the transition band), low and high pass |
| `latency_is_reported` | meters: latency 256 samples, 5.33 ms at 48 kHz; a 4095-tap design's own delay 2047 |
| `imports_a_wav` | a two-channel 24-bit WAV: its first channel, to 1e-9 |
| `settings_round_trip_and_are_checked` | an import loads back by its `coefs`; too many taps, a wrong type, a bad number, an unknown control: nothing changes |
| `out_is_straight_through` | out: the samples unchanged, no latency |

The insert, in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core): `cargo test -p wbs-inserts`
(M404F listed) and the golden file `inserts/tests/golden/M404F.json`.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs FIR-Filter.WBSps.ca
```

## By hand

Start the Audio Tap and open the XTM, PROCESSING → FILTERS (bucket 5).

1. On the M404F pick a flow on the RECEIVER (the screw below the module); `<source>.Filtered` appears.
2. TYPE HP, FREQ 80, TAPS 4095: the screen says HP 4095 over LAT 5.33.
3. IMPORT a room's correction (text or WAV): TYPE goes to IMP, the screen shows its name.
