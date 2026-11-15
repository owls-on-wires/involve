# Involve tendon run: scene.json

- scene: reference/T1/faults/scene.json
- route checks: 41 (0.0 s CPU)
- mode tendon: 200 steps of 0.001 s (0 halved), 401 Newton iterations, 41 frames
- wall time 0.0 s
- energy (J): in 0.336359, node 0, damp 0, slide 0, kinetic 0.187503, elastic 0.00645124, start 0, balance 0.142405
- route through segment 0 in Wall: deepest inf mm

6 event(s): joint_past_stop x 1, route_through_body x 1, cable_overload x 2, route_fold x 1, route_unwrap x 1

## joint_past_stop

- t = 0.000000 s, B: stop=A.land|B.collar gap=-0.001

## route_through_body

- t = 0.000000 s, through/Wall: segment=0 depth=inf clearance=0.00025

## cable_overload

- t = 0.010000 s, strong: segment=0 tension=8.50428 limit=5
- t = 0.050000 s, strong: segment=0 tension=5.50415 limit=5

## route_fold

- t = 0.050000 s, fold/Plate: node=1 in_deg=0 out_deg=90

## route_unwrap

- t = 0.140000 s, unwrap/Post: node=1 wrap_deg=-0.194301 inside=False
