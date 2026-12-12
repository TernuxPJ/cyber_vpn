use std::f32::consts::TAU;

pub struct FastRng(u32);

impl FastRng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32) / (u32::MAX as f32)
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness,
            damping,
        }
    }

    pub fn update(&mut self, dt: f32) {
        let force = (self.target - self.value) * self.stiffness;
        self.velocity = (self.velocity + force * dt) * (-self.damping * dt).exp();
        self.value += self.velocity * dt;
    }
}

pub struct Particle {
    pub angle: f32,
    pub dist: f32,
    pub base_orbit: f32,
    pub speed: f32,
    pub size: f32,
    pub phase: f32,
}

impl Particle {
    pub fn generate_pool(count: usize, rng: &mut FastRng) -> Vec<Self> {
        let mut particles = Vec::with_capacity(count);
        for i in 0..count {
            let orbit = if i % 2 == 0 { 112.0 } else { 138.0 };
            particles.push(Self {
                angle: rng.range(0.0, TAU),
                dist: rng.range(85.0, 175.0),
                base_orbit: orbit + rng.range(-6.0, 6.0),
                speed: rng.range(0.6, 1.8) * if i % 2 == 0 { 1.0 } else { -0.8 },
                size: rng.range(1.4, 3.2),
                phase: rng.range(0.0, TAU),
            });
        }
        particles
    }
}

pub struct Shockwave {
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub color: [f32; 3],
}
