//! The scene format as a JSON Schema (rung AK.8 of 1.25.0, the batch's
//! item 7): [`text`] writes a JSON Schema 2020-12 document from the same
//! tables `docs/scene-format.md` is written from - [`format::FIELDS`] and
//! [`format::SECTIONS`], the reader's defaults (`normalize`'s tables) and
//! [`crate::validate::LIMITS`] - so the schema cannot say what the reader does not.
//! `involve schema` prints it and `tools/gen_format_docs.sh` writes it to
//! `docs/scene.schema.json`, where a test (`crates/involve/tests/docs.rs`)
//! holds the file to this output.  An editor reads it for completion and
//! for validation before a run (the VS Code extension's `jsonValidation`).
//!
//! The schema is a sound over-approximation of the reader: whatever it
//! refuses the reader refuses (`crate::format`'s tests probe every bound and
//! every required field both ways, and set each field of the every-field
//! scene, and each key of every docs example, to null, booleans, numbers,
//! strings, lists and an object), and every scene the reader takes it
//! takes (`crates/scene/tests/schema.rs`, `crates/involve/tests/schema.rs`).
//! The forms the reader takes beyond a field's documented type - a switch
//! read by its truth ([`TRUTH_READ`]), a falsy value read as the field left
//! out ([`LEFT_OUT_AS`]), `true` as version 1 ([`VERSION_ALIASES`]) - the
//! schema takes too (attempt 2 of the rung, after its verifier found
//! attempt 1's schema refusing `"design_check": 1`, which `involve check`
//! runs).
//! What it does not express stays the reader's: the rules between fields
//! (a parent chain's depth, two axes across each other, a pin's two points
//! meeting, which fields a body's kind needs), named in each field's
//! description, and the relational limits [`RELATIONAL`] lists.
//!
//! Each field's type is parsed from its `ty` words ([`parse_type`]): the
//! alternatives split at `, ` and ` or ` outside brackets, parentheses and
//! quotes, each a JSON literal (`"right"`, `null`, `-1`) or a base phrase
//! (`number`, `[x, y, z]`, `[[t, q], ...]`, ...) with an optional unit in
//! parentheses.  Words it does not know are an error, which a test runs on
//! every row, so a new type phrase cannot enter the table without a
//! mapping.  Each of a field's limits is taken by exactly one route
//! ([`routes`]): the field's own numbers, a table's column ([`COLUMNS`]), a
//! list's length ([`COUNTS`]), a switch's type, or [`RELATIONAL`].
//!
//! [`validate`] is Involve's own validator for exactly the keywords this
//! module writes ([`KEYWORDS`]; the owner's ruling Q7 (a): no dependency),
//! refusing a schema with any other, so the generator cannot drift past
//! what is checked.

use std::fmt::Write as _;

use crate::format::{self, FIELDS, Field, Need, SECTIONS, name_of, section_of};
use crate::json::{DumpOptions, Json, dumps, loads};
use crate::legacy::normalize;
use crate::validate::Limit;

/// The dialect the document declares (`$schema`): an identifier, never
/// fetched.
pub const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// The keywords [`text`] writes and [`validate`] reads; any other in a
/// schema is refused by [`validate`].  The annotations (`$schema`,
/// `$comment`, `title`, `description`, `default`) are read and not judged.
pub const KEYWORDS: &[&str] = &[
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

/// The limits on a size, not on each signed component or value: a
/// direction's or a quaternion's length, a coupling ratio's `|r|` (the
/// reader's `check_size`).  The schema bounds each component, or the value,
/// by the size's top, `|c| <= size <= hi`; the size's bottom (a vector too
/// short, a ratio too near 0) is the reader's: the schema has no norm and
/// no gap in a range.
pub const NORMS: &[&str] = &["DIRECTION", "QUATERNION", "RATIO"];

/// The limits that hold a relation between fields, which a JSON Schema does
/// not express: (the field, the limit, why).  They stay the reader's.
pub const RELATIONAL: &[(&str, &str, &str)] = &[
    (
        "bodies[].parent",
        "CHAIN",
        "the depth of the chain of parents, a walk over other bodies",
    ),
    (
        "bodies[].axis_b",
        "AXES_PARALLEL",
        "the angle between `axis_a` and `axis_b`",
    ),
    (
        "scenario.contacts[].guide_b",
        "AXES_PARALLEL",
        "the angle between two guides' axes, on two bodies at the scene's pose",
    ),
    (
        "scenario.contacts[].guide_b",
        "CLEARANCE",
        "the difference of two guides' radii",
    ),
    (
        "tendons.pins[].point_a",
        "PIN_GAP",
        "the distance between two points on two bodies at the scene's pose",
    ),
    (
        "tendons.pins[].point_b",
        "PIN_GAP",
        "the distance between two points on two bodies at the scene's pose",
    ),
    (
        "tendons.slots[].point_a",
        "PIN_GAP",
        "the distance from a point to a line on another body at the scene's pose",
    ),
];

/// The limits on a list's length: (the field, the limit).  The bottom is
/// `minItems`, the top `maxItems` (PINS bounds the pins and the slots
/// together; each list alone is within it).
pub const COUNTS: &[(&str, &str)] = &[
    ("tendons.laws[].profile", "LAW_ROWS"),
    ("tendons.forces[].table", "FORCE_TABLE_ROWS"),
    ("tendons.pins", "PINS"),
    ("tendons.slots", "PINS"),
];

/// The tables whose columns have different bounds: (the field, the limits
/// of its plain number where its type also takes one, each column's
/// limits).  A table not listed bounds every number column by all its
/// field's limits (a list of points, a law's profile, the friction table's
/// coefficient).
pub type Columns = (
    &'static str,
    &'static [&'static str],
    &'static [&'static [&'static str]],
);

/// See [`Columns`].
pub const COLUMNS: &[Columns] = &[
    (
        "cables[].pretension",
        &["TENSION"],
        &[&["LENGTH"], &["TENSION"]],
    ),
    ("drives[].angle", &[], &[&["TABLE_TIME"], &["DRIVE_VALUE"]]),
    ("drives[].duty", &[], &[&["TABLE_TIME"], &["DUTY"]]),
    (
        "scenario.loads[].force",
        &[],
        &[&["TABLE_TIME"], &["FORCE"], &["FORCE"], &["FORCE"]],
    ),
    (
        "tendons.joints[].duty_cap",
        &[],
        &[&["DRIVE_VALUE"], &["DUTY_CAP"], &["DUTY_CAP"]],
    ),
    (
        "tendons.forces[].table",
        &[],
        &[&["LENGTH"], &["MAGNET_FORCE"]],
    ),
];

/// The objects whose fields the reader closes (`validate::RULES`'
/// fourth: a field the format does not have is refused there); every
/// other object keeps a field it does not read.  A test adds an unknown
/// field to each object of the every-field scene and holds the reader's
/// verdict to this list.
pub const CLOSED: &[&str] = &[
    "bodies[]",
    "bodies[].shape",
    "bodies[].shape.offset",
    "cables[]",
    "drives[]",
    "scenario",
    "scenario.contacts[]",
    "solver",
    "tendons",
    "tendons.cables[]",
    "tendons.cables[].nodes[]",
    "tendons.cables[].nodes[].bears_on[]",
    "tendons.cables[].nodes[].twist",
    "tendons.cables[].nodes[].twist.bears_on[]",
    "tendons.joints[]",
    "tendons.joints[].pin",
    "tendons.springs[]",
    "tendons.couplings[]",
    "tendons.pins[]",
    "tendons.slots[]",
    "tendons.laws[]",
    "tendons.forces[]",
    "tendons.settings",
];

/// The objects whose required fields depend on a discriminator: (the
/// object, its discriminating field, each value with the fields required on
/// it).  A [`Need::Required`] field of such an object listed under a value
/// is required on that value only (the reader's `parse_guide`, its node and
/// shape readers); the schema writes one `anyOf` branch a value.  A dotted
/// name (`twist.radius`) is a field of an object under it, required there
/// when that object is given on that value.  A test
/// holds each list to the reader (each field removed from an object of that
/// value is refused by both), and every value of the discriminator's type is
/// listed.
pub type Kinded = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
);

/// See [`Kinded`].
pub const KINDED: &[Kinded] = &[
    (
        "bodies[].guides[]",
        "kind",
        &[
            ("cylinder", &["axis", "radius", "z0", "z1"]),
            ("bore", &["axis", "radius", "z0", "z1"]),
            // a straight edge's (`radius_major` 0) z0 and z1 are the reader's
            ("edge", &["axis", "radius_major", "radius_minor"]),
            (
                "helix",
                &[
                    "axis",
                    "radius",
                    "groove_radius",
                    "z0",
                    "z1",
                    "pitch",
                    "extent",
                ],
            ),
            ("aperture", &["normal", "radius"]),
            ("face", &["normal"]),
            ("rim", &["axis", "radius", "surface"]),
        ],
    ),
    (
        "bodies[].guides[].surface",
        "type",
        &[("plane", &["normal"]), ("cylinder", &["axis", "radius"])],
    ),
    (
        "bodies[].shape",
        "type",
        &[("box", &["size"]), ("cylinder", &["radius", "length"])],
    ),
    (
        "tendons.cables[].nodes[]",
        "type",
        &[
            // a twist on an `end` gives its cylinder; a runner's is its guide's
            ("end", &["twist.radius", "twist.axis"]),
            ("via", &[]),
            ("wrap", &["axis", "radius"]),
            ("drum", &["axis", "radius", "wound"]),
            ("runner", &["guide"]),
        ],
    ),
];

/// The fields required when another is given (`dependentRequired`): (the
/// object, the field, the fields it needs).  A face with a `u` is a
/// rectangle and gives its four sides.
pub const DEPENDENT: &[(&str, &str, &[&str])] =
    &[("bodies[].guides[]", "u", &["u0", "u1", "v0", "v1"])];

/// The switches the reader reads by their truth (`boolean` in
/// `model.rs`, `is_none_or(Json::truthy)` for `route_check`, both Python's
/// `if x:`): any value is taken, null, `false`, `0`, `""`, `[]` and `{}`
/// read as false and every other as true.  Their schema asserts no type
/// (attempt 2 of rung AK.8: attempt 1's `boolean` refused `"design_check":
/// 1`, which `involve check` runs); the description says the format's
/// words.  The boolean fields not listed (`closed`, `teeth`, `strict`) the
/// reader holds to a boolean.  A test holds the list to the reader both
/// ways: each listed field takes every probe form, and each boolean field
/// not listed refuses a string.
pub const TRUTH_READ: &[&str] = &[
    "design_check",
    "bodies[].wrap",
    "cables[].particles",
    "solver.lay_forces",
    "solver.crease",
    "solver.wrap",
    "tendons.joints[].friction",
    "tendons.settings.route_check",
];

/// The values the reader reads as the field left out, beyond its type's
/// own (`null` where the type words say `or null`): (the field, the values
/// as JSON text).  A section's list takes null as empty, and `acknowledged`
/// (`as_list`) an empty string or object; a number read through `or_zero`
/// (Python's `x or 0`), a parent through `string_opt`, a crest or a
/// `noback` through their truth, take the falsy values listed.  The schema writes each as one
/// more `enum` branch (attempt 2 of rung AK.8, its verifier's finding).
/// A test holds each listed value to the reader (taken at the field), and
/// the probe `the_schema_refuses_no_value_the_reader_takes` finds any the
/// list is missing.
pub const LEFT_OUT_AS: &[(&str, &[&str])] = &[
    ("acknowledged", &["\"\"", "{}"]),
    ("bodies[].parent", &["null"]),
    ("bodies[].guides", &["null"]),
    ("bodies[].guides[].crest", &["false", "\"\"", "[]", "{}"]),
    ("scenario.loads", &["null"]),
    ("scenario.stops", &["null"]),
    ("scenario.contacts", &["null"]),
    // rung AN.4: the cords' list may be left out, and like every other list of the section a
    // null reads as left out
    ("tendons.cables", &["null"]),
    ("tendons.joints", &["null"]),
    ("tendons.springs", &["null"]),
    ("tendons.couplings", &["null"]),
    ("tendons.pins", &["null"]),
    ("tendons.slots", &["null"]),
    ("tendons.laws", &["null"]),
    ("tendons.forces", &["null"]),
    (
        "tendons.cables[].pretension",
        &["null", "false", "\"\"", "{}"],
    ),
    (
        "tendons.cables[].slack",
        &["null", "false", "\"\"", "[]", "{}"],
    ),
    (
        "tendons.joints[].drag",
        &["null", "false", "\"\"", "[]", "{}"],
    ),
    (
        "tendons.joints[].radius",
        &["null", "false", "\"\"", "[]", "{}"],
    ),
    ("tendons.joints[].noback", &["false"]),
];

/// The values the reader takes as a version beside [`crate::READ_VERSIONS`]:
/// `true`, which `normalize::version` reads as 1 (Python's `True == 1`).
pub const VERSION_ALIASES: &[&str] = &["true"];

/// A column of a table's rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    /// A number.
    Number,
    /// A name (a friction row's materials).
    Name,
}

/// A base phrase of a field's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    /// `number`.
    Number,
    /// `integer`: a whole number (a float with no fraction too).
    Integer,
    /// `boolean`.
    Boolean,
    /// `string`.
    String,
    /// `string "#rrggbb"`: a colour.
    Color,
    /// `object`: its fields are the section of its path.
    Object,
    /// `list`: items of any type.
    List,
    /// `list of objects`, `[{a, b}, ...]`: its items' fields are the
    /// section of its path with `[]`.
    Objects,
    /// `any`.
    Any,
    /// `[x, y, z]`, `[x, y, z, w]`: so many numbers.
    Vector(usize),
    /// `[T, ...]`: numbers.
    Numbers,
    /// `[[a, b], ...]`: rows of so many columns.
    Rows(Vec<Column>),
    /// `3x3 (or 9 numbers)`: an inertia, three rows of three or nine.
    Inertia,
}

/// One alternative of a field's type.
#[derive(Clone, Debug, PartialEq)]
pub enum Alt {
    /// A JSON value written out (`"right"`, `null`, `-1`).
    Literal(Json),
    /// A base phrase (its unit dropped).
    Base(Base),
}

/// `text` split at `, ` and ` or ` outside brackets, braces, parentheses
/// and quotes.
fn split_alternatives(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let (mut depth, mut quoted, mut start, mut i) = (0i32, false, 0usize, 0usize);
    while i < bytes.len() {
        let b = bytes[i];
        if quoted {
            if b == b'"' {
                quoted = false;
            }
        } else if b == b'"' {
            quoted = true;
        } else if matches!(b, b'[' | b'(' | b'{') {
            depth += 1;
        } else if matches!(b, b']' | b')' | b'}') {
            depth -= 1;
        } else if depth == 0 {
            let rest = &text[i..];
            let sep = if rest.starts_with(", ") {
                2
            } else if rest.starts_with(" or ") {
                4
            } else {
                0
            };
            if sep > 0 {
                out.push(&text[start..i]);
                i += sep;
                start = i;
                continue;
            }
        }
        i += 1;
    }
    out.push(&text[start..]);
    out
}

/// The names of a bracketed list `a, b, c`, if each is a word or words.
fn names(inner: &str) -> Option<Vec<&str>> {
    let v: Vec<&str> = inner.split(", ").collect();
    v.iter()
        .all(|n| {
            !n.is_empty()
                && n.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b' ')
        })
        .then_some(v)
}

/// The base a phrase names, without its unit.
fn base_of(phrase: &str) -> Option<Base> {
    Some(match phrase {
        "number" => Base::Number,
        "integer" => Base::Integer,
        "boolean" => Base::Boolean,
        "string" => Base::String,
        "string \"#rrggbb\"" => Base::Color,
        "object" => Base::Object,
        "list" => Base::List,
        "list of objects" => Base::Objects,
        "any" => Base::Any,
        "3x3 (or 9 numbers)" => Base::Inertia,
        _ => {
            if let Some(inner) = phrase
                .strip_prefix("[{")
                .and_then(|s| s.strip_suffix("}, ...]"))
            {
                names(inner)?;
                Base::Objects
            } else if let Some(inner) = phrase
                .strip_prefix("[[")
                .and_then(|s| s.strip_suffix("], ...]"))
            {
                let cols = names(inner)?
                    .iter()
                    .map(|n| {
                        if *n == "material" {
                            Column::Name
                        } else {
                            Column::Number
                        }
                    })
                    .collect();
                Base::Rows(cols)
            } else if let Some(inner) = phrase
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(", ...]"))
            {
                (names(inner)?.len() == 1).then_some(Base::Numbers)?
            } else if let Some(inner) = phrase.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                Base::Vector(names(inner)?.len())
            } else {
                return None;
            }
        }
    })
}

/// A field's type words parsed: each alternative a literal or a base, a
/// unit in parentheses after a base dropped.  An error names the words no
/// mapping takes.
///
/// # Errors
///
/// The alternative no literal and no base phrase reads.
pub fn parse_type(ty: &str) -> Result<Vec<Alt>, String> {
    split_alternatives(ty)
        .into_iter()
        .map(|alt| {
            let literal = alt.starts_with('"')
                || matches!(alt, "null" | "true" | "false")
                || alt.parse::<f64>().is_ok();
            if literal {
                return loads(alt)
                    .map(Alt::Literal)
                    .map_err(|e| format!("{alt:?} in {ty:?}: {e}"));
            }
            if let Some(b) = base_of(alt) {
                return Ok(Alt::Base(b));
            }
            // a unit: the last parenthesised group, dropped
            if alt.ends_with(')')
                && let Some(open) = alt.rfind(" (")
                && let Some(b) = base_of(&alt[..open])
            {
                return Ok(Alt::Base(b));
            }
            Err(format!(
                "{alt:?} in the type {ty:?} has no mapping (crates/scene/src/schema.rs, base_of)"
            ))
        })
        .collect()
}

/// How one of a field's limits reaches the schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// The field's own numbers: the number, each component of a vector
    /// (a length's top on each, for [`NORMS`]), each item of a list.
    Own,
    /// Column `n` of its table's rows (from 0).
    Column(usize),
    /// The list's length.
    Count,
    /// A switch: the type `boolean` holds it.
    Switch,
    /// An inertia's diagonal.
    Diagonal,
    /// An inertia's products.
    Products,
    /// A relation between fields: the reader's alone.
    Relational,
}

/// Each of `field`'s limits with the route that takes it into the schema.
///
/// # Errors
///
/// A limit no route takes, a type no mapping reads, or a [`COLUMNS`] row
/// whose columns are not its type's.
pub fn routes(field: &Field) -> Result<Vec<(&'static str, Route)>, String> {
    let alts = parse_type(field.ty)?;
    let bases: Vec<&Base> = alts
        .iter()
        .filter_map(|a| match a {
            Alt::Base(b) => Some(b),
            Alt::Literal(_) => None,
        })
        .collect();
    let columns = COLUMNS.iter().find(|(p, _, _)| *p == field.path);
    let mut out = Vec::new();
    for &name in field.limits {
        if RELATIONAL
            .iter()
            .any(|(p, l, _)| *p == field.path && *l == name)
        {
            out.push((name, Route::Relational));
            continue;
        }
        if COUNTS.iter().any(|(p, l)| *p == field.path && *l == name) {
            if !bases
                .iter()
                .any(|b| matches!(b, Base::Objects | Base::List | Base::Rows(_)))
            {
                return Err(format!(
                    "{}: {name} counts a list it does not have",
                    field.path
                ));
            }
            out.push((name, Route::Count));
            continue;
        }
        if let Some((_, scalar, cols)) = columns {
            let Some(Base::Rows(have)) = bases.iter().find(|b| matches!(b, Base::Rows(_))) else {
                return Err(format!(
                    "{}: COLUMNS names a field with no rows",
                    field.path
                ));
            };
            if have.len() != cols.len() {
                return Err(format!(
                    "{}: COLUMNS gives {} columns, its type {}",
                    field.path,
                    cols.len(),
                    have.len()
                ));
            }
            let mut taken = false;
            if scalar.contains(&name) {
                out.push((name, Route::Own));
                taken = true;
            }
            for (i, c) in cols.iter().enumerate() {
                if c.contains(&name) {
                    out.push((name, Route::Column(i)));
                    taken = true;
                }
            }
            if !taken {
                return Err(format!("{}: COLUMNS does not place {name}", field.path));
            }
            continue;
        }
        if bases.contains(&&Base::Inertia) {
            match field.limits.iter().position(|n| *n == name) {
                Some(0) => out.push((name, Route::Diagonal)),
                Some(1) => out.push((name, Route::Products)),
                _ => return Err(format!("{}: an inertia takes two limits", field.path)),
            }
            continue;
        }
        let numeric = bases.iter().any(|b| {
            matches!(
                b,
                Base::Number | Base::Integer | Base::Vector(_) | Base::Numbers | Base::Rows(_)
            )
        });
        if numeric {
            out.push((name, Route::Own));
        } else if bases.iter().all(|b| **b == Base::Boolean) {
            out.push((name, Route::Switch));
        } else {
            return Err(format!(
                "{}: no route takes {name} into a {:?}",
                field.path, field.ty
            ));
        }
    }
    Ok(out)
}

/// The least and the largest value a set of limits admits together (the
/// union of their ranges: several limits on one number are its readings',
/// a joint spring's and a cord spring's, and the schema refuses only what
/// none admits).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    /// The least.
    pub lo: f64,
    /// Whether `lo` itself is refused.
    pub open_lo: bool,
    /// The largest.
    pub hi: f64,
}

/// The [`Range`] of `limits` taken as `own`'s are: a length limit
/// ([`NORMS`]) as `-hi ..= hi` on each component.
#[must_use]
pub fn range_of(limits: &[&Limit], norms: &[bool]) -> Option<Range> {
    let mut r: Option<Range> = None;
    for (l, &norm) in limits.iter().zip(norms) {
        let (lo, open_lo, hi) = if norm {
            (-l.hi, false, l.hi)
        } else {
            (l.lo, l.open_lo, l.hi)
        };
        r = Some(match r {
            None => Range { lo, open_lo, hi },
            Some(x) => Range {
                lo: x.lo.min(lo),
                open_lo: if lo < x.lo {
                    open_lo
                } else if x.lo < lo {
                    x.open_lo
                } else {
                    x.open_lo && open_lo
                },
                hi: x.hi.max(hi),
            },
        });
    }
    r
}

/// The [`Range`] of the named limits, as the schema bounds a number they
/// all bound (none: no range).
#[must_use]
pub fn range_named(names: &[&str]) -> Option<Range> {
    let ls: Vec<&Limit> = names.iter().filter_map(|n| format::limit(n)).collect();
    let norms: Vec<bool> = names.iter().map(|n| NORMS.contains(n)).collect();
    range_of(&ls, &norms)
}

/// A number's value as JSON: an integer when whole and `int` (an
/// integer field's bound, a count), else a float.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a bound of at most 1e9 with no fraction: exact as an i64"
)]
fn num(x: f64, int: bool) -> Json {
    if int && x.fract() == 0.0 && x.abs() < 9e15 {
        Json::Int(x as i64)
    } else {
        Json::Float(x)
    }
}

/// An object from its pairs.
fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// A string.
fn s(x: &str) -> Json {
    Json::Str(x.to_string())
}

/// The bounds of a number `{type, minimum, ...}` within `r`.
fn number(ty: &str, r: Option<Range>) -> Vec<(&'static str, Json)> {
    let int = ty == "integer";
    let mut kv = vec![("type", s(ty))];
    if let Some(r) = r {
        if r.open_lo {
            kv.push(("exclusiveMinimum", num(r.lo, int)));
        } else {
            kv.push(("minimum", num(r.lo, int)));
        }
        kv.push(("maximum", num(r.hi, int)));
    }
    kv
}

/// The pattern of a colour (`read::is_color`): a `#` and six hexadecimal
/// digits.
pub const COLOR_PATTERN: &str = "^#[0-9a-fA-F]{6}$";

/// A field's limit names taken by `route`.
fn taken<'a>(routes: &'a [(&'static str, Route)], route: &Route) -> Vec<&'a str> {
    routes
        .iter()
        .filter(|(_, r)| r == route)
        .map(|(n, _)| *n)
        .collect()
}

/// The schema of one base of `field`.
#[allow(
    clippy::too_many_lines,
    reason = "one base a branch, in Base's order: split, each part would be called once"
)]
fn base_schema(
    field: &Field,
    base: &Base,
    routes: &[(&'static str, Route)],
) -> Result<Json, String> {
    let own = range_named(&taken(routes, &Route::Own));
    let count = range_named(&taken(routes, &Route::Count));
    let with_count = |mut kv: Vec<(&'static str, Json)>| {
        if let Some(c) = count {
            if c.lo > 0.0 {
                kv.push(("minItems", num(c.lo, true)));
            }
            kv.push(("maxItems", num(c.hi, true)));
        }
        kv
    };
    Ok(match base {
        Base::Number => obj(number("number", own)),
        Base::Integer => obj(number("integer", own)),
        Base::Boolean => obj(vec![("type", s("boolean"))]),
        Base::String => obj(vec![("type", s("string"))]),
        Base::Color => obj(vec![("type", s("string")), ("pattern", s(COLOR_PATTERN))]),
        Base::Object => section(field.path)?,
        Base::Objects => obj(with_count(vec![
            ("type", s("array")),
            ("items", section(&format!("{}[]", field.path))?),
        ])),
        Base::List => obj(with_count(vec![("type", s("array"))])),
        Base::Any => obj(vec![]),
        Base::Vector(n) => {
            let n = num(
                f64::from(u32::try_from(*n).map_err(|e| e.to_string())?),
                true,
            );
            obj(vec![
                ("type", s("array")),
                ("items", obj(number("number", own))),
                ("minItems", n.clone()),
                ("maxItems", n),
            ])
        }
        Base::Numbers => obj(with_count(vec![
            ("type", s("array")),
            ("items", obj(number("number", own))),
        ])),
        Base::Rows(cols) => {
            let mut row = Vec::new();
            for (i, c) in cols.iter().enumerate() {
                row.push(match c {
                    Column::Name => obj(vec![("type", s("string"))]),
                    Column::Number => {
                        let r = if COLUMNS.iter().any(|(p, _, _)| *p == field.path) {
                            range_named(&taken(routes, &Route::Column(i)))
                        } else {
                            own
                        };
                        obj(number("number", r))
                    }
                });
            }
            let n = num(
                f64::from(u32::try_from(cols.len()).map_err(|e| e.to_string())?),
                true,
            );
            obj(with_count(vec![
                ("type", s("array")),
                (
                    "items",
                    obj(vec![
                        ("type", s("array")),
                        ("prefixItems", Json::Array(row)),
                        ("items", Json::Bool(false)),
                        ("minItems", n),
                    ]),
                ),
            ]))
        }
        Base::Inertia => {
            let diag = range_named(&taken(routes, &Route::Diagonal));
            let off = range_named(&taken(routes, &Route::Products));
            let cell = |i: usize, j: usize| obj(number("number", if i == j { diag } else { off }));
            let rows: Vec<Json> = (0..3)
                .map(|i| {
                    obj(vec![
                        ("type", s("array")),
                        (
                            "prefixItems",
                            Json::Array((0..3).map(|j| cell(i, j)).collect()),
                        ),
                        ("items", Json::Bool(false)),
                        ("minItems", Json::Int(3)),
                    ])
                })
                .collect();
            let nine: Vec<Json> = (0..9).map(|k| cell(k / 3, k % 3)).collect();
            obj(vec![(
                "anyOf",
                Json::Array(vec![
                    obj(vec![
                        ("type", s("array")),
                        ("prefixItems", Json::Array(rows)),
                        ("items", Json::Bool(false)),
                        ("minItems", Json::Int(3)),
                    ]),
                    obj(vec![
                        ("type", s("array")),
                        ("prefixItems", Json::Array(nine)),
                        ("items", Json::Bool(false)),
                        ("minItems", Json::Int(9)),
                    ]),
                ]),
            )])
        }
    })
}

/// The JSON a field is when left out, if its words are a value of its own
/// schema (a dataclass field's from the reader's table).
fn default_of(field: &Field, schema: &Json) -> Option<Json> {
    let value = match field.need {
        Need::Table => {
            let table = format::table_of(section_of(field.path))?;
            let name = name_of(field.path);
            if normalize::WRITTEN_WHEN_SET.contains(&name) {
                return None;
            }
            let (_, d) = table.iter().find(|(n, _)| *n == name)?;
            let make = (*d)?;
            make()
        }
        Need::Default(words) => loads(words).ok().or_else(|| {
            words
                .split_once(" (")
                .and_then(|(head, _)| loads(head).ok())
        })?,
        _ => return None,
    };
    validate(schema, &value).is_ok().then_some(value)
}

/// Whether a field must be given (a dataclass field the reader's table
/// gives no default and writes always).
fn required(field: &Field) -> bool {
    match field.need {
        Need::Required => true,
        Need::Table => {
            let name = name_of(field.path);
            !normalize::WRITTEN_WHEN_SET.contains(&name)
                && format::table_of(section_of(field.path))
                    .and_then(|t| t.iter().find(|(n, _)| *n == name))
                    .is_some_and(|(_, d)| d.is_none())
        }
        _ => false,
    }
}

/// A field's description: what it is, what it is when left out, and its
/// bounds in words.
fn describe(field: &Field) -> String {
    let mut d = field.doc.to_string();
    let _ = write!(d, " Left out: {}.", format::need_text(field));
    let bounds: Vec<String> = field
        .limits
        .iter()
        .map(|n| match format::limit(n) {
            Some(l) => format!("{n}: {}", l.expected()),
            None => (*n).to_string(),
        })
        .collect();
    if !bounds.is_empty() {
        let _ = write!(d, " Bounds: {}.", bounds.join("; "));
    }
    d
}

/// Whether the reader keeps `field` as it is written, of any type: its
/// words say "kept as read" (the particle solver's fields, a cord's
/// `features` and `drawn`).  Its schema asserts nothing; a test holds the
/// reader to taking a string, a number and an object there.
#[must_use]
pub fn kept_as_read(field: &Field) -> bool {
    field.doc.to_ascii_lowercase().contains("kept as read")
}

/// The schema of one field.
fn field_schema(field: &Field) -> Result<Json, String> {
    let alts = parse_type(field.ty)?;
    let routes = routes(field)?;
    let mut schema = if kept_as_read(field) {
        obj(vec![])
    } else if alts.iter().all(|a| matches!(a, Alt::Literal(_))) {
        obj(vec![(
            "enum",
            Json::Array(
                alts.into_iter()
                    .filter_map(|a| match a {
                        Alt::Literal(v) => Some(v),
                        Alt::Base(_) => None,
                    })
                    .collect(),
            ),
        )])
    } else {
        let mut each = Vec::new();
        let mut null = false;
        for a in &alts {
            match a {
                Alt::Literal(Json::Null) => null = true,
                Alt::Literal(v) => each.push(obj(vec![("enum", Json::Array(vec![v.clone()]))])),
                Alt::Base(b) => each.push(base_schema(field, b, &routes)?),
            }
        }
        let mut one = if each.len() == 1 {
            each.pop().unwrap_or(Json::Null)
        } else {
            obj(vec![("anyOf", Json::Array(each))])
        };
        if null {
            one = or_null(one);
        }
        one
    };
    // the version: one of the versions the reader takes, and its aliases
    if field.path == "involve_scene" {
        let mut versions: Vec<Json> = crate::READ_VERSIONS.iter().map(|v| Json::Int(*v)).collect();
        versions.extend(
            VERSION_ALIASES
                .iter()
                .map(|t| parsed(t))
                .collect::<Result<Vec<_>, _>>()?,
        );
        schema = obj(vec![("enum", Json::Array(versions))]);
    }
    let mut description = describe(field);
    if TRUTH_READ.contains(&field.path) {
        // any value: the reader reads it by its truth
        schema = obj(vec![]);
        description.push_str(
            " Read by its truth: any other value is taken, null, 0, \"\", [] and {} as false.",
        );
    }
    if let Some((_, values)) = LEFT_OUT_AS.iter().find(|(p, _)| *p == field.path) {
        let values = values
            .iter()
            .map(|t| parsed(t))
            .collect::<Result<Vec<_>, _>>()?;
        let words: Vec<String> = values.iter().map(Json::brief).collect();
        let _ = write!(description, " Read as left out: {}.", words.join(", "));
        schema = or_values(schema, values);
    }
    let mut kv = vec![("description".to_string(), s(&description))];
    if let Some(d) = default_of(field, &schema) {
        kv.push(("default".into(), d));
    }
    if let Json::Object(rest) = schema {
        kv.extend(rest);
    }
    Ok(Json::Object(kv))
}

/// A JSON text of one of this module's tables, parsed.
fn parsed(text: &str) -> Result<Json, String> {
    loads(text).map_err(|e| format!("{text}: {e}"))
}

/// `schema` that also takes each of `values`: one `enum` branch beside
/// its `anyOf` branches, or an `anyOf` of the two.
fn or_values(schema: Json, values: Vec<Json>) -> Json {
    let branch = obj(vec![("enum", Json::Array(values))]);
    let Json::Object(mut kv) = schema else {
        return schema;
    };
    if let Some((_, Json::Array(branches))) = kv.iter_mut().find(|(k, _)| k == "anyOf") {
        branches.push(branch);
        return Json::Object(kv);
    }
    obj(vec![("anyOf", Json::Array(vec![Json::Object(kv), branch]))])
}

/// `schema` that also takes null: `null` added to its `type`, or an
/// `anyOf` branch.
fn or_null(schema: Json) -> Json {
    let Json::Object(mut kv) = schema else {
        return schema;
    };
    match kv.iter_mut().find(|(k, _)| k == "type") {
        Some((_, t @ Json::Str(_))) => {
            let one = std::mem::replace(t, Json::Null);
            *t = Json::Array(vec![one, s("null")]);
        }
        Some((_, Json::Array(ts))) => ts.push(s("null")),
        _ => {
            if let Some((_, Json::Array(branches))) = kv.iter_mut().find(|(k, _)| k == "anyOf") {
                branches.push(obj(vec![("type", s("null"))]));
            } else {
                return obj(vec![(
                    "anyOf",
                    Json::Array(vec![Json::Object(kv), obj(vec![("type", s("null"))])]),
                )]);
            }
        }
    }
    Json::Object(kv)
}

/// The schema of the object at `path` (a [`SECTIONS`] path): its fields'
/// schemas, the required ones, closed where [`CLOSED`] says.
#[allow(
    clippy::too_many_lines,
    reason = "the object's keywords in the order they are written: split, each part would be \
              called once"
)]
fn section(path: &str) -> Result<Json, String> {
    let mut props = Vec::new();
    let mut req = Vec::new();
    for fld in FIELDS.iter().filter(|x| section_of(x.path) == path) {
        props.push((name_of(fld.path).to_string(), field_schema(fld)?));
        if required(fld) {
            req.push(s(name_of(fld.path)));
        }
    }
    let mut kv = Vec::new();
    if let Some((_, title, intro)) = SECTIONS.iter().find(|(p, _, _)| *p == path) {
        kv.push(("title", s(title)));
        kv.push(("description", s(intro)));
    }
    kv.push(("type", s("object")));
    kv.push(("properties", Json::Object(props)));
    // a field a value of an enclosing object's discriminator requires
    for (p, _, kinds) in KINDED {
        let Some(rest) = path.strip_prefix(p).and_then(|r| r.strip_prefix('.')) else {
            continue;
        };
        req.retain(|r| {
            !kinds.iter().any(|(_, fs)| {
                fs.iter().any(|f| {
                    f.rsplit_once('.')
                        .is_some_and(|(o, n)| o == rest && Some(n) == r.as_str())
                })
            })
        });
    }
    let kinded = KINDED.iter().find(|(p, _, _)| *p == path);
    if let Some((_, _, kinds)) = kinded {
        req.retain(|r| {
            !kinds
                .iter()
                .any(|(_, fs)| fs.iter().any(|f| Some(*f) == r.as_str()))
        });
    }
    for (p, _, needs) in DEPENDENT {
        if *p == path {
            req.retain(|r| !needs.iter().any(|f| Some(*f) == r.as_str()));
        }
    }
    if !req.is_empty() {
        kv.push(("required", Json::Array(req)));
    }
    let dependent: Vec<(String, Json)> = DEPENDENT
        .iter()
        .filter(|(p, _, _)| *p == path)
        .map(|(_, f, needs)| {
            (
                f.to_string(),
                Json::Array(needs.iter().map(|n| s(n)).collect()),
            )
        })
        .collect();
    if !dependent.is_empty() {
        kv.push(("dependentRequired", Json::Object(dependent)));
    }
    if let Some((_, disc, kinds)) = kinded {
        let branches = kinds
            .iter()
            .map(|(k, fs)| {
                let mut props = vec![(
                    (*disc).to_string(),
                    obj(vec![("enum", Json::Array(vec![s(k)]))]),
                )];
                // the dotted names, grouped by the object they are under
                for f in *fs {
                    if let Some((o, n)) = f.split_once('.') {
                        match props.iter_mut().find(|(p, _)| p == o) {
                            Some((_, Json::Object(kv))) => {
                                if let Some((_, Json::Array(r))) =
                                    kv.iter_mut().find(|(k, _)| k == "required")
                                {
                                    r.push(s(n));
                                }
                            }
                            _ => props.push((
                                o.to_string(),
                                obj(vec![("required", Json::Array(vec![s(n)]))]),
                            )),
                        }
                    }
                }
                obj(vec![
                    ("properties", Json::Object(props)),
                    (
                        "required",
                        Json::Array(
                            fs.iter()
                                .filter(|f| !f.contains('.'))
                                .map(|f| s(f))
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        kv.push(("anyOf", Json::Array(branches)));
    }
    if CLOSED.contains(&path) {
        kv.push(("additionalProperties", Json::Bool(false)));
    }
    Ok(obj(kv))
}

/// The scene format's JSON Schema as a value, its texts' placeholders
/// ([`format::REF_FALLBACK_DEG`] and the versions) as written in the
/// table (see [`text`]).
///
/// # Errors
///
/// A field whose type has no mapping, or one of whose limits no route
/// takes: the table has outgrown this module, which says where.
pub fn schema() -> Result<Json, String> {
    let Json::Object(root) = section("")? else {
        return Err("the document's section is not an object".into());
    };
    let mut kv = vec![
        ("$schema".to_string(), s(DIALECT)),
        (
            "$comment".to_string(),
            s(
                "Generated by `tools/gen_format_docs.sh` (`involve schema`) from the scene crate's \
               own tables (crates/scene/src/format.rs, the reader's defaults, validate.rs's \
               limits). Do not edit: a test compares this file with what the code writes. \
               docs/scene-format.md is the same format in words; the rules between fields are \
               the reader's (`involve check`).",
            ),
        ),
    ];
    kv.extend(root.into_iter().map(|(k, v)| {
        if k == "title" {
            (k, s("An Involve scene"))
        } else {
            (k, v)
        }
    }));
    Ok(Json::Object(kv))
}

/// `docs/scene.schema.json`, as `involve schema` prints it: [`schema`]
/// written two spaces an indent, with `ref_fallback_deg` (degrees) printed
/// to one decimal for each [`format::REF_FALLBACK_DEG`] and the versions
/// in their placeholders' places, as the reference page does.
///
/// # Errors
///
/// As [`schema`].
pub fn text(ref_fallback_deg: f64) -> Result<String, String> {
    let opts = DumpOptions {
        indent: Some(2),
        sort_keys: false,
        item_sep: ",".into(),
        key_sep: ": ".into(),
        ensure_ascii: false,
    };
    let mut out = dumps(&schema()?, &opts);
    out.push('\n');
    Ok(out
        .replace(format::REF_FALLBACK_DEG, &format!("{ref_fallback_deg:.1}"))
        .replace(
            format::DISPLAY_VERSION,
            &crate::DISPLAY_SCENE_VERSION.to_string(),
        )
        .replace(
            format::STRICT_VERSION,
            &crate::STRICT_SCENE_VERSION.to_string(),
        ))
}

/// One place a value breaks its schema: the value's path
/// (`bodies[2].mass`, `$` the document) and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach {
    /// Where, as a scene error's path writes it (`$` the document).
    pub path: String,
    /// What the schema expected there.
    pub message: String,
}

impl std::fmt::Display for Breach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

/// `value` checked against `schema`, for the keywords [`KEYWORDS`] lists:
/// every breach, or none.  A keyword outside the list is a breach at `$`
/// (the schema is outside the subset this validator reads), as is a
/// `pattern` [`Pattern`] does not read.
///
/// # Errors
///
/// The breaches, each with its path.
pub fn validate(schema: &Json, value: &Json) -> Result<(), Vec<Breach>> {
    let mut out = Vec::new();
    walk(schema, value, "$", &mut out);
    if out.is_empty() { Ok(()) } else { Err(out) }
}

/// Whether `v` is a JSON number (a finite one: JSON has no other).
fn is_number(v: &Json) -> bool {
    match v {
        Json::Int(_) | Json::BigInt(_) => true,
        Json::Float(x) => x.is_finite(),
        _ => false,
    }
}

/// Whether `v` is of the JSON Schema type `ty` (`integer`: a number with
/// no fraction, 2020-12's rule).
fn is_type(v: &Json, ty: &str) -> bool {
    match ty {
        "null" => matches!(v, Json::Null),
        "boolean" => matches!(v, Json::Bool(_)),
        "string" => matches!(v, Json::Str(_)),
        "array" => matches!(v, Json::Array(_)),
        "object" => matches!(v, Json::Object(_)),
        "number" => is_number(v),
        "integer" => match v {
            Json::Int(_) | Json::BigInt(_) => true,
            Json::Float(x) => x.is_finite() && x.fract() == 0.0,
            _ => false,
        },
        _ => false,
    }
}

/// JSON equality as 2020-12 has it: numbers by value (`1` is `1.0`).
fn same(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Array(x), Json::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q))
        }
        (Json::Object(x), Json::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, p)| y.iter().any(|(l, q)| k == l && same(p, q)))
        }
        _ if is_number(a) && is_number(b) => a.as_f64() == b.as_f64(),
        _ => a == b,
    }
}

/// A schema's number keyword's value.
fn bound(v: &Json) -> Option<f64> {
    if is_number(v) { v.as_f64() } else { None }
}

/// A count keyword's value (`minItems`).
fn count(v: &Json) -> Option<usize> {
    match v {
        Json::Int(n) => usize::try_from(*n).ok(),
        _ => None,
    }
}

/// The items of the regular expressions [`validate`] reads: a literal
/// character or a class of them, each `{n}` times.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Atom {
    /// One character.
    Char(char),
    /// One of the ranges (`a-z`; a single character is a range of one).
    Class(Vec<(char, char)>),
}

/// A `pattern` [`validate`] reads: `^`, then literal characters and
/// classes (`[0-9a-f]`), each optionally `{n}` times, then `$`.  A pattern
/// outside that is not read (the schema is outside the subset).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern(Vec<(Atom, usize)>);

impl Pattern {
    /// The pattern `text`, if it is in the subset.
    #[must_use]
    pub fn parse(text: &str) -> Option<Pattern> {
        let body = text.strip_prefix('^')?.strip_suffix('$')?;
        let mut chars = body.chars().peekable();
        let mut atoms = Vec::new();
        while let Some(c) = chars.next() {
            let atom = match c {
                '[' => {
                    let mut ranges = Vec::new();
                    loop {
                        let a = chars.next()?;
                        if a == ']' {
                            break;
                        }
                        if matches!(a, '\\' | '^' | '[') {
                            return None;
                        }
                        if chars.peek() == Some(&'-') {
                            chars.next();
                            let b = chars.next()?;
                            if b == ']' || b < a {
                                return None;
                            }
                            ranges.push((a, b));
                        } else {
                            ranges.push((a, a));
                        }
                    }
                    if ranges.is_empty() {
                        return None;
                    }
                    Atom::Class(ranges)
                }
                '\\' | '.' | '*' | '+' | '?' | '(' | ')' | '|' | '{' | '}' | ']' | '^' | '$' => {
                    return None;
                }
                c => Atom::Char(c),
            };
            let mut n = 1;
            if chars.peek() == Some(&'{') {
                chars.next();
                let mut digits = String::new();
                loop {
                    let d = chars.next()?;
                    if d == '}' {
                        break;
                    }
                    digits.push(d);
                }
                n = digits.parse().ok()?;
            }
            atoms.push((atom, n));
        }
        Some(Pattern(atoms))
    }

    /// Whether the whole of `text` matches.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        let mut chars = text.chars();
        for (atom, n) in &self.0 {
            for _ in 0..*n {
                let Some(c) = chars.next() else { return false };
                let ok = match atom {
                    Atom::Char(a) => c == *a,
                    Atom::Class(rs) => rs.iter().any(|(a, b)| (*a..=*b).contains(&c)),
                };
                if !ok {
                    return false;
                }
            }
        }
        chars.next().is_none()
    }
}

/// `value` at `path` against `schema`, its breaches pushed on `out`.
#[allow(
    clippy::too_many_lines,
    reason = "one keyword a branch, in KEYWORDS' order: split, each part would be called once"
)]
fn walk(schema: &Json, value: &Json, path: &str, out: &mut Vec<Breach>) {
    let mut breach = |path: &str, message: String| {
        out.push(Breach {
            path: path.to_string(),
            message,
        });
    };
    let kv = match schema {
        Json::Bool(true) => return,
        Json::Bool(false) => {
            breach(path, "no value is allowed here".into());
            return;
        }
        Json::Object(kv) => kv,
        _ => {
            breach(
                "$",
                format!(
                    "a schema is an object or a boolean, not {}",
                    schema.type_name()
                ),
            );
            return;
        }
    };
    let mut nested = Vec::new();
    for (k, rule) in kv {
        match k.as_str() {
            "$schema" | "$comment" | "title" | "description" | "default" => {}
            "type" => {
                let types: Vec<&str> = match rule {
                    Json::Str(t) => vec![t.as_str()],
                    Json::Array(ts) => ts.iter().filter_map(Json::as_str).collect(),
                    _ => vec![],
                };
                if !types.iter().any(|t| is_type(value, t)) {
                    breach(
                        path,
                        format!("expected {}; found {}", types.join(" or "), value.brief()),
                    );
                }
            }
            "enum" => {
                let Json::Array(choices) = rule else {
                    breach("$", "enum is not an array".into());
                    continue;
                };
                if !choices.iter().any(|c| same(c, value)) {
                    let words: Vec<String> = choices
                        .iter()
                        .map(|c| dumps(c, &DumpOptions::compact()))
                        .collect();
                    breach(
                        path,
                        format!(
                            "expected one of {}; found {}",
                            words.join(", "),
                            value.brief()
                        ),
                    );
                }
            }
            "minimum" | "maximum" | "exclusiveMinimum" | "exclusiveMaximum" => {
                let Some(b) = bound(rule) else {
                    breach("$", format!("{k} is not a number"));
                    continue;
                };
                if !is_number(value) {
                    continue;
                }
                let Some(x) = value.as_f64() else {
                    continue;
                };
                let (ok, words) = match k.as_str() {
                    "minimum" => (x >= b, ">="),
                    "maximum" => (x <= b, "<="),
                    "exclusiveMinimum" => (x > b, ">"),
                    _ => (x < b, "<"),
                };
                if !ok {
                    breach(
                        path,
                        format!("expected a number {words} {b}; found {}", value.brief()),
                    );
                }
            }
            "pattern" => {
                let Some(p) = rule.as_str().and_then(Pattern::parse) else {
                    breach(
                        "$",
                        format!("pattern {} is outside the subset read", rule.brief()),
                    );
                    continue;
                };
                if let Json::Str(text) = value
                    && !p.matches(text)
                {
                    breach(
                        path,
                        format!(
                            "expected a string matching {}; found {}",
                            rule.brief(),
                            value.brief()
                        ),
                    );
                }
            }
            "minItems" | "maxItems" => {
                let Some(n) = count(rule) else {
                    breach("$", format!("{k} is not a count"));
                    continue;
                };
                if let Json::Array(items) = value {
                    let ok = if k == "minItems" {
                        items.len() >= n
                    } else {
                        items.len() <= n
                    };
                    if !ok {
                        let words = if k == "minItems" {
                            "at least"
                        } else {
                            "at most"
                        };
                        breach(
                            path,
                            format!("expected {words} {n} items; found {}", items.len()),
                        );
                    }
                }
            }
            "required" => {
                let Json::Array(names) = rule else {
                    breach("$", "required is not an array".into());
                    continue;
                };
                if let Json::Object(fields) = value {
                    for n in names.iter().filter_map(Json::as_str) {
                        if !fields.iter().any(|(f, _)| f == n) {
                            breach(&format!("{path}.{n}"), "required, and not given".into());
                        }
                    }
                }
            }
            "dependentRequired" => {
                let Json::Object(deps) = rule else {
                    breach("$", "dependentRequired is not an object".into());
                    continue;
                };
                if let Json::Object(fields) = value {
                    for (given, needs) in deps {
                        if !fields.iter().any(|(f, _)| f == given) {
                            continue;
                        }
                        let Json::Array(needs) = needs else { continue };
                        for n in needs.iter().filter_map(Json::as_str) {
                            if !fields.iter().any(|(f, _)| f == n) {
                                breach(
                                    &format!("{path}.{n}"),
                                    format!("required beside `{given}`, and not given"),
                                );
                            }
                        }
                    }
                }
            }
            "properties" | "additionalProperties" | "items" | "prefixItems" | "anyOf" => {
                nested.push((k.as_str(), rule));
            }
            other => breach(
                "$",
                format!("the keyword {other:?} is outside the subset read"),
            ),
        }
    }
    // the applicators, after the assertions on this value
    let props = nested
        .iter()
        .find(|(k, _)| *k == "properties")
        .and_then(|(_, r)| match r {
            Json::Object(p) => Some(p),
            _ => None,
        });
    let prefix_len = nested
        .iter()
        .find(|(k, _)| *k == "prefixItems")
        .map_or(0, |(_, r)| match r {
            Json::Array(p) => p.len(),
            _ => 0,
        });
    for (k, rule) in nested {
        match (k, value) {
            ("properties", Json::Object(fields)) => {
                if let Some(props) = props {
                    for (name, sub) in props {
                        if let Some((_, v)) = fields.iter().find(|(f, _)| f == name) {
                            walk(sub, v, &format!("{path}.{name}"), out);
                        }
                    }
                }
            }
            ("additionalProperties", Json::Object(fields)) => {
                for (name, v) in fields {
                    if props.is_some_and(|p| p.iter().any(|(n, _)| n == name)) {
                        continue;
                    }
                    if *rule == Json::Bool(false) {
                        let known: Vec<&str> = props
                            .map(|p| p.iter().map(|(n, _)| n.as_str()).collect())
                            .unwrap_or_default();
                        out.push(Breach {
                            path: format!("{path}.{name}"),
                            message: format!(
                                "not a field of this object; expected one of {}",
                                known.join(", ")
                            ),
                        });
                    } else {
                        walk(rule, v, &format!("{path}.{name}"), out);
                    }
                }
            }
            ("prefixItems", Json::Array(items)) => {
                if let Json::Array(subs) = rule {
                    for (i, (sub, v)) in subs.iter().zip(items).enumerate() {
                        walk(sub, v, &format!("{path}[{i}]"), out);
                    }
                }
            }
            ("items", Json::Array(items)) => {
                for (i, v) in items.iter().enumerate().skip(prefix_len) {
                    walk(rule, v, &format!("{path}[{i}]"), out);
                }
            }
            ("anyOf", _) => {
                let Json::Array(branches) = rule else {
                    out.push(Breach {
                        path: "$".into(),
                        message: "anyOf is not an array".into(),
                    });
                    continue;
                };
                let mut all = Vec::new();
                let mut fit = false;
                for b in branches {
                    let mut mine = Vec::new();
                    walk(b, value, path, &mut mine);
                    if mine.is_empty() {
                        fit = true;
                        break;
                    }
                    all.extend(mine);
                }
                if !fit {
                    let words: Vec<String> = all.iter().map(|b| b.message.clone()).collect();
                    out.push(Breach {
                        path: path.to_string(),
                        message: format!("matches none of its forms ({})", words.join("; ")),
                    });
                }
            }
            _ => {}
        }
    }
}
