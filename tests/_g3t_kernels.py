"""Warp kernels for rung G.3t's tests (test_levelG.py, test_G_3t_*): kept
in a file of their own, as every kernel is (Warp compiles from files)."""
from involve.solver import (WRAP_MIN_TURN, body_local, f64, face_feature, sharp_clear, to_f32, vec3d,
                            wp)


@wp.kernel
def k_sharp_probe(p: wp.array(dtype=vec3d), b: int, reach: f64, mesh: wp.array(dtype=wp.uint64),
                  sharp: wp.array(dtype=wp.uint64), mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                  fturn: wp.array(dtype=f64), counted: wp.array(dtype=int), clear: wp.array(dtype=int)):
    """Body-frame point p[i] against body b: counted 1 where the full mesh
    query at `reach` returns a face whose closest feature is a wrap
    feature (what k_wrap_detect and wrap_owned count), and sharp_clear's
    verdict - which must never be 'clear' where the first is 1."""
    i = wp.tid()
    counted[i] = 0
    q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(p[i]), wp.float32(reach))
    if q.result:
        sd, dirn, cl, feat = face_feature(p[i], b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        if feat != 0:
            if fturn[6 * (face_off[b] + q.face) + feat - 1] >= WRAP_MIN_TURN:
                counted[i] = 1
    clear[i] = sharp_clear(sharp[b], p[i], reach)
