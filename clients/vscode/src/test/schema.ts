// A validator for the subset of JSON Schema 2020-12 that Involve's scene
// schema (docs/scene.schema.json) uses, for the node test of the schema the
// extension ships (rung AN.7). VS Code's own validator is not available
// under plain node and the client takes no runtime dependency, so this
// mirrors the Rust side's `validate` (crates/scene/src/schema.rs): the same
// keywords, the same paths (`$.bodies[2].name`), the same pattern subset.
// A keyword outside KEYWORDS is refused - both by `unreadKeywords`, which
// walks the whole schema, and as a breach while validating - so the
// generator cannot write a keyword this validator silently skips.
//
// Numbers: JSON.parse reads `1` and `1.0` alike, which is 2020-12's rule
// anyway (`integer` is a number with no fraction; `enum` compares numbers by
// value), so the Rust side's int/float split changes nothing here.

export type Json = null | boolean | number | string | Json[] | { [k: string]: Json };

/** The keywords read: the annotations, the assertions and the applicators. */
export const KEYWORDS: readonly string[] = [
  "$schema",
  "$comment",
  "title",
  "description",
  "default",
  "type",
  "enum",
  "properties",
  "required",
  "additionalProperties",
  "items",
  "prefixItems",
  "minItems",
  "maxItems",
  "minimum",
  "maximum",
  "exclusiveMinimum",
  "exclusiveMaximum",
  "anyOf",
  "pattern",
  "dependentRequired",
];

export interface Breach {
  path: string;
  message: string;
}

function isObject(v: Json | undefined): v is { [k: string]: Json } {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function brief(v: Json): string {
  const t = JSON.stringify(v);
  return t.length > 60 ? t.slice(0, 57) + "..." : t;
}

function isType(v: Json, ty: string): boolean {
  switch (ty) {
    case "null":
      return v === null;
    case "boolean":
      return typeof v === "boolean";
    case "string":
      return typeof v === "string";
    case "array":
      return Array.isArray(v);
    case "object":
      return isObject(v);
    case "number":
      return typeof v === "number" && Number.isFinite(v);
    case "integer":
      return typeof v === "number" && Number.isInteger(v);
    default:
      return false;
  }
}

/** JSON equality as 2020-12 has it (object keys in any order). */
function same(a: Json, b: Json): boolean {
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => same(x, b[i]));
  }
  if (isObject(a) || isObject(b)) {
    if (!isObject(a) || !isObject(b)) return false;
    const ka = Object.keys(a);
    return ka.length === Object.keys(b).length && ka.every((k) => Object.hasOwn(b, k) && same(a[k], b[k]));
  }
  return a === b;
}

/**
 * The patterns read, as the Rust side's `Pattern`: `^`, then literal
 * characters and classes without escapes or negation (`[0-9a-f]`), each
 * optionally `{n}` times, then `$`. Anything else is outside the subset
 * (undefined), so a richer pattern cannot pass unread.
 */
export function parsePattern(text: string): RegExp | undefined {
  if (!text.startsWith("^") || !text.endsWith("$") || text.length < 2) return undefined;
  const body = [...text.slice(1, -1)];
  let i = 0;
  while (i < body.length) {
    const c = body[i++];
    if (c === "[") {
      let ranges = 0;
      for (;;) {
        const a = body[i++];
        if (a === undefined) return undefined;
        if (a === "]") break;
        if (a === "\\" || a === "^" || a === "[") return undefined;
        if (body[i] === "-") {
          const b = body[i + 1];
          if (b === undefined || b === "]" || b < a) return undefined;
          i += 2;
        }
        ranges++;
      }
      if (ranges === 0) return undefined;
    } else if ("\\.*+?()|{}]^$".includes(c)) {
      return undefined;
    }
    if (body[i] === "{") {
      const close = body.indexOf("}", i);
      if (close < 0 || !/^[0-9]+$/.test(body.slice(i + 1, close).join(""))) return undefined;
      i = close + 1;
    }
  }
  // In the subset JavaScript's RegExp reads the text as the Rust side does.
  return new RegExp(text, "u");
}

/**
 * Every keyword in `schema` (anywhere: in every branch, taken or not) that
 * KEYWORDS does not list, with where it is, and every pattern outside the
 * subset.
 */
export function unreadKeywords(schema: Json, at = "#"): string[] {
  const out: string[] = [];
  if (typeof schema === "boolean") return out;
  if (!isObject(schema)) return [`${at}: a schema is an object or a boolean`];
  for (const [k, rule] of Object.entries(schema)) {
    if (!KEYWORDS.includes(k)) {
      out.push(`${at}/${k}`);
      continue;
    }
    if (k === "properties" && isObject(rule)) {
      for (const [n, sub] of Object.entries(rule)) out.push(...unreadKeywords(sub, `${at}/properties/${n}`));
    } else if ((k === "items" || k === "additionalProperties") && rule !== undefined) {
      out.push(...unreadKeywords(rule, `${at}/${k}`));
    } else if ((k === "prefixItems" || k === "anyOf") && Array.isArray(rule)) {
      rule.forEach((sub, i) => out.push(...unreadKeywords(sub, `${at}/${k}/${i}`)));
    } else if (k === "pattern" && (typeof rule !== "string" || !parsePattern(rule))) {
      out.push(`${at}/pattern ${JSON.stringify(rule)} (outside the pattern subset)`);
    }
  }
  return out;
}

/** `value` checked against `schema`: every breach, or none. */
export function validate(schema: Json, value: Json): Breach[] {
  const out: Breach[] = [];
  walk(schema, value, "$", out);
  return out;
}

function walk(schema: Json, value: Json, path: string, out: Breach[]): void {
  const breach = (p: string, message: string) => out.push({ path: p, message });
  if (schema === true) return;
  if (schema === false) {
    breach(path, "no value is allowed here");
    return;
  }
  if (!isObject(schema)) {
    breach("$", `a schema is an object or a boolean, not ${brief(schema)}`);
    return;
  }
  for (const [k, rule] of Object.entries(schema)) {
    switch (k) {
      case "$schema":
      case "$comment":
      case "title":
      case "description":
      case "default":
        break;
      case "type": {
        const types = typeof rule === "string" ? [rule] : Array.isArray(rule) ? rule.filter((t): t is string => typeof t === "string") : [];
        if (!types.some((t) => isType(value, t))) breach(path, `expected ${types.join(" or ")}; found ${brief(value)}`);
        break;
      }
      case "enum":
        if (!Array.isArray(rule)) breach("$", "enum is not an array");
        else if (!rule.some((c) => same(c, value)))
          breach(path, `expected one of ${rule.map((c) => JSON.stringify(c)).join(", ")}; found ${brief(value)}`);
        break;
      case "minimum":
      case "maximum":
      case "exclusiveMinimum":
      case "exclusiveMaximum": {
        if (typeof rule !== "number") {
          breach("$", `${k} is not a number`);
          break;
        }
        if (typeof value !== "number") break;
        const [ok, words] =
          k === "minimum" ? [value >= rule, ">="] : k === "maximum" ? [value <= rule, "<="] : k === "exclusiveMinimum" ? [value > rule, ">"] : [value < rule, "<"];
        if (!ok) breach(path, `expected a number ${words} ${rule}; found ${brief(value)}`);
        break;
      }
      case "pattern": {
        const re = typeof rule === "string" ? parsePattern(rule) : undefined;
        if (!re) breach("$", `pattern ${brief(rule)} is outside the subset read`);
        else if (typeof value === "string" && !re.test(value))
          breach(path, `expected a string matching ${brief(rule)}; found ${brief(value)}`);
        break;
      }
      case "minItems":
      case "maxItems": {
        if (typeof rule !== "number" || !Number.isInteger(rule) || rule < 0) {
          breach("$", `${k} is not a count`);
          break;
        }
        if (!Array.isArray(value)) break;
        const ok = k === "minItems" ? value.length >= rule : value.length <= rule;
        if (!ok) breach(path, `expected ${k === "minItems" ? "at least" : "at most"} ${rule} items; found ${value.length}`);
        break;
      }
      case "required":
        if (!Array.isArray(rule)) breach("$", "required is not an array");
        else if (isObject(value))
          for (const n of rule) if (typeof n === "string" && !Object.hasOwn(value, n)) breach(`${path}.${n}`, "required, and not given");
        break;
      case "dependentRequired":
        if (!isObject(rule)) breach("$", "dependentRequired is not an object");
        else if (isObject(value))
          for (const [given, needs] of Object.entries(rule)) {
            if (!Object.hasOwn(value, given) || !Array.isArray(needs)) continue;
            for (const n of needs)
              if (typeof n === "string" && !Object.hasOwn(value, n)) breach(`${path}.${n}`, `required beside \`${given}\`, and not given`);
          }
        break;
      case "properties":
      case "additionalProperties":
      case "items":
      case "prefixItems":
      case "anyOf":
        break; // the applicators, below, after the assertions on this value
      default:
        breach("$", `the keyword ${JSON.stringify(k)} is outside the subset read`);
    }
  }
  const props = isObject(schema.properties) ? schema.properties : undefined;
  if (isObject(value)) {
    if (props)
      for (const [name, sub] of Object.entries(props)) if (Object.hasOwn(value, name)) walk(sub, value[name], `${path}.${name}`, out);
    const extra = schema.additionalProperties;
    if (extra !== undefined)
      for (const [name, v] of Object.entries(value)) {
        if (props && Object.hasOwn(props, name)) continue;
        if (extra === false)
          breach(`${path}.${name}`, `not a field of this object; expected one of ${Object.keys(props ?? {}).join(", ")}`);
        else walk(extra, v, `${path}.${name}`, out);
      }
  }
  if (Array.isArray(value)) {
    const prefix = Array.isArray(schema.prefixItems) ? schema.prefixItems : [];
    prefix.forEach((sub, i) => {
      if (i < value.length) walk(sub, value[i], `${path}[${i}]`, out);
    });
    if (schema.items !== undefined)
      for (let i = prefix.length; i < value.length; i++) walk(schema.items, value[i], `${path}[${i}]`, out);
  }
  if (schema.anyOf !== undefined) {
    if (!Array.isArray(schema.anyOf)) {
      breach("$", "anyOf is not an array");
      return;
    }
    const all: Breach[] = [];
    for (const b of schema.anyOf) {
      const mine: Breach[] = [];
      walk(b, value, path, mine);
      if (mine.length === 0) return;
      all.push(...mine);
    }
    breach(path, `matches none of its forms (${all.map((b) => b.message).join("; ")})`);
  }
}
