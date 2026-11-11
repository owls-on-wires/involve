//! An event: what a check or a monitor found, at a time, where (a cable
//! and / or a body), with its values (the Python engine's `involve/monitors.py`'s
//! `Event`).  An event is data: a run writes every one to events.csv and
//! summary.md, and a check's events refuse a start.

/// One value of an event's detail, typed as the Python's dict holds it -
/// the type decides how events.csv and summary.md print it (a float with
/// `:.6g`, anything else with `str()`).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A Python `int`.
    Int(i64),
    /// A Python `float` (or NumPy float64, which is one).
    Float(f64),
    /// A Python `bool` (`True` / `False`).
    Bool(bool),
    /// A Python `str`.
    Str(String),
    /// Python's `None` (a guide without a name).
    None,
    /// A list of floats, printed as Python's `str(list)`: `[0.1, 0.2]`
    /// (each element's repr).
    Floats(Vec<f64>),
}

impl Value {
    /// The value as events.csv and summary.md print it: a float with
    /// Python's `format(v, ".6g")`, anything else as `str(v)`.
    #[must_use]
    pub fn text(&self) -> String {
        use involve_scene::json::{py_float_repr, py_format_g};
        match self {
            Value::Int(i) => i.to_string(),
            Value::Float(x) => py_format_g(*x, 6),
            Value::Bool(b) => if *b { "True" } else { "False" }.into(),
            Value::Str(s) => s.clone(),
            Value::None => "None".into(),
            Value::Floats(v) => format!(
                "[{}]",
                v.iter()
                    .map(|x| py_float_repr(*x))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    /// The float, if this is one.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Float(x) => Some(*x),
            _ => None,
        }
    }
}

/// A finding (`monitors.Event`): a time (s), the monitor that made it, the
/// cable and body it is on (either may be absent), and its detail, its keys
/// in the order the Python's dict literal gives them.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// When (s).
    pub t: f64,
    /// The monitor's name (`route_through_body`, `guide_off_mesh`, ...).
    pub monitor: String,
    /// The cable, if the event is on one.
    pub cable: Option<String>,
    /// The body, if the event is on one.
    pub body: Option<String>,
    /// The values, in order.
    pub detail: Vec<(String, Value)>,
}

impl Event {
    /// The detail value under `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.detail.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// `"/".join(x for x in (cable, body) if x)`: where, as events.csv and
    /// summary.md name it (an empty name counts as absent, as in Python).
    #[must_use]
    pub fn place(&self) -> String {
        [&self.cable, &self.body]
            .iter()
            .filter_map(|x| x.as_deref())
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// The detail as `key=value` pairs joined by spaces (events.csv's
    /// `value` column, summary.md's line).
    #[must_use]
    pub fn values(&self) -> String {
        self.detail
            .iter()
            .map(|(k, v)| format!("{k}={}", v.text()))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_print_as_python() {
        let e = Event {
            t: 0.0,
            monitor: "guide_off_mesh".into(),
            cable: None,
            body: Some("A".into()),
            detail: vec![
                ("guide".into(), Value::Int(0)),
                ("name".into(), Value::None),
                ("worst".into(), Value::Float(8.253262e-06)),
                ("at".into(), Value::Floats(vec![0.002373068, 0.04, 0.0])),
                ("inside".into(), Value::Bool(false)),
                ("depth".into(), Value::Float(f64::INFINITY)),
            ],
        };
        assert_eq!(
            e.values(),
            "guide=0 name=None worst=8.25326e-06 at=[0.002373068, 0.04, 0.0] inside=False depth=inf"
        );
        assert_eq!(e.place(), "A");
    }
}
