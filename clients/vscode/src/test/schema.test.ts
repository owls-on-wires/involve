// The scene schema the extension ships (rung AN.7), under plain Node
// (`npm test`): out/scene.schema.json - what `jsonValidation` points the
// editor at - is docs/scene.schema.json byte for byte, it takes every scene
// of docs/examples/, and it refuses the old layout and a scene broken in a
// few ways, naming the path. VS Code's validator is not available here, so
// ./schema is a validator for the keywords the schema uses; a keyword it
// does not read fails the test, so the schema cannot outgrow it unseen.

import { test } from "node:test";
import * as assert from "node:assert/strict";
import * as fs from "fs";
import * as path from "path";
import { Breach, Json, KEYWORDS, parsePattern, unreadKeywords, validate } from "./schema";

// out/test/ at run time: the package's root is two up, the repository's four.
const pkg = path.resolve(__dirname, "..", "..");
const repo = path.resolve(pkg, "..", "..");
const shipped = path.join(pkg, "out", "scene.schema.json");
const source = path.join(repo, "docs", "scene.schema.json");
const examples = path.join(repo, "docs", "examples");

function readJson(file: string): Json {
  return JSON.parse(fs.readFileSync(file, "utf8")) as Json;
}

function schema(): Json {
  return readJson(shipped);
}

function scene(): { [k: string]: Json } {
  return readJson(path.join(examples, "3-capstan", "scene.json")) as { [k: string]: Json };
}

function show(breaches: Breach[]): string {
  return breaches.map((b) => `${b.path}: ${b.message}`).join("\n");
}

/** `value` refused, with a breach at `where` (the path, exactly). */
function refusedAt(value: Json, where: string): void {
  const breaches = validate(schema(), value);
  assert.ok(breaches.length > 0, `expected a breach at ${where}; the schema took it`);
  assert.ok(
    breaches.some((b) => b.path === where),
    `expected a breach at ${where}; found:\n${show(breaches)}`,
  );
}

test("the shipped schema is docs/scene.schema.json byte for byte", () => {
  assert.ok(fs.existsSync(shipped), `${shipped} is missing: run npm run compile`);
  assert.ok(fs.readFileSync(shipped).equals(fs.readFileSync(source)), `${shipped} differs from ${source}: run npm run compile`);
});

test("the schema uses only the keywords the validator reads", () => {
  assert.deepEqual(unreadKeywords(schema()), []);
});

test("the validator reads its keywords as 2020-12 does", () => {
  // Small schemas of each keyword, so a validator that took everything
  // could not pass the scene tests below by accident.
  const s: Json = {
    type: "object",
    required: ["n"],
    dependentRequired: { u: ["v"] },
    additionalProperties: false,
    properties: {
      n: { type: "integer", minimum: 1, maximum: 3 },
      x: { type: "number", exclusiveMinimum: 0, exclusiveMaximum: 1 },
      c: { type: "string", pattern: "^#[0-9a-fA-F]{6}$" },
      e: { enum: ["a", 2, null] },
      v3: { type: "array", prefixItems: [{ type: "string" }], items: { type: "number" }, minItems: 2, maxItems: 3 },
      o: { anyOf: [{ type: "null" }, { type: "boolean" }] },
      u: {},
      v: {},
    },
  };
  assert.deepEqual(validate(s, { n: 2, x: 0.5, c: "#00aaFF", e: 2.0, v3: ["a", 1, 2], o: null, u: 1, v: 1 }), []);
  assert.deepEqual(validate(s, { n: 2.0 }), [], "2.0 is an integer in 2020-12");
  const at = (v: Json) => validate(s, v).map((b) => b.path);
  assert.deepEqual(at({}), ["$.n"]);
  assert.deepEqual(at({ n: 1.5 }), ["$.n"]);
  assert.deepEqual(at({ n: 4 }), ["$.n"]);
  assert.deepEqual(at({ n: 1, x: 0 }), ["$.x"]);
  assert.deepEqual(at({ n: 1, x: 1 }), ["$.x"]);
  assert.deepEqual(at({ n: 1, c: "#00aaF" }), ["$.c"]);
  assert.deepEqual(at({ n: 1, c: "#00aaFG" }), ["$.c"]);
  assert.deepEqual(at({ n: 1, e: "b" }), ["$.e"]);
  assert.deepEqual(at({ n: 1, v3: [1, 1] }), ["$.v3[0]"]);
  assert.deepEqual(at({ n: 1, v3: ["a", "b"] }), ["$.v3[1]"]);
  assert.deepEqual(at({ n: 1, v3: ["a"] }), ["$.v3"]);
  assert.deepEqual(at({ n: 1, v3: ["a", 1, 2, 3] }), ["$.v3"]);
  assert.deepEqual(at({ n: 1, o: 0 }), ["$.o"]);
  assert.deepEqual(at({ n: 1, u: 1 }), ["$.v"]);
  assert.deepEqual(at({ n: 1, z: 1 }), ["$.z"]);
  assert.deepEqual(at({ n: 1, toString: 1 }), ["$.toString"]);
  // a keyword outside the subset is refused, where it is and as a breach
  assert.deepEqual(unreadKeywords({ anyOf: [{ const: 1 }] }), ["#/anyOf/0/const"]);
  assert.equal(validate({ const: 1 }, 1)[0].path, "$");
  assert.equal(parsePattern("^[a-z]+$"), undefined);
  assert.equal(parsePattern("^\\d{2}$"), undefined);
  assert.ok(KEYWORDS.includes("anyOf"));
});

test("every docs/examples scene is valid, the capstan's among them", () => {
  const dirs = fs.readdirSync(examples).filter((d) => fs.existsSync(path.join(examples, d, "scene.json")));
  assert.ok(dirs.includes("3-capstan"), "docs/examples/3-capstan/scene.json is missing");
  const s = schema();
  for (const d of dirs.sort()) {
    const breaches = validate(s, readJson(path.join(examples, d, "scene.json")));
    assert.deepEqual(breaches, [], `docs/examples/${d}/scene.json:\n${show(breaches)}`);
  }
});

// the version is the capstan's own, as Involve wrote it (not typed here): the schema takes it
// alone, and the one before it is refused
test("a scene of the version before the capstan's is refused: the schema takes that one only", () => {
  const v = scene().involve_scene as number;
  assert.equal(typeof v, "number");
  const versions = (schema() as { properties: { involve_scene: { enum: Json[] } } }).properties.involve_scene.enum;
  assert.deepEqual(versions, [v]);
  refusedAt({ ...scene(), involve_scene: v - 1 }, "$.involve_scene");
});

test("the old layout's tendons section is refused", () => {
  refusedAt({ ...scene(), tendons: { cables: [] } }, "$.tendons");
});

test("an unknown top-level field is refused", () => {
  refusedAt({ ...scene(), no_such_field: 1 }, "$.no_such_field");
});

test("a body without its name is refused", () => {
  const s = scene();
  const bodies = s.bodies as { [k: string]: Json }[];
  assert.ok(Array.isArray(bodies) && "name" in bodies[0], "the capstan's first body has a name");
  const { name: _name, ...nameless } = bodies[0];
  refusedAt({ ...s, bodies: [nameless, ...bodies.slice(1)] }, "$.bodies[0].name");
});
