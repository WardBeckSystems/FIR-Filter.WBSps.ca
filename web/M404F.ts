/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M404F FIR Filter (DSP audit 2026-12-13, issue #143; was FIR), one module wide:
 *
 *   red screen   what runs (LP / HP and its taps, or the import's name) over the latency it adds, ms
 *   TYPE         LP · HP (the designer: linear phase, windowed sinc) · IMP (the imported coefficients)
 *   FREQ         the designer's cut-off (−6 dB), 10 Hz … 22 kHz
 *   TAPS         15 … 16383 (odd)               β   the Kaiser window: 0 (sharp, ripple) … 14 (deep stop band)
 *   GAIN         −24 … +24 dB
 *   IMPORT       the white key: coefficients from a file (text: a number a line or a row; WAV: its first channel)
 *   FIR          the bottom row, as on the M466L / M466C / M466D: the name letter over letter, the red key, a wire
 *                and the lamp (lit: filtering); out: straight through, no latency
 *
 * The DSP is this repo's rust/ (wbs-fir-filter), the insert "M404F" in Ward-Beck-Plugin-Core/inserts, run by the
 * Audio Tap (/api/racks). Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { racks } from '../../src/audio/engine/racks';
import { dotName } from '../../src/views/xtm/lib/dot-name';
import { inY } from '../../src/modules/insert-kit';

/** One module width and its centre, mm. */
const W = 55.49, C = W / 2;
/** The left and right columns. */
const L = 15, R = 41;
/** The panel's top and bottom, mm, and the height of its IN row (the kit's, as on the M466 parts). */
const P = { top: 196, bottom: 20 }, FOOT = inY(P);
/** The key and the lamp of the bottom row: where the M466L / M466C / M466D have them (Compressor.WBSps.ca M466parts.ts). */
const KEY = 16.5, LAMP = 39;

/** The M404F panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, ...P,
  items: [
    { kind: 'html', key: 'screen', at: [C, 181], w: 48 },
    { kind: 'knob', key: 'type', label: 'TYPE', values: ['lp', 'hp', 'import'], at: [L, 154], d: 11, min: 0, max: 2, step: 1, ticks: 3, arc: [-60, 60],
      fmt: (v) => ['LOW PASS', 'HIGH PASS', 'IMPORTED'][Math.round(v)] ?? '', scale: [[0, 'LP'], [1, 'HP'], [2, 'IMP']], small: true },
    { kind: 'text', at: [L, 144], s: 'TYPE' },
    { kind: 'knob', key: 'beta', label: 'β (Kaiser window)', at: [R, 154], d: 11, flute: true, min: 0, max: 14, step: 0.1, ticks: 5,
      scale: [[0, '0'], [7, '7'], [14, '14']], small: true },
    { kind: 'text', at: [R, 144], s: 'β' },
    { kind: 'knob', key: 'hz', label: 'FREQ', at: [C, 124], d: 18, barrel: true, min: 10, max: 22000, log: true, unit: 'Hz', ticks: 8,
      scale: [[10, '10'], [100, '100'], [1000, '1k'], [10000, '10k'], [22000, '22k']] },
    { kind: 'text', at: [C, 104], s: 'FREQ Hz' },
    { kind: 'knob', key: 'taps', label: 'TAPS', at: [L, 89], d: 11, min: 15, max: 16383, log: true, step: 2, ticks: 5,
      scale: [[15, '15'], [255, '255'], [16383, '16k']], small: true },
    { kind: 'text', at: [L, 75.5], s: 'TAPS' },
    { kind: 'knob', key: 'gain_db', label: 'GAIN', at: [R, 89], d: 11, cap: 'red', min: -24, max: 24, step: 0.5, unit: 'dB', ticks: 5,
      scale: [[-24, '-24'], [0, '0'], [24, '+24']], small: true },
    { kind: 'text', at: [R, 75.5], s: 'GAIN dB' },
    { kind: 'html', key: 'import', at: [C, 56], w: 16 },
    // The IN key as the M466's (user, 2026-12-13: "the in should be like the m466 and say FIR and have the bottom to
    // the right at the bottom"): FIR letter over letter, the red key, a wire to the lamp at the right, on the kit's row.
    { kind: 'text', at: [8, FOOT], s: 'FIR', size: 2.3, down: true },
    { kind: 'wire', from: [KEY, FOOT], to: [LAMP, FOOT] },
    { kind: 'push', key: 'insert', label: 'FIR (in / out; lit: filtering)', at: [KEY, FOOT], d: 8.8, colour: 'red' },
    { kind: 'led', label: 'FIR', at: [LAMP, FOOT], colour: 'red', meter: 'lamp', when: ['insert'] },
  ],
};

/** Gives the base64 of a file's bytes. Why: a WAV goes to the Tap inside JSON. */
function b64(buf: ArrayBuffer): string {
  const b = new Uint8Array(buf);
  let s = '';
  for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode(...b.subarray(i, i + 0x8000));
  return btoa(s);
}

/** Opens a file picker for module `id` and sends the file's coefficients (text or WAV). Why: the IMPORT key. */
export function importFile(id: string): void {
  const pick = document.createElement('input');
  pick.type = 'file';
  pick.accept = '.txt,.csv,.dat,.wav,text/plain,audio/wav';
  pick.onchange = async () => {
    const f = pick.files?.[0];
    if (!f) return;
    const wav = /\.wav$/i.test(f.name) || f.type.includes('wav');
    const name = f.name.replace(/\.[^.]+$/, '').toUpperCase().slice(0, 16);
    const why = racks.set(id, wav ? { wav: b64(await f.arrayBuffer()), name, type: 'import' } : { coefs: await f.text(), name, type: 'import' });
    if (why) console.warn(`M404F ${id}: ${why}`);
  };
  pick.click();
}

/** Makes an M404F face with id `id`. Why: the FIR rack puts several. */
export function m404f(id: string): InsertFace {
  return {
    id, label: 'FIR FILTER', groups: [], panel: PANEL,
    html: (s: Record<string, Setting>) => {
      const type = String(s.type ?? 'lp');
      const what = type === 'import' ? String(s.name || 'IMPORT') : `${type.toUpperCase()} ${s.running ?? s.taps ?? ''}`;
      const lat = `LAT ${(+(s.latency_ms ?? 0)).toFixed(2)}`;
      return {
        screen: `<div class="fir-screen" title="latency ${s.latency_ms ?? 0} ms (one block), the filter's own delay ${s.delay_ms ?? 0} ms">${dotName(what, 10, 'fir-dm')}${dotName(lat, 10, 'fir-dm')}</div>`,
        import: `<button type="button" class="fir-import" data-fir-import="${id}" title="IMPORT: coefficients from a file (text or WAV, at most 16384)">IMPORT</button>`,
      };
    },
  };
}
