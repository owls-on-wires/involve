// The turning parts' default record (rung AH.5; turningcases.ts): written
// by the modules before AH.5 changed them, with
// `INVOLVE_WRITE_DEFAULTS=1 npx vitest run src/turningcases.test.ts`, and
// compared here as a whole (each module's own test compares its part with
// and without the display fields).
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import { DEFAULTS_FILE, defaults, recorded } from "./turningcases";

describe("the turning parts' defaults (rung AH.5)", () => {
  it.runIf(process.env.INVOLVE_WRITE_DEFAULTS === "1")("writes the record", () => {
    fs.writeFileSync(DEFAULTS_FILE, JSON.stringify(defaults()) + "\n");
  });

  it("are what the modules drew before the display fields, point for point", () => {
    expect(JSON.parse(JSON.stringify(defaults()))).toEqual(recorded());
  });

  it("are the same with every display field null, as an answer without them reads", () => {
    expect(JSON.parse(JSON.stringify(defaults(true)))).toEqual(recorded());
  });
});
