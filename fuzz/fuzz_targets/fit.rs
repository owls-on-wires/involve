//! The fitter (`involve guides`, rung AK.2 of 1.25.0) on arbitrary bytes:
//! what `read_stl_valid` takes, `involve_geom::fit` segments without a
//! panic, every patch's count and residual a number, and its deflection
//! finite and positive (a mesh of flats alone gives the float32 term); and
//! the body's shape recognised from those patches (rung AK.7), where there
//! is one, of finite, positive sizes and a unit quaternion.
#![no_main]

use involve_cli::guides::{Cover, Solid, body_shape, fit};
use involve_scene::read_stl_valid;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Ok(m) = read_stl_valid(data) {
        let f = fit(&m.vertices, &m.faces, None);
        assert!(
            f.deflection.is_finite() && f.deflection > 0.0,
            "a deflection that is not a length: {}",
            f.deflection
        );
        for p in &f.patches {
            assert!(p.residual.is_finite(), "a residual not finite: {p:?}");
        }
        if let Some(s) = body_shape(&f.patches, Cover::of(&m.faces), f.deflection) {
            let sizes = match s.solid {
                Solid::Box { size } => size.to_vec(),
                Solid::Cylinder { radius, length } => vec![radius, length],
            };
            assert!(
                sizes.iter().all(|x| x.is_finite() && *x > 0.0),
                "a shape's size that is not a length: {s:?}"
            );
            let q = s.quaternion;
            let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
            assert!(
                (n - 1.0).abs() < 1e-9,
                "a shape's quaternion not unit: {s:?}"
            );
            assert!(
                s.position.iter().all(|c| c.is_finite()),
                "a shape's centre not finite: {s:?}"
            );
        }
    }
});
