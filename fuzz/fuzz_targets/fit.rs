//! The fitter (`involve guides`, rung AK.2 of 1.25.0) on arbitrary bytes:
//! what `read_stl_valid` takes, `involve_geom::fit` segments without a
//! panic, every patch's count and residual a number, and its deflection
//! finite and positive (a mesh of flats alone gives the float32 term).
#![no_main]

use involve_cli::guides::fit;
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
    }
});
