# The law class's fixtures

Since 1.16.0, the design check's `law` class
(`crates/design/src/laws.rs`), each finding a scene that triggers it and
the same scene a step on the safe side. `make.py` wrote them once, by
hand, from the ladder's cases (`tests/ladders/<case>/scene.json`, read by
the script, not copied):

    python3 -I tests/design/law/make.py

No test runs it or any Python; the files are committed. `fixtures.json`
lists each scene with the class and the level `involve check --json`
gives it, read by `crates/involve/tests/design.rs`
(`each_class_triggers_and_just_does_not`); the class's own tests in
`crates/design/src/laws.rs` hold each finding's numbers to their closed
forms.

| Scene | From | Changed | The check |
|---|---|---|---|
| `jam` | `law_wedge` | the incline's slope 5.5, over 1 / mu (mu 0.2) | REFUSE: driven forward up a face past the jam angle |
| `jam_clear` | `law_wedge` | the slope 4.5, under 1 / mu | none |
| `liftoff` | `cam_liftoff` | its fast pair alone (over omega*) | WARN: the follower leaves the rise's top |
| `liftoff_under` | `cam_liftoff` | its slow pair alone (under omega*) | none |
| `overshoot` | `cam_lift` | a dwell, a rise and a dwell, a spline | WARN: the spline dips under the dwell |
| `overshoot_linear` | `cam_lift` | the same rows, linear | none |
| `holding` | `ratchet_clicks_mu` | nothing | none, and a note: the tooth's face holds, with its margin |
| `past` | `law_wedge` | its table raised 2 mm (the follower laid into it at rest) | REFUSE: past at rest |
| `past_seated` | `law_wedge` | raised half of `solver.stop_past` | none |
| `jam_down` | `law_wedge` | `jam` mirrored: sense `<=`, its table, gravity and load negated | REFUSE: driven forward down a face past the jam angle |
| `holding_jam` | GitHub #19's minimal (`contact/several.py`'s list) | nothing | WARN: a holding face past the jam angle with friction that `body_a` can reach with speed |
| `holding_jam_mu0` | `holding_jam` | the law's mu 0 | none |
| `closed_beside` | written by `closed_beside.py` (1.27.0, GitHub #44's cam and seat) | nothing | WARN: the law `cam` and the contact `seated` both closed on the gate's coordinate at the lay |
| `closed_beside_open` | `closed_beside` | the seat laid twice `solver.stop_past` below the gate | none |
