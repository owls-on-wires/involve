"""events.csv -> JSON.  monitors.write_events_csv writes four columns: time,
kind (the monitor), where ("cable/body", either part absent), value (the
detail as space-separated key=value pairs, floats at 6 significant
digits).  There is no reader for it in Involve; this is it.  `where` is
split back into cable and body by the scene's names (a part naming
neither is kept as `where`)."""

import csv
import math
import re

_PAIR = re.compile(r"(\w+)=(\S+)")


def _num(v):
    try:
        return int(v)
    except ValueError:
        pass
    try:
        x = float(v)
    except ValueError:
        return v
    # JSON has no inf or nan (route_through_body writes depth=inf for a
    # segment wholly inside a part): keep those as the text written
    return x if math.isfinite(x) else v


def read_events(path, cables=(), bodies=()):
    cables, bodies = set(cables), set(bodies)
    out = []
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            e = {"t": float(row["time"]), "kind": row["kind"], "cable": None, "body": None,
                 "where": row.get("where") or "",
                 "values": {k: _num(v) for k, v in _PAIR.findall(row.get("value") or "")}}
            for part in filter(None, e["where"].split("/")):
                if part in cables and e["cable"] is None:
                    e["cable"] = part
                elif part in bodies and e["body"] is None:
                    e["body"] = part
            out.append(e)
    return out
