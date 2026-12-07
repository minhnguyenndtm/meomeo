/// Small deterministic PRNG (xorshift64*) so `meomeo-core` stays OS-independent and easy to test.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Returns a float in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// Returns a float in `[min, max)`.
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }

    /// Returns an integer in `0..upper` (returns 0 if `upper == 0`).
    pub fn gen_range_usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            0
        } else {
            (self.next_u64() as usize) % upper
        }
    }
}

/// Critically damped second-order spring for smooth, overshoot-free motion.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}

impl Spring {
    pub const fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
        }
    }

    /// Advances the spring towards `target` by `dt` seconds with angular frequency `omega`.
    pub fn step(&mut self, target: f32, omega: f32, dt: f32) -> f32 {
        let dt = dt.clamp(0.0, 0.1);
        let x = self.value - target;
        let exp = (-omega * dt).exp();
        let new_x = (x + (self.velocity + omega * x) * dt) * exp;
        let new_v = (self.velocity - omega * (self.velocity + omega * x) * dt) * exp;
        self.value = target + new_x;
        self.velocity = new_v;
        self.value
    }
}

pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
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
}
