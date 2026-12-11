// The tube's cases for a cord the scene gives no `width` (rung AH.6), whose
// vertices fixtures/tube_defaults.json holds as 34c172d1's tube.ts made
// them, before the band (tube.test.ts compares them value for value): a
// straight cord, a bent one (a mitre), a closed loop round three pulleys
// (the belt's shape, its first point again last) and a cord folded back
// (the mitre's cap).

import type { RGB } from "./tension";

/** One case: its centre line, colour and drawn radius. */
export interface TubeCase {
  name: string;
  points: number[];
  colour: RGB;
  radius: number;
}

const loop = (): number[] => {
  const out: number[] = [];
  for (let k = 0; k <= 24; k++) {
    const a = (2 * Math.PI * (k % 24)) / 24;
    out.push(0.05 * Math.cos(a), 0.03 * Math.sin(a), 0.001 * Math.sin(2 * a));
  }
  return out;
};

export const TUBE_DEFAULT_CASES: TubeCase[] = [
  { name: "straight", points: [0, 0, 0, 0.1, 0, 0, 0.2, 0.0, 0], colour: [1, 0, 0], radius: 0.0015 },
  { name: "bent", points: [0, 0, 0, 0.1, 0, 0, 0.1, 0.08, 0.02, 0.05, 0.1, 0.07], colour: [0.2, 0.6, 0.9], radius: 0.002 },
  { name: "loop", points: loop(), colour: [0.5, 0.5, 0.5], radius: 0.0015 },
  { name: "folded", points: [0, 0, 0, 0.1, 0, 0, 0.0, 0.001, 0], colour: [0, 1, 0], radius: 0.001 },
];
