// A wheel event as notches, and the zoom step it is worth.
//
// A notch is what one click of a wheel delivers: 100 px in Chrome and
// Electron (deltaMode 0, pixels; a smooth wheel or a trackpad spreads a
// notch over many smaller events, which add up to the same), 3 lines in
// Firefox (deltaMode 1), one page (deltaMode 2).  three r160 read the
// pixels against 100 * (window.devicePixelRatio | 0): an integer, so zero
// below a ratio of 1, and every event zoomed infinitely to the camera's
// bound (the owner, 2026-11-13, in VS Code at zoom level -0.5, whose
// webview has a ratio of 0.91; measured in headless Chromium at a ratio of
// 0.9: one notch took the distance 20 times out, to the far bound).  The
// ratio is not part of a notch: a wheel's click is the same on every
// screen, so it plays no part here.

/** Pixels per notch in deltaMode 0 (Chrome, Electron: one click of a wheel). */
export const PIXELS_PER_NOTCH = 100;
/** Lines per notch in deltaMode 1 (Firefox). */
export const LINES_PER_NOTCH = 3;
/** The zoom's factor for one notch, as three's OrbitControls has it. */
export const ZOOM_PER_NOTCH = 0.95;

/** A wheel event's delta as notches (a positive number; 0 for a 0 delta). */
export function wheelNotches(delta: number, deltaMode: number): number {
  const d = Math.abs(delta);
  if (!Number.isFinite(d)) return 0;
  if (deltaMode === 1) return d / LINES_PER_NOTCH;
  if (deltaMode === 2) return d;
  return d / PIXELS_PER_NOTCH;
}

/** The scale OrbitControls dollies by for one wheel event: 0.95 a notch at
 *  zoomSpeed 1 (a dolly in or out, by the delta's sign, is the caller's). */
export function zoomScale(delta: number, deltaMode: number, zoomSpeed: number): number {
  return Math.pow(ZOOM_PER_NOTCH, zoomSpeed * wheelNotches(delta, deltaMode));
}
