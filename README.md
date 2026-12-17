# FIR-Filter.WBSps.ca

The **M404F FIR Filter** of the Ward-Beck XTM (PROCESSING → FILTERS, bucket 5; one module wide): any
finite impulse response up to 16384 taps on a flow (1 … 64 channels), run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of
2026-12-13 (2026\|59), issue [XTM.WBSps.ca#143](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/143) (was FIR).

It makes a linear-phase high pass or low pass, which turns no phase. It also runs your own coefficients, for example the
measured correction of a loudspeaker or a room.

## How to use

To run your own coefficients, PUSH IMPORT and pick a text or WAV file. TYPE goes to IMP, and the screen shows the name of
the file. More taps make a steeper cut and a longer delay. The screen shows only the delay of the convolution (LAT).

## Controls

| Control | |
|---|---|
| red screen | what runs (LP / HP and its taps, or the import's name) over the latency it adds, ms |
| TYPE | LP · HP (the designer) · IMP (the imported coefficients) |
| FREQ | the designer's cut-off (−6 dB), 10 Hz … 22 kHz |
| TAPS | 15 … 16383 (odd: a linear-phase high pass needs a centre tap) |
| β | the Kaiser window: 0 (sharp corner, ripple) … 14 (deep stop band) |
| GAIN | −24 … +24 dB |
| IMPORT | coefficients from a file: text (a number a line, or a row apart by spaces / commas; `#` a comment) or a WAV (its first channel; PCM 16 / 24 / 32 or float 32 / 64) |
| IN | in / out (out: straight through, no latency) |

Out flow `<source>.Filtered`.

## Reuse it

- Out (`insert` false) is straight through, with no latency. IN adds 256 samples. Line up the other paths with
  `latency()` plus `group_delay()`.
- A change of `type`, `hz`, `taps`, `beta` or the import makes a new design. Make it before the audio starts where you can.

## DSP

[`rust/`](rust), crate `wbs-fir-filter`: uniformly partitioned overlap-save, as Plugin-Core's AEC-1
(`inserts/src/aec.rs`): blocks of 256 samples, a 512-point FFT (rustfft, f64), the response in partitions of 256 and a
delay line of the input's spectra. **Latency: 256 samples** (5.33 ms at 48 kHz), reported in its meters and settings
(`latency_ms`), beside the filter's own delay (`delay_ms`: (taps − 1) / 2 for a designed, linear-phase filter). The
designer: a windowed sinc (Kaiser), scaled to 0 dB at DC; a high pass by spectral inversion. Settings: `insert`, `type`,
`hz`, `taps`, `beta`, `gain_db`, `name`, `coefs` (text; given back when imported), `wav` (base64, from the face).
Ward-Beck-Plugin-Core `inserts` (`repo_modules.rs`) lists it as the insert `M404F`.

## Face

[`web/M404F.ts`](web/M404F.ts) and [`web/index.ts`](web/index.ts): drawn and driven by the XTM's
`src/modules/insert-rack.ts`; IMPORT reads the file in the browser and sends it with the settings.

## Test

[TEST.md](TEST.md) holds the test procedure and the link check.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
