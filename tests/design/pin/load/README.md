# The `pin_load` fixtures (rung AA.5, 1.17.0)

An arm on a level world hinge, held at its scene pose at every pose of the
stroke, its pin carrying its weight m g across its axis; its pin's
`break_load` puts the limit (`break_load / safety_factor`) 1 % either side
of the load and of the load over `design.pin_load_share`:

| scene | level | the load against |
|---|---|---|
| `past` | REFUSE | 1 % past the limit |
| `within` | WARN | 1 % within the limit |
| `share` | WARN | 1 % past the share of the limit |
| `under_share` | none | 1 % under the share |

`make.py` wrote them once (`python3 -I tests/design/pin/load/make.py`); no
test runs it. `fixtures.json` lists them for
`crates/involve/tests/design.rs`'s `each_class_triggers_and_just_does_not`,
and `a_pin_past_its_limit_is_refused_and_past_its_share_warned` reads their
numbers back from each scene.
