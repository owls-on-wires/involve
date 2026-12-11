import { describe, expect, it } from "vitest";
import {
  CABLE_COLOURING_HELP,
  DEFAULT_SETTINGS,
  SETTINGS_KEY,
  loadSettings,
  parseSettings,
  resolveReduced,
  resolveTheme,
  saveSettings,
  serialiseSettings,
  settingFields,
  widthLabel,
  CORD_WIDTHS,
  type Store,
} from "./settings";
import { PARTS_DRAWN_HELP } from "./partchoices";
import { CAMERA_SCHEMES, bindingsText, touchText } from "./keys";

const FIELDS = settingFields(["real time (1x)", "1/10 slow motion"], ["50,000 faces (full)", "20,000 faces", "5,000 faces"]);

class Memory implements Store {
  m = new Map<string, string>();
  getItem(k: string): string | null {
    return this.m.get(k) ?? null;
  }
  setItem(k: string, v: string): void {
    this.m.set(k, v);
  }
}

/** A browser that refuses storage: every call throws (a private window). */
const refusing: Store = {
  getItem: () => {
    throw new Error("SecurityError");
  },
  setItem: () => {
    throw new Error("QuotaExceededError");
  },
};

describe("the settings' list", () => {
  it("has one field for each setting, each default among its choices", () => {
    expect(FIELDS.map((f) => f.id).sort()).toEqual(Object.keys(DEFAULT_SETTINGS).sort());
    for (const f of FIELDS) {
      expect(f.options.some((o) => o.value === DEFAULT_SETTINGS[f.id]), f.id).toBe(true);
      expect(f.label.length).toBeGreaterThan(0);
      expect(f.help.length).toBeGreaterThan(0);
      expect(new Set(f.options.map((o) => o.value)).size).toBe(f.options.length);
    }
  });

  it("the speeds and detail levels are the timeline's and the menu's", () => {
    const speed = FIELDS.find((f) => f.id === "speed")!;
    expect(speed.options.map((o) => o.value)).toEqual(["fit", "0", "1"]);
    expect(FIELDS.find((f) => f.id === "detail")!.options.map((o) => o.label)).toEqual(["50,000 faces (full)", "20,000 faces", "5,000 faces"]);
  });
});

describe("reading and writing", () => {
  it("round-trips what was set; stores only what differs from the default", () => {
    const s = { ...DEFAULT_SETTINGS, theme: "light" as const, lengthUnit: "in" as const, cordWidth: "3" };
    expect(JSON.parse(serialiseSettings(s))).toEqual({ theme: "light", lengthUnit: "in", cordWidth: "3" });
    expect(parseSettings(serialiseSettings(s), FIELDS)).toEqual(s);
    expect(serialiseSettings(DEFAULT_SETTINGS)).toBe("{}");
  });

  it("anything garbled or unknown is the default, never an error", () => {
    for (const raw of [null, "", "not json", "[]", "null", "42", '{"theme": 3}', '{"theme": "blue", "grid": "off", "zzz": "1"}']) {
      const s = parseSettings(raw, FIELDS);
      expect(s.theme).toBe("system");
    }
    expect(parseSettings('{"theme": "blue", "grid": "off"}', FIELDS).grid).toBe("off");
  });

  it("keeps them in storage, and works with storage refused or absent", () => {
    const m = new Memory();
    expect(saveSettings(m, { ...DEFAULT_SETTINGS, edges: "off" })).toBe(true);
    expect(m.getItem(SETTINGS_KEY)).toBe('{"edges":"off"}');
    expect(loadSettings(m, FIELDS).edges).toBe("off");
    expect(saveSettings(refusing, { ...DEFAULT_SETTINGS, edges: "off" })).toBe(false);
    expect(loadSettings(refusing, FIELDS)).toEqual(DEFAULT_SETTINGS);
    expect(saveSettings(null, DEFAULT_SETTINGS)).toBe(false);
    expect(loadSettings(null, FIELDS)).toEqual(DEFAULT_SETTINGS);
  });
});

describe("what system means", () => {
  it("the theme: the choice; else the address's (the VS Code editor's); else the system's", () => {
    expect(resolveTheme("light", "dark", true)).toBe("light");
    expect(resolveTheme("dark", "light", false)).toBe("dark");
    expect(resolveTheme("system", "light", true)).toBe("light");
    expect(resolveTheme("system", null, true)).toBe("dark");
    expect(resolveTheme("system", null, false)).toBe("light");
  });

  it("motion: the choice, else the system's", () => {
    expect(resolveReduced("reduce", false)).toBe(true);
    expect(resolveReduced("full", true)).toBe(false);
    expect(resolveReduced("system", true)).toBe(true);
    expect(resolveReduced("system", false)).toBe(false);
  });
});

// Rung B.3: the mouse's scheme in the View group, 1.4.1's the default.
describe("the mouse setting (B.3)", () => {
  const f = FIELDS.find((x) => x.id === "mouse")!;
  it("offers Involve's bindings, the default, and Fusion 360's", () => {
    expect(f.group).toBe("View");
    expect(DEFAULT_SETTINGS.mouse).toBe("involve");
    expect(f.options).toEqual([
      { value: "involve", label: CAMERA_SCHEMES.involve.label },
      { value: "fusion", label: CAMERA_SCHEMES.fusion.label },
    ]);
  });
  it("says every binding of each, in keys.ts's words", () => {
    expect(f.help).toContain(bindingsText("involve"));
    expect(f.help).toContain(bindingsText("fusion"));
    expect(f.help).toContain(touchText());
  });
  it("is kept only when changed, and read back", () => {
    expect(serialiseSettings({ ...DEFAULT_SETTINGS })).toBe("{}");
    const s = { ...DEFAULT_SETTINGS, mouse: "fusion" as const };
    expect(serialiseSettings(s)).toBe('{"mouse":"fusion"}');
    expect(parseSettings(serialiseSettings(s), FIELDS).mouse).toBe("fusion");
    expect(parseSettings('{"mouse": "blender"}', FIELDS).mouse).toBe("involve");
  });
});

// rung F.7: the width control reads an explicit factor over the true size
describe("the width control's words", () => {
  it("reads drawn N× its diameter, 1× by default, and the setting's choices say the same", () => {
    expect(widthLabel("1")).toBe("drawn 1× its diameter");
    expect(widthLabel(1.5)).toBe("drawn 1.5× its diameter");
    expect(DEFAULT_SETTINGS.cordWidth).toBe("1");
    const f = FIELDS.find((x) => x.id === "cordWidth")!;
    expect(f.options.map((o) => o.value)).toEqual(CORD_WIDTHS);
    expect(f.options.map((o) => o.label)).toEqual(CORD_WIDTHS.map((v) => `drawn ${v}× its diameter`));
  });
});

// rung F.9: the cables' colouring, a control a run opens with
describe("the cables' colouring", () => {
  it("opens by tension; its choices are the two the viewer draws; a stored scene choice is kept and anything else is the default", () => {
    expect(DEFAULT_SETTINGS.cableColours).toBe("tension");
    const f = FIELDS.find((x) => x.id === "cableColours")!;
    expect(f.group).toBe("Controls open with");
    expect(f.options.map((o) => o.value)).toEqual(["tension", "scene"]);
    expect(f.help).toBe(CABLE_COLOURING_HELP);
    expect(parseSettings('{"cableColours":"scene"}', FIELDS).cableColours).toBe("scene");
    expect(parseSettings('{"cableColours":"rainbow"}', FIELDS).cableColours).toBe("tension");
    expect(serialiseSettings({ ...DEFAULT_SETTINGS, cableColours: "scene" })).toBe('{"cableColours":"scene"}');
  });
});

// rung AH.7 (ruling Q3 (a)): "Parts drawn", beside "Cable colours" and kept
// as it is
describe("the parts drawn", () => {
  it("opens as the scene says; its two choices; right after the cables' colours; a stored choice kept and anything else the default", () => {
    expect(DEFAULT_SETTINGS.partsDrawn).toBe("scene");
    const f = FIELDS.find((x) => x.id === "partsDrawn")!;
    expect(f.group).toBe("Controls open with");
    expect(f.label).toBe("Parts drawn");
    expect(f.options).toEqual([{ value: "scene", label: "As the scene says" }, { value: "rule", label: "As the rule sizes" }]);
    expect(f.help).toBe(PARTS_DRAWN_HELP);
    const ids = FIELDS.map((x) => x.id);
    expect(ids.indexOf("partsDrawn")).toBe(ids.indexOf("cableColours") + 1);
    expect(parseSettings('{"partsDrawn":"rule"}', FIELDS).partsDrawn).toBe("rule");
    expect(parseSettings('{"partsDrawn":"huge"}', FIELDS).partsDrawn).toBe("scene");
    // kept only when it is not the default: a store written before 1.23.0 reads the same
    expect(serialiseSettings({ ...DEFAULT_SETTINGS, partsDrawn: "rule" })).toBe('{"partsDrawn":"rule"}');
    expect(serialiseSettings(DEFAULT_SETTINGS)).toBe("{}");
  });
});
