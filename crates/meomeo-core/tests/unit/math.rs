use super::*;

#[test]
fn spring_converges_to_target() {
    let mut s = Spring::new(0.0);
    for _ in 0..180 {
        s.step(10.0, 14.0, 1.0 / 60.0);
    }
    assert!((s.value - 10.0).abs() < 1e-3, "value was {}", s.value);
    assert!(s.velocity.abs() < 1e-2, "velocity was {}", s.velocity);
}

#[test]
fn rng_range_stays_in_bounds() {
    let mut rng = Rng::new(42);
    for _ in 0..500 {
        let v = rng.range_f32(-5.0, 12.5);
        assert!((-5.0..12.5).contains(&v));
    }
}
