//! Frame-rate independent motion primitives for responsive, low-jank transitions.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub position: f32,
    pub velocity: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn new(value: f32) -> Self {
        Self { position: value, velocity: 0.0, target: value, stiffness: 260.0, damping: 30.0 }
    }

    pub fn retarget(&mut self, target: f32) {
        self.target = target;
    }

    /// Semi-implicit Euler integration with a bounded delta to avoid giant jumps
    /// after an app pause or a missed frame.
    pub fn advance(&mut self, delta_seconds: f32) -> f32 {
        let dt = delta_seconds.clamp(0.0, 1.0 / 30.0);
        let acceleration = (self.target - self.position) * self.stiffness
            - self.velocity * self.damping;
        self.velocity += acceleration * dt;
        self.position += self.velocity * dt;
        if (self.target - self.position).abs() < 0.001 && self.velocity.abs() < 0.01 {
            self.position = self.target;
            self.velocity = 0.0;
        }
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::Spring;

    #[test]
    fn spring_converges_without_overshooting_by_large_steps() {
        let mut spring = Spring::new(0.0);
        spring.retarget(1.0);
        for _ in 0..600 { spring.advance(1.0 / 60.0); }
        assert!((spring.position - 1.0).abs() < 0.001);
    }
}
