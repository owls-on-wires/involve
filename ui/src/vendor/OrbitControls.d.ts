// The vendored OrbitControls has three's own types, with the members
// rung B.3's and rung F.2's patches add (src/vendor/OrbitControls.js, the
// header says what it changes).
import { OrbitControls as Three } from "three/examples/jsm/controls/OrbitControls.js";

export declare class OrbitControls extends Three {
  /** Told the turn update() takes (radians: azimuth, polar angle); true
   *  if it moved the camera and the target itself. */
  onOrbit: ((dTheta: number, dPhi: number) => boolean) | null;
  /** Rung F.2: asked at the start of a pan and at each zoom toward the
   *  pointer for the depth along the view (display units) of the surface
   *  under the pointer (client pixels); null for nothing there. */
  onGrab: ((clientX: number, clientY: number) => number | null) | null;
}
