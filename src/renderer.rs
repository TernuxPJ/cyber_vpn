use crate::vpn_engine::VpnState;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Shape, Stroke};
use std::f32::consts::{PI, TAU};

pub fn rgba(rgb: [f32; 3], alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        rgb[0].clamp(0.0, 255.0) as u8,
        rgb[1].clamp(0.0, 255.0) as u8,
        rgb[2].clamp(0.0, 255.0) as u8,
        a,
    )
}

pub fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    sweep_angle: f32,
    stroke: Stroke,
) {
    let segments = ((sweep_angle.abs() * radius * 0.45) as usize).clamp(10, 64);
    let points: Vec<Pos2> = (0..=segments)
        .map(|i| {
            let t = i as f32 / segments as f32;
            let a = start_angle + sweep_angle * t;
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect();
    painter.add(Shape::line(points, stroke));
}

pub fn draw_hexagon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    rotation: f32,
    stroke: Stroke,
) {
    let points: Vec<Pos2> = (0..=6)
        .map(|i| {
            let a = rotation + (i % 6) as f32 * (TAU / 6.0);
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect();
    painter.add(Shape::line(points, stroke));
}

pub fn draw_power_icon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: [f32; 3],
    glow: f32,
) {
    let gap = 0.62;
    let start = -PI * 0.5 + gap;
    let sweep = TAU - gap * 2.0;

    draw_arc(
        painter,
        center,
        radius,
        start,
        sweep,
        Stroke::new(6.5, rgba(color, 0.25 * glow)),
    );
    draw_arc(
        painter,
        center,
        radius,
        start,
        sweep,
        Stroke::new(3.0, rgba(color, 0.95)),
    );

    let top = Pos2::new(center.x, center.y - radius - 3.0);
    let mid = Pos2::new(center.x, center.y - 2.0);
    painter.line_segment([top, mid], Stroke::new(6.5, rgba(color, 0.25 * glow)));
    painter.line_segment([top, mid], Stroke::new(3.0, rgba(color, 0.95)));
}

pub fn draw_cyber_grid(
    painter: &egui::Painter,
    rect: egui::Rect,
    center: Pos2,
    color: [f32; 3],
    glow: f32,
) {
    let step = 28.0;
    let mut y = rect.top() + 14.0;
    while y < rect.bottom() {
        let mut x = rect.left() + 14.0;
        while x < rect.right() {
            let pos = Pos2::new(x, y);
            let dist = pos.distance(center);
            let influence = (1.0 - (dist / 240.0)).clamp(0.0, 1.0);
            let dot_color = if influence > 0.05 {
                rgba(color, 0.05 + influence * 0.22 * glow)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 12)
            };
            painter.circle_filled(pos, 1.1, dot_color);
            x += step;
        }
        y += step;
    }
}

pub fn draw_hud_labels(
    painter: &egui::Painter,
    rect: egui::Rect,
    center: Pos2,
    state: VpnState,
    subtitle: &str,
    connected_seconds: f32,
    color: [f32; 3],
) {
    painter.text(
        Pos2::new(rect.center().x, 42.0),
        Align2::CENTER_CENTER,
        "CYBERGUARD PROTOCOL",
        FontId::monospace(13.0),
        Color32::from_rgb(120, 135, 165),
    );

    let title = match state {
        VpnState::Disconnected => "DISCONNECTED",
        VpnState::Connecting => "CONNECTING",
        VpnState::Connected => "PROTECTED",
        VpnState::Disconnecting => "DISCONNECTING",
    };

    let status_y = center.y + 168.0;
    painter.text(
        Pos2::new(center.x, status_y),
        Align2::CENTER_CENTER,
        title,
        FontId::monospace(22.0),
        rgba(color, 0.98),
    );

    painter.text(
        Pos2::new(center.x, status_y + 28.0),
        Align2::CENTER_CENTER,
        subtitle,
        FontId::monospace(11.5),
        Color32::from_rgb(148, 163, 184),
    );

    if state == VpnState::Connected {
        let total = connected_seconds as u64;
        let mins = (total / 60) % 60;
        let secs = total % 60;
        let hrs = total / 3600;
        let timer_str = format!("UPTIME  {:02}:{:02}:{:02}", hrs, mins, secs);
        painter.text(
            Pos2::new(center.x, status_y + 56.0),
            Align2::CENTER_CENTER,
            timer_str,
            FontId::monospace(13.0),
            rgba(color, 0.8),
        );
    }
}
