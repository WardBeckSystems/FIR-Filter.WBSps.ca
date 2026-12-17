# M404F-FIR-Filter.WBSps.ca

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M404F FIR Filter** | ANY FIR FILTER UP TO 16384 TAPS | [#filters-5](https://xtm.wbsps.ca/#filters-5) | new; from [M404](https://github.com/WardBeckSystems/MODULES.FILTERS.M404-Equalizer) | [wbs-fir-filter](https://github.com/WardBeckSystems/M404F-FIR-Filter.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M404F FIR Filter** of the Ward-Beck XTM (PROCESSING → FILTERS, bucket 5; one module wide): any
finite impulse response up to 16384 taps on a flow (1 … 64 channels), run by the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). From the DSP Modules Audit of
2026-12-13 (2026\|59), issue [XTM.WBSps.ca#143](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/143) (was FIR).

It makes a linear-phase high pass or low pass, which turns no phase. It also runs your own coefficients, for example the
measured correction of a loudspeaker or a room.

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M404F FIR Filter" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: FILTERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M404F for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#filters-5](https://xtm.wbsps.ca/#filters-5). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH FIR until its lamp lights.
5. SET TYPE to LP or HP.
6. TURN FREQ to the cut-off frequency.
7. LISTEN to the .Filtered flow at an M470W.
<!-- /made:use -->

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M404F | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M404F | out | `wbs-rack-m404f`, named `<source>.Filtered` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m404f/hz` is `GetRacksM404fHz` and `SetRacksM404fHz`; by OSC, the address `/racks/m404f/hz`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M404F.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M404F",
  "module": "M404F",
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
    "type": "lp",
    "hz": 20000,
    "taps": 255,
    "beta": 8,
    "gain_db": 0,
    "name": "",
    "running": 255,
    "…": "6 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M404F","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M404F","settings":{"hz":20000}}'
curl -s localhost:8467/api/racks -d '{"id":"M404F","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m404f/on` | M404F · IN | bool | true, false | – | – | get, set |
| `racks/m404f/insert` | M404F · INSERT | bool | true, false | – | – | get, set |
| `racks/m404f/hz` | M404F · HZ | number | 10 … 22000 | – | – | get, set |
| `racks/m404f/taps` | M404F · TAPS | number | 15 … 16383 | – | – | get, set |
| `racks/m404f/beta` | M404F · BETA | number | 0 … 14 | – | – | get, set |
| `racks/m404f/gain_db` | M404F · GAIN DB | number | −24 … 24 | – | – | get, set |
| `racks/m404f/running` | M404F · RUNNING | number | – | – | – | get, set |
| `racks/m404f/latency_ms` | M404F · LATENCY MS | number | – | – | – | get, set |
| `racks/m404f/delay_ms` | M404F · DELAY MS | number | – | – | – | get, set |
| `racks/m404f/pre_gain_db` | M404F · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m404f/pre_drive` | M404F · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m404f/out_drive` | M404F · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m404f/out_db` | M404F · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-fir-filter`](https://github.com/WardBeckSystems/M404F-FIR-Filter.WBSps.ca/tree/main/rust/src). `M404F::latency` gives the latency. Latency: one block (256 samples) more than the filter's own delay; `meters` reports both (a designed filter's own delay: (taps − 1) / 2, the linear phase).

| Public item | What it does |
|---|---|
| `fn parse_text(text: &str) -> Result<Vec<f64>, String>` | Gives the numbers of `text`: apart by spaces, tabs, commas, semicolons or lines; `#` or `;` to the end of a line is a comment. |
| `fn parse_wav(b: &[u8]) -> Result<Vec<f64>, String>` | Gives the first channel of a WAV file as coefficients: PCM 16 / 24 / 32 bit (scaled to ±1) or float 32 / 64. |
| `const MAX_TAPS: usize = 16384` | The most taps. |
| `const BLOCK: usize = 256` | The block: the samples between two FFTs, and the latency of the convolution. |
| `enum Kind` | What the coefficients come from. |
| `fn word(self) -> &'static str` (`Kind`) | The settings word: lp, hp, import. |
| `fn design(kind: Kind, hz: f64, taps: usize, beta: f64, rate: f64) -> Vec<f64>` | Gives a linear-phase windowed-sinc low or high pass: `taps` (odd) coefficients, cut-off `hz` (−6 dB) at `rate`, Kaiser window `beta`. |
| `struct M404F` | The M404F FIR Filter. |
| `fn new() -> M404F` (`M404F`) | Makes a linear-phase low pass at 20 kHz, 255 taps, Kaiser β 8, IN. |
| `fn coefficients(&self) -> &[f64]` (`M404F`) | Gives the coefficients that run now (gain applied). |
| `fn process(&mut self, rate: u32, chans: &mut [&mut [f32]])` (`M404F`) | Runs planar audio in place, BLOCK samples late (nothing while out: straight through, no latency). |
| `fn latency(&self) -> usize` (`M404F`) | Gives the latency the convolution adds, samples (one block). |
| `fn group_delay(&self) -> usize` (`M404F`) | Gives the filter's own delay, samples: (taps − 1) / 2 for a designed (linear-phase) one, the peak of an imported one. |
| `fn settings(&self) -> Value` (`M404F`) | Gives the settings: insert, type (lp / hp / import), hz, taps, beta, gain_db, name, the imported coefficients as `coefs` (text, only when the source is … |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M404F`) | Changes controls; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`M404F`) | Gives the meters: lamp (IN), taps running, latency (samples, ms), the filter's own delay (samples). |

Insert id: `M404F`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `taps`, `latency`, `latency_ms`, `delay`, `delay_ms`.

### Face

| Export | File | What it is |
|---|---|---|
| `importFile(id)` | [web/M404F.ts](web/M404F.ts) | Opens a file picker for module `id` and sends the file's coefficients (text or WAV). |
| `m404f(id)` | [web/M404F.ts](web/M404F.ts) | Makes an M404F face with id `id`. |
| `wireImport()` | [web/index.ts](web/index.ts) | Listens to every IMPORT key of the page (one listener). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `type`, `beta`, `hz`, `taps`, `gain_db`, `insert`.

`data-*` handles (the code looks for them): `data-fir-import`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-fir-filter = { git = "https://github.com/WardBeckSystems/M404F-FIR-Filter.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Cuts the lows below 1 kHz with a linear-phase high pass of the M404F FIR Filter, and reads the delay it adds.

use serde_json::json;
use wbs_fir_filter::{BLOCK, M404F};

fn main() {
    let mut fir = M404F::new();
    // type: "lp" or "hp"; your own coefficients: {"coefs": "0.25 0.5 0.25"} or {"wav": "<a WAV file in base64>"}
    fir.set(json!({"type": "hp", "hz": 1000.0, "taps": 1023, "beta": 8.0}).as_object().unwrap()).unwrap();
    let (mut left, mut right) = (vec![0.5_f32; 48_000], vec![0.5_f32; 48_000]);
    fir.process(48_000, &mut [&mut left, &mut right]);
    println!("latency {} samples, the filter's own delay {} samples", fir.latency(), fir.group_delay());
    assert_eq!(fir.latency(), BLOCK);
    assert!(left[47_999].abs() < 0.001, "the steady level is gone");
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
- **As a crate**: `wbs-fir-filter` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M404F` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M404F` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `FIR-Filter.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/filters-view.ts`):

  ```ts
  import { m404f, wireImport } from '../../FIR-Filter.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- Out (`insert` false) is straight through, with no latency. IN adds 256 samples. Line up the other paths with
  `latency()` plus `group_delay()`.
- A change of `type`, `hz`, `taps`, `beta` or the import makes a new design. Make it before the audio starts where you can.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs FIR-Filter.WBSps.ca
```
<!-- /made:test -->

[TEST.md](TEST.md) holds the test procedure and the link check.

## DSP

[`rust/`](rust/Cargo.toml), crate `wbs-fir-filter`: uniformly partitioned overlap-save, as Plugin-Core's AEC-1
(`inserts/src/aec.rs`): blocks of 256 samples, a 512-point FFT (rustfft, f64), the response in partitions of 256 and a
delay line of the input's spectra. **Latency: 256 samples** (5.33 ms at 48 kHz), reported in its meters and settings
(`latency_ms`), beside the filter's own delay (`delay_ms`: (taps − 1) / 2 for a designed, linear-phase filter). The
designer: a windowed sinc (Kaiser), scaled to 0 dB at DC; a high pass by spectral inversion. Settings: `insert`, `type`,
`hz`, `taps`, `beta`, `gain_db`, `name`, `coefs` (text; given back when imported), `wav` (base64, from the face).
Ward-Beck-Plugin-Core `inserts` (`repo_modules.rs`) lists it as the insert `M404F`.

## Face

[`web/M404F.ts`](web/M404F.ts) and [`web/index.ts`](web/index.ts): drawn and driven by the XTM's
`src/modules/insert-rack.ts`; IMPORT reads the file in the browser and sends it with the settings.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
