// The vendored OrbitControls has three's own types, with the one member
// rung B.3's patch adds (src/vendor/OrbitControls.js, the header says
// what it changes).
import { OrbitControls as Three } from "three/examples/jsm/controls/OrbitControls.js";

export declare class OrbitControls extends Three {
  /** Told the turn update() takes (radians: azimuth, polar angle); true
   *  if it moved the camera and the target itself. */
  onOrbit: ((dTheta: number, dPhi: number) => boolean) | null;
}
