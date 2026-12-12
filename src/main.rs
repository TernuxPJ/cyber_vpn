#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod physics;
mod renderer;
mod vpn_engine;

use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};
use physics::{FastRng, Particle, Shockwave, Spring};
use renderer::{draw_arc, draw_cyber_grid, draw_hexagon, draw_hud_labels, draw_power_icon, rgba};
use std::f32::consts::{PI, TAU};
use vpn_engine::{VpnController, VpnState};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([440.0, 580.0])
            .with_resizable(false)
            .with_title("Rust CyberVPN"),
        ..Default::default()
    };

    eframe::run_native(
        "Rust CyberVPN",
        options,
        Box::new(|_cc| Ok(Box::new(VpnApp::new()))),
    )
}

struct VpnApp {
    controller: VpnController,
    global_time: f32,
    ring_rotation: f32,
    angular_speed: f32,
    active_color: [f32; 3],
    scale_spring: Spring,
    glow_spring: Spring,
    shield_spring: Spring,
    particles: Vec<Particle>,
    shockwaves: Vec<Shockwave>,
    rng: FastRng,
    connected_seconds: f32,
}

impl VpnApp {
    fn new() -> Self {
        let mut rng = FastRng::new(0x9E37_79B9);
        let particles = Particle::generate_pool(64, &mut rng);

        Self {
            controller: VpnController::new(),
            global_time: 0.0,
            ring_rotation: 0.0,
            angular_speed: 0.25,
            active_color: [235.0, 65.0, 90.0],
            scale_spring: Spring::new(1.0, 240.0, 14.0),
            glow_spring: Spring::new(0.35, 120.0, 10.0),
            shield_spring: Spring::new(0.0, 160.0, 12.0),
            particles,
            shockwaves: Vec::new(),
            rng,
            connected_seconds: 0.0,
        }
    }

    fn spawn_shockwave(&mut self, max_radius: f32, color: [f32; 3]) {
        self.shockwaves.push(Shockwave {
            radius: 58.0,
            max_radius,
            life: 1.0,
            color,
        });
    }

    fn toggle_vpn(&mut self) {
        self.scale_spring.velocity -= 3.8;
        match self.controller.state {
            VpnState::Disconnected => {
                self.controller.start_connection();
                self.spawn_shockwave(165.0, [0.0, 210.0, 255.0]);
            }
            VpnState::Connecting => {
                self.controller.start_disconnect();
            }
            VpnState::Connected => {
                self.controller.start_disconnect();
                self.spawn_shockwave(150.0, [235.0, 65.0, 90.0]);
            }
            VpnState::Disconnecting => {}
        }
    }

    fn update_simulation(&mut self, dt: f32, hovered: bool) {
        self.global_time += dt;

        if let Some(new_state) = self.controller.poll() {
            match new_state {
                VpnState::Connected => {
                    self.connected_seconds = 0.0;
                    self.scale_spring.velocity += 4.5;
                    self.spawn_shockwave(220.0, [16.0, 235.0, 145.0]);
                    self.spawn_shockwave(170.0, [120.0, 255.0, 210.0]);
                }
                VpnState::Disconnected => {
                    self.connected_seconds = 0.0;
                }
                _ => {}
            }
        }

        let state = self.controller.state;
        let (target_color, target_speed, target_glow, target_shield) = match state {
            VpnState::Disconnected => ([235.0, 65.0, 90.0], 0.22, 0.30, 0.0),
            VpnState::Connecting => ([0.0, 210.0, 255.0], 3.8, 0.85, 0.35),
            VpnState::Connected => ([16.0, 235.0, 145.0], 0.65, 1.0, 1.0),
            VpnState::Disconnecting => ([245.0, 140.0, 50.0], -1.8, 0.45, 0.0),
        };

        if state == VpnState::Connected {
            self.connected_seconds += dt;
        }

        let color_lerp = (dt * 6.0).min(1.0);
        for i in 0..3 {
            self.active_color[i] += (target_color[i] - self.active_color[i]) * color_lerp;
        }

        self.angular_speed += (target_speed - self.angular_speed) * (dt * 5.0).min(1.0);
        self.ring_rotation = (self.ring_rotation + self.angular_speed * dt) % TAU;

        self.scale_spring.target = if hovered { 1.06 } else { 1.0 };
        self.glow_spring.target = target_glow;
        self.shield_spring.target = target_shield;

        self.scale_spring.update(dt);
        self.glow_spring.update(dt);
        self.shield_spring.update(dt);

        for p in &mut self.particles {
            match state {
                VpnState::Disconnected => {
                    p.angle += p.speed * 0.25 * dt;
                    let drift = 145.0 + (self.global_time * 0.8 + p.phase).sin() * 25.0;
                    p.dist += (drift - p.dist) * (dt * 2.0);
                }
                VpnState::Connecting => {
                    p.angle += p.speed * 2.8 * dt;
                    p.dist -= 115.0 * dt;
                    if p.dist < 54.0 {
                        p.dist = self.rng.range(145.0, 195.0);
                        p.angle = self.rng.range(0.0, TAU);
                    }
                }
                VpnState::Connected => {
                    p.angle += p.speed * 0.9 * dt;
                    let wave = (self.global_time * 3.0 + p.phase).sin() * 3.5;
                    p.dist += (p.base_orbit + wave - p.dist) * (dt * 6.5);
                }
                VpnState::Disconnecting => {
                    p.angle -= p.speed * 1.2 * dt;
                    p.dist += 90.0 * dt;
                }
            }
        }

        for sw in &mut self.shockwaves {
            sw.life -= dt * 1.35;
            let progress = 1.0 - sw.life.max(0.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            sw.radius = 58.0 + (sw.max_radius - 58.0) * eased;
        }
        self.shockwaves.retain(|sw| sw.life > 0.0);
    }
}

impl eframe::App for VpnApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();
        let dt = ctx.input(|i| i.stable_dt).min(0.05);

        let bg_color = Color32::from_rgb(9, 12, 20);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(bg_color))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter_at(rect);
                let center = Pos2::new(rect.center().x, rect.center().y - 30.0);

                let hit_rect = egui::Rect::from_center_size(center, Vec2::splat(150.0));
                let response = ui.allocate_rect(hit_rect, Sense::click());
                let hovered = response.hovered();

                if hovered {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if response.clicked() {
                    self.toggle_vpn();
                }

                self.update_simulation(dt, hovered);

                draw_cyber_grid(&painter, rect, center, self.active_color, self.glow_spring.value);

                let pulse = (self.global_time * 2.8).sin() * 0.5 + 0.5;
                let glow_strength = self.glow_spring.value * (0.85 + 0.15 * pulse);

                for i in 1..=16 {
                    let t = i as f32 / 16.0;
                    let r = 55.0 + t * 135.0 * self.scale_spring.value;
                    let alpha = (1.0 - t).powi(2) * 0.09 * glow_strength;
                    painter.circle_filled(center, r, rgba(self.active_color, alpha));
                }

                for sw in &self.shockwaves {
                    let alpha = sw.life.powi(2) * 0.75;
                    let width = 1.5 + sw.life * 4.5;
                    painter.circle_stroke(
                        center,
                        sw.radius,
                        Stroke::new(width, rgba(sw.color, alpha)),
                    );
                }

                for p in &self.particles {
                    let pos = Pos2::new(
                        center.x + p.dist * p.angle.cos(),
                        center.y + p.dist * p.angle.sin(),
                    );
                    let dist_fade = ((200.0 - p.dist) / 140.0).clamp(0.15, 1.0);
                    let alpha = (0.35 + 0.55 * glow_strength) * dist_fade;
                    painter.circle_filled(pos, p.size, rgba(self.active_color, alpha));
                }

                let base_r = 96.0 * self.scale_spring.value;
                for seg in 0..3 {
                    let start = self.ring_rotation + seg as f32 * (TAU / 3.0);
                    draw_arc(
                        &painter,
                        center,
                        base_r,
                        start,
                        PI * 0.42,
                        Stroke::new(2.6, rgba(self.active_color, 0.65 * glow_strength + 0.15)),
                    );
                }

                let outer_r = 118.0 + self.shield_spring.value * 8.0;
                for seg in 0..4 {
                    let start = -self.ring_rotation * 0.7 + seg as f32 * (TAU / 4.0);
                    let sweep = PI * (0.18 + 0.16 * self.shield_spring.value);
                    draw_arc(
                        &painter,
                        center,
                        outer_r,
                        start,
                        sweep,
                        Stroke::new(1.8, rgba(self.active_color, 0.45 * glow_strength + 0.1)),
                    );
                }

                if self.shield_spring.value > 0.02 {
                    draw_hexagon(
                        &painter,
                        center,
                        82.0 * self.scale_spring.value,
                        self.global_time * 0.25,
                        Stroke::new(
                            1.6,
                            rgba(self.active_color, 0.55 * self.shield_spring.value),
                        ),
                    );
                }

                let core_r = 64.0 * self.scale_spring.value;
                painter.circle_filled(center, core_r, Color32::from_rgb(16, 21, 34));
                painter.circle_filled(center, core_r - 5.0, Color32::from_rgb(12, 16, 26));
                painter.circle_stroke(
                    center,
                    core_r,
                    Stroke::new(2.8, rgba(self.active_color, 0.9)),
                );

                draw_power_icon(
                    &painter,
                    center,
                    22.0 * self.scale_spring.value,
                    self.active_color,
                    glow_strength,
                );

                draw_hud_labels(
                    &painter,
                    rect,
                    center,
                    self.controller.state,
                    self.controller.status_detail,
                    self.connected_seconds,
                    self.active_color,
                );
            });
    }
}
