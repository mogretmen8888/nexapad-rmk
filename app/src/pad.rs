//! v17'nin 3D macropad'i: ayni izdusum (egim .3, derinlik 1500) ve ayni olculer.
use crate::paint::*;
use crate::App;
use eframe::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2};
use std::time::Instant;

/// Tus basma animasyonu (v17 hit)
#[derive(Clone, Copy)]
pub struct Anim {
    start: Instant,
    up: Option<Instant>,
    pub mouse: bool,
}

impl Anim {
    pub fn new(mouse: bool) -> Self {
        Self { start: Instant::now(), up: None, mouse }
    }
    pub fn release(&mut self) {
        self.up.get_or_insert_with(Instant::now);
    }
    /// (cokme miktari, halka ilerlemesi, bitti mi)
    pub fn value(&self) -> (f32, bool) {
        let now = Instant::now();
        let min = self.start + std::time::Duration::from_millis(70);
        match self.up.map(|u| u.max(min)) {
            Some(r) if now >= r => {
                let d = now.duration_since(r).as_secs_f32() * 1000.0;
                ((-d / 95.0).exp() * (d / 48.0).cos(), d > 420.0)
            }
            _ => {
                let x = (now.duration_since(self.start).as_secs_f32() * 1000.0 / 70.0).min(1.0);
                (1.0 - (1.0 - x).powi(3), false)
            }
        }
    }
}

/// tus konumu: (sutun, satir, genislik, yukseklik) - layout::KEYS sirasiyla
const POS: [(f32, f32, f32, f32); 17] = [
    (0., 0., 1., 1.), (1., 0., 1., 1.), (2., 0., 1., 1.), (3., 0., 1., 1.),
    (0., 1., 1., 1.), (1., 1., 1., 1.), (2., 1., 1., 1.), (3., 1., 1., 2.),
    (0., 2., 1., 1.), (1., 2., 1., 1.), (2., 2., 1., 1.),
    (0., 3., 1., 1.), (1., 3., 1., 1.), (2., 3., 1., 1.), (3., 3., 1., 2.),
    (0., 4., 2., 1.), (2., 4., 1., 1.),
];

struct Proj {
    origin: Pos2,
    zoom: f32,
}

impl Proj {
    fn point(&self, x: f32, y: f32, z: f32) -> Pos2 {
        let (sa, ca) = 0.3f32.sin_cos();
        let k = 1500.0 / (1500.0 - (y * sa + z * ca));
        // v17: 600x590 kutu, scale(.95) merkezden
        let p = vec2(300.0 + x * k, 290.0 + (y * ca - z * sa) * k);
        self.origin + (vec2(300.0, 295.0) + (p - vec2(300.0, 295.0)) * 0.95) * self.zoom
    }
    fn path(&self, ring: &[(f32, f32)], z: f32) -> Vec<Pos2> {
        ring.iter().map(|&(x, y)| self.point(x, y, z)).collect()
    }
}

fn ring(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)]
        .iter()
        .flat_map(|&(cx, cy, a0)| {
            [0.0f32, 30.0, 60.0, 90.0].map(|d| {
                let q = (a0 + d).to_radians();
                (cx + r * q.cos(), cy + r * q.sin())
            })
        })
        .collect()
}

/// yan yuzler: arkadan one dogru, isik yonune gore tonlanmis
fn solid(ui: &Ui, pr: &Proj, lo: &[(f32, f32)], zlo: f32, hi: &[(f32, f32)], zhi: f32, base: [f32; 3]) {
    let n = lo.len();
    let mut faces: Vec<(f32, [Pos2; 4], Color32)> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            let (p, q) = (lo[i], lo[j]);
            let (nx, ny) = (q.1 - p.1, p.0 - q.0);
            let l = (nx * nx + ny * ny).sqrt().max(1e-3);
            let m = 1.0 + 0.22 * (-nx / l) - 0.18 * (ny / l);
            let c = base.map(|v| (v * m).clamp(0.0, 255.0) as u8);
            let quad = [pr.point(p.0, p.1, zlo), pr.point(q.0, q.1, zlo), pr.point(hi[j].0, hi[j].1, zhi), pr.point(hi[i].0, hi[i].1, zhi)];
            (p.1 + q.1, quad, Color32::from_rgb(c[0], c[1], c[2]))
        })
        .collect();
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, quad, color) in faces {
        // ince cizgi dikis yerlerini kapatir
        let mut m = eframe::egui::epaint::Mesh::default();
        for p in quad {
            m.colored_vertex(p, color);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        ui.painter().add(Shape::mesh(m));
        for k in 0..4 {
            if quad[k].distance(quad[(k + 1) % 4]) > 0.5 {
                ui.painter().line_segment([quad[k], quad[(k + 1) % 4]], Stroke::new(0.6_f32, color));
            }
        }
    }
}

fn circle(cx: f32, cy: f32, r: f32, rib: f32) -> Vec<(f32, f32)> {
    (0..72)
        .map(|i| {
            let q = i as f32 / 72.0 * std::f32::consts::TAU;
            let r = r - if i % 2 == 1 { rib } else { 0.0 };
            (cx + r * q.cos(), cy + r * q.sin())
        })
        .collect()
}

fn mix(a: Color32, b: [f32; 3], q: f32) -> [f32; 3] {
    let a = [a.r(), a.g(), a.b()];
    std::array::from_fn(|i| a[i] as f32 * q + b[i] * (1.0 - q))
}

/// Uzun adlar alt satira gecer, gerekirse yazi kuculur (v17 wrap)
fn wrap(name: &str, w: f32) -> (f32, Vec<String>) {
    let mut fs = 15.0f32;
    loop {
        let max = (((w - 32.0) / (fs * 0.62)).floor() as usize).max(3);
        let mut out = vec![String::new()];
        for part in name.split_inclusive([' ', '+', '_', '(']) {
            let mut p = part.to_string();
            let last = out.last().unwrap();
            if !last.is_empty() && format!("{last}{p}").trim_end().chars().count() > max {
                out.push(String::new());
            }
            while p.trim_end().chars().count() > max {
                *out.last_mut().unwrap() = p.chars().take(max).collect();
                out.push(String::new());
                p = p.chars().skip(max).collect();
            }
            out.last_mut().unwrap().push_str(&p);
        }
        if out.len() <= 3 || fs <= 10.0 {
            out.truncate(4);
            return (fs, out);
        }
        fs -= 1.0;
    }
}

impl App {
    /// min: v17'deki 600x590 kutunun sol ust kosesi. test: tus testi sayfasindaki kopya
    pub fn pad(&mut self, ui: &mut Ui, min: Pos2, test: bool) {
        let dark = !self.settings.light_theme;
        let zoom = self.pad_zoom;
        let pr = Proj { origin: min, zoom };
        let p = ui.painter().clone();
        let wide = crate::layout::model() == crate::layout::M36;
        soft(ui, &pr.path(&if wide { ring(-288., -134., 576., 316., 30.) } else { ring(-196., -226., 392., 500., 30.) }, -40.), Color32::BLACK, 0.45, 30.0 * zoom, false);
        let outer = if wide { ring(-294., -156., 588., 312., 24.) } else { ring(-202., -248., 404., 496., 24.) };
        solid(ui, &pr, &outer, -30., &outer, 0., if dark { [44., 46., 52.] } else { [128., 132., 141.] });
        let top = pr.path(&outer, 0.);
        if !test {
            self.solid.push(Rect::from_points(&top));
        }
        fill(ui, &top, if dark { hex(0x3a3d44) } else { hex(0xaeb2ba) }, Stroke::NONE);
        // metal degrade
        gradient(ui, &top, |v| {
            let t = (v.x + v.y) / 2.0;
            if t < 0.4 {
                white((56.0 * (1.0 - t / 0.4)) as u8)
            } else {
                Color32::from_black_alpha((64.0 * (t - 0.4) / 0.6) as u8)
            }
        });
        p.add(Shape::closed_line(top, Stroke::new(1.2_f32, white(71))));
        fill(ui, &pr.path(&if wide { ring(-280., -142., 560., 284., 12.) } else { ring(-188., -234., 376., 468., 12.) }, 0.), hex(0x0c0d10), Stroke::new(3.0_f32, Color32::from_black_alpha(153)));

        let geo = |i: usize| {
            let (c, r, w, h) = if wide { ((i % 6) as f32, (i / 6) as f32, 1., 1.) } else { POS[i] };
            let (x0, y0) = if wide { (-276.0, -138.0) } else { (-184.0, -230.0) };
            (x0 + c * 92.0, y0 + r * 92.0, w * 92.0 - 5.0, h * 92.0 - 5.0)
        };
        // isik haleleri tum tuslarin altinda
        for i in 0..crate::layout::count() {
            let (x, y, w, h) = geo(i);
            if let Some((c, level)) = self.led(i) {
                let a = if self.anims[i].is_some() { 1.0 } else if dark { 0.95 } else { 0.55 };
                soft(ui, &pr.path(&ring(x - 1., y + 3., w + 10., h + 8., 18.), 0.), c, a * 0.75 * level, 13.0 * zoom, dark);
            }
        }
        for i in 0..crate::layout::count() {
            let (x, y, w, h) = geo(i);
            let led = self.led(i);
            let (c, level) = led.unwrap_or((hex(0x3a3a3a), 0.0));
            let on = if test { self.pressed(i) } else { self.tab != crate::home::HOME && self.selection() >> i & 1 == 1 };
            let dn = self.anims[i].map_or(0.0, |a| a.value().0);
            let knob = wide && i == crate::layout::ENCODER;
            let lo = ring(x + 1., y + 1., w - 2., h - 2., if knob { w / 2. - 1. } else { 9. });
            let hi = if knob {
                ring(x + 9. + dn, y + 7. + dn * 4., w - 18. - dn * 2., w - 18. - dn * 2., w / 2. - 9. - dn)
            } else {
                ring(x + 9. + dn, y + 5. + dn * 4., w - 18. - dn * 2., h - 17., 9.)
            };
            let z = 24.0 - dn * 14.0;
            if knob {
                // macropad_6x3.scad sapka(): tirtikli silindir, pahli ust, isaret noktasi
                let (cx, cy, kz) = (x + w / 2., y + h / 2., 52.0 - dn * 14.0);
                let col: [f32; 3] = if dark { [62., 64., 72.] } else { [150., 154., 163.] };
                soft(ui, &pr.path(&circle(cx + 5., cy + 9., 45., 0.), -2.), Color32::BLACK, 0.5, 9.0 * zoom, false);
                let (lo, mid) = (circle(cx, cy, 41., 3.), circle(cx, cy, 41., 3.));
                solid(ui, &pr, &lo, 2., &mid, kz - 5., col);
                solid(ui, &pr, &mid, kz - 5., &circle(cx, cy, 36., 0.), kz, col.map(|c| c + 14.));
                let top = pr.path(&circle(cx, cy, 36., 0.), kz);
                let line = if on { Color32::WHITE } else { white(56) };
                fill(ui, &top, if dark { hex(0x4a4d56) } else { hex(0x8e929c) }, Stroke::new(if on { 2.5_f32 } else { 1.0 }, line));
                // iki adim = bir birim (18 derece)
                let a = ((self.enc_steps / 2) as f32 * 18.0 - 90.0).to_radians();
                p.circle_filled(pr.point(cx + a.cos() * 25., cy + a.sin() * 25., kz), 3.5 * zoom, Color32::WHITE);
                let name = self.key_name(self.layer, i);
                text(ui, pr.point(cx, cy, kz), Align2::CENTER_CENTER, &name, bold(12.0 * zoom), Color32::WHITE);
                if on && !test && self.tab == 0 && self.menu == 0 {
                    let c = pr.point(cx, cy, kz);
                    for (d, title) in ["Sola çevir", "Sağa çevir"].into_iter().enumerate() {
                        let code = self.encoder[self.layer][d];
                        let label = crate::keycodes::legend(code).0.to_string();
                        let w = width(ui, &label, bold(15.0)) + 58.0;
                        let min = if d == 0 { pos2(c.x - 52.0 * zoom - w, c.y - 20.0) } else { pos2(c.x - w / 2.0, c.y - 92.0 * zoom) };
                        let area = Rect::from_min_size(min, vec2(w, 40.0));
                        let sel = self.enc_dir == Some(d);
                        let t = crate::paint::theme(self.settings.light_theme);
                        let (bg, fg) = if sel { (t.primary, t.on_primary) } else { (t.seg, t.text) };
                        let r = ui.interact(area, ui.id().with(("enc", d)), eframe::egui::Sense::click()).on_hover_text(title);
                        let front = ui.painter();
                        front.rect_filled(area, 20.0, t.panel);
                        front.rect_filled(area, 20.0, bg);
                        // donus oku (sola: saat yonunun tersi)
                        let o = pos2(area.left() + 23.0, area.center().y);
                        let m = if d == 0 { 1.0 } else { -1.0 };
                        let pts: Vec<Pos2> = (0..=20).map(|i| {
                            let a = (-150.0 + i as f32 * 14.0).to_radians();
                            pos2(o.x + m * 7.0 * a.cos(), o.y + 7.0 * a.sin())
                        }).collect();
                        let tip = pts[0];
                        let ink = Stroke::new(2.0_f32, fg.gamma_multiply(0.7));
                        front.add(eframe::egui::Shape::line(pts, ink));
                        front.line_segment([tip, tip + vec2(0.0, -5.0)], ink);
                        front.line_segment([tip, tip + vec2(m * 5.0, 0.0)], ink);
                        text(ui, pos2(area.left() + 38.0, area.center().y), Align2::LEFT_CENTER, &label, bold(15.0), fg);
                        self.solid.push(area);
                        if r.clicked() {
                            self.enc_dir = Some(d);
                        }
                    }
                }
                continue;
            }
            soft(ui, &pr.path(&ring(x + 5., y + 9., w - 6., h - 6., 12.), 1.), Color32::BLACK, 0.5, 9.0 * zoom, false);
            let unlit: [f32; 3] = if dark { [104., 106., 114.] } else { [196., 199., 205.] };
            let lit = mix(c, [255.; 3], 0.96);
            let side: [f32; 3] = std::array::from_fn(|k| unlit[k] + (lit[k] - unlit[k]) * level);
            solid(ui, &pr, &lo, 2., &hi, z, side);
            // alt golge / parlama degradesi
            gradient(ui, &pr.path(&lo, 2.), |v| {
                if v.y < 0.65 {
                    Color32::from_black_alpha((36.0 * (1.0 - v.y / 0.65)) as u8)
                } else {
                    white((28.0 * (v.y - 0.65) / 0.35) as u8)
                }
            });
            // yan yuzleri gradyan ortmesin diye kapak en son
            let top = pr.path(&hi, z);
            fill(ui, &top, if test && on { hex(0x55555a) } else { hex(0x1c1c1e) }, Stroke::NONE);
            gradient(ui, &top, |v| {
                let t = v.x * 0.3 + v.y * 0.85;
                if t < 0.55 {
                    Color32::from_black_alpha((41.0 * (1.0 - t / 0.55).clamp(0.0, 1.0)) as u8)
                } else {
                    white((28.0 * ((t - 0.55) / 0.45).min(1.0)) as u8)
                }
            });
            let line = if on {
                Color32::WHITE
            } else {
                let q = mix(c, [41.; 3], level);
                if level > 0.0 { Color32::from_rgb(q[0] as u8, q[1] as u8, q[2] as u8) } else { white(41) }
            };
            p.add(Shape::closed_line(top, Stroke::new(if on { 2.5_f32 } else { 1.0 }, line)));
            let name = self.key_name(self.layer, i);
            let (fs, lines) = wrap(&name, w);
            let base = pr.point(x + 19. + dn, y + 27. + dn * 4., z);
            let color = if test && self.seen[i] { hex(0xffc15e) } else if !test && self.inherited(self.layer, i) { Color32::from_white_alpha(48) } else { Color32::WHITE };
            for (n, l) in lines.iter().enumerate() {
                // SVG y'si taban cizgisidir
                text(ui, base + vec2(0.0, n as f32 * (fs + 1.0) * 0.95 + fs * 0.22) * zoom, Align2::LEFT_BOTTOM, l.trim(), bold(fs * 0.95 * zoom), color);
            }
        }
        // dokunma alanlari (giris ekraninda pad yalnizca resimdir, tiklama karta gider)
        let touch = if self.tab == crate::home::HOME { 0 } else { crate::layout::count() };
        for i in 0..touch {
            let (x, y, w, h) = geo(i);
            let area = Rect::from_min_max(pr.point(x + 9., y + 5., 24.), pr.point(x + w - 9., y + h - 12., 24.));
            let r = ui.interact(area, eframe::egui::Id::new(("pad", test, i)), eframe::egui::Sense::click());
            if r.is_pointer_button_down_on() && self.anims[i].map_or(true, |a| a.up.is_some() && !r.clicked()) && ui.input(|i| i.pointer.primary_pressed()) {
                self.anims[i] = Some(Anim::new(true));
                if !test && !ui.input(|i| i.modifiers.command || i.modifiers.shift) {
                    self.click_key(i, false);
                }
            }
            if wide && i == crate::layout::ENCODER {
                if r.hovered() {
                    self.enc_steps += ui.input(|i| i.events.iter().map(|e| match e {
                        eframe::egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => delta.y.signum() as i32,
                        _ => 0,
                    }).sum::<i32>());
                }
                
            }
            if r.clicked() && !test {
                self.enc_dir = None;
                let add = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                self.click_key(i, add);
            }
        }
    }
}

/// renk carki: doygunluk merkezden 150px'te tam (v17 nokta yaricapi)
pub fn wheel(ui: &Ui, center: Pos2, hsv: impl Fn(f32, f32) -> Color32) {
    const SEG: u32 = 96;
    const RINGS: u32 = 12;
    let mut m = eframe::egui::epaint::Mesh::default();
    for r in 0..=RINGS {
        let f = r as f32 / RINGS as f32;
        for s in 0..=SEG {
            let h = s as f32 / SEG as f32;
            let a = h * std::f32::consts::TAU;
            m.colored_vertex(center + Vec2::angled(a) * (f * 180.0), hsv(h, f));
        }
    }
    for r in 0..RINGS {
        for s in 0..SEG {
            let a = r * (SEG + 1) + s;
            let b = a + SEG + 1;
            m.add_triangle(a, b, a + 1);
            m.add_triangle(a + 1, b, b + 1);
        }
    }
    ui.painter().add(Shape::mesh(m));
    ui.painter().circle_stroke(pos2(center.x, center.y), 180.0, Stroke::new(1.0_f32, Color32::from_black_alpha(60)));
}
