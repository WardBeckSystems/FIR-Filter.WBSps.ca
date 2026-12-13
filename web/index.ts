/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M404F FIR Filter's face (M404F.ts). It stands in MONITORING → CROSSOVER, before the crossovers (the room, then
 * the split), which Crossover.WBSps.ca assembles (issue #143: "Face in Monitor area").
 *
 * Why its own repo: every module its own repo, face and DSP together (user, 2026-12-13: "each deserves its own repo").
 */

import { importFile } from './M404F';

export { m404f, importFile } from './M404F';

/** True once the IMPORT keys are listened to. */
let wired = false;
/**
 * Listens to every IMPORT key of the page (one listener). Why: the faces are drawn again often; one delegated
 * listener needs no wiring per face.
 */
export function wireImport(): void {
  if (wired) return;
  wired = true;
  document.addEventListener('click', (e) => {
    const b = (e.target as HTMLElement).closest<HTMLElement>('[data-fir-import]');
    if (b) importFile(b.dataset.firImport!);
  });
}
