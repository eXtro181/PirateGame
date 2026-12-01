//! La Isla Oscura: die Bohlen über dem Schlund und die Spinne darunter. Die Brücke (genau schräg
//! von Südwest nach Nordost) und die runde Plattform werden flach unter allen Figuren gezeichnet,
//! Geländerpfosten und Seile stehen darüber. Wie in der Glutwacht krabbelt die Meeresspinne kopfüber
//! unter der Brücke hin und her; nähert man sich einem Brückenkopf (oder betritt die Bohlen),
//! huscht sie darunter zu diesem Kopf und springt über die Kante herauf auf den Rand – dort kämpft
//! sie (ihr Revier ist das an diesem Kopf).

use super::*;
use std::f32::consts::PI;
use sw_art::alegre::{DECK_STEP, PLAT_R};

/// Sortierzeile der Bohlen: vor allem anderen (sie liegen flach), die Spinne darunter noch davor
const DECK_SORT: f32 = -1.0e6;
/// Kriechtempo unter der Brücke, Huschen zum Brückenkopf (px/s), Dauer des Sprungs herauf (s)
const CRAWL: f32 = 36.0;
const DASH: f32 = 300.0;
const LEAP: f32 = 0.9;

/// Spinne unter der Brücke: Lage (Bogenlänge ab dem Südwestende), Richtung, Pause, Schrittklang
#[derive(Clone, Copy)]
pub struct Crawl {
    pub s: f32,
    pub dir: f32,
    pub wait: f32,
    pub step: f32,
}
impl Default for Crawl {
    fn default() -> Self {
        Crawl { s: f32::NAN, dir: 1.0, wait: 0.0, step: 0.0 }
    }
}

/// Aufstieg: unter der Brücke von `from` zu `to` (unter dem Brückenkopf), dann der Sprung auf `land`
#[derive(Clone, Copy)]
pub struct Rise {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub land: (f32, f32),
}

impl Game {
    /// Brücke: Südwestende, Richtung (Einheitsvektor nach Nordost), Länge
    fn bridge_line(&self) -> Option<((f32, f32), (f32, f32), f32)> {
        let (sw, ne) = self.world.prolog_bridge?;
        let len = (ne.0 - sw.0).hypot(ne.1 - sw.1);
        Some((sw, ((ne.0 - sw.0) / len, (ne.1 - sw.1) / len), len))
    }

    /// Kriechbereich unter der Brücke (Bogenlängen): nur über dem Abgrund
    fn crawl_range(&self) -> Option<(f32, f32)> {
        let (sw, d, len) = self.bridge_line()?;
        let ts = TS as f32;
        let abyss = |s: f32| {
            let (x, y) = (sw.0 + d.0 * s, sw.1 + d.1 * s);
            self.world.g((x / ts).floor() as i32, (y / ts).floor() as i32) == sw_art::terrain::Mat::Abyss
        };
        let (mut a, mut b) = (None, None);
        let mut s = 0.0;
        while s < len {
            if abyss(s) {
                a = a.or(Some(s));
                b = Some(s);
            }
            s += 8.0;
        }
        Some((a? + 60.0, b? - 60.0))
    }

    /// Die Spinne krabbelt kopfüber unter der Brücke (solange sie schläft)
    pub(super) fn update_spider_crawl(&mut self, dt: f32, si: usize) {
        let (Some((sw, d, _)), Some((a, b))) = (self.bridge_line(), self.crawl_range()) else { return };
        // unter der Plattform hält sie nicht inne (dort sähe man sie nicht)
        let plat = self.world.prolog_plat.map(|(x0, y0, x1, y1)| ((x0 + x1) * 0.5, (y0 + y1) * 0.5));
        let under_plat = |s: f32| plat.is_some_and(|(px, py)| (sw.0 + d.0 * s - px).hypot(sw.1 + d.1 * s - py) < PLAT_R - 20.0);
        let c = &mut self.crawl;
        if c.s.is_nan() {
            c.s = a + (b - a) * 0.4;
        }
        let mut step = false;
        if c.wait > 0.0 {
            c.wait -= dt;
        } else {
            c.s += c.dir * CRAWL * dt;
            c.step -= dt;
            if c.step <= 0.0 {
                c.step = rr(0.7, 1.2);
                step = true;
            }
            if c.s > b {
                c.s = b;
                c.dir = -1.0;
                c.wait = rr(2.5, 6.0);
            } else if c.s < a {
                c.s = a;
                c.dir = 1.0;
                c.wait = rr(2.5, 6.0);
            } else if rnd() < dt * 0.05 && !under_plat(c.s) {
                c.wait = rr(1.5, 4.0);
                if rnd() < 0.35 {
                    c.dir = -c.dir;
                }
            }
        }
        let (s, dir, wait) = (c.s, c.dir, c.wait);
        let sp = &mut self.bosses[si];
        sp.a.x = sw.0 + d.0 * s;
        sp.a.y = sw.1 + d.1 * s;
        sp.a.face(d.0 * dir, d.1 * dir);
        sp.a.anim = if wait > 0.0 { "idle" } else { "walk" };
        sp.a.frame += dt * if wait > 0.0 { 3.0 } else { 7.5 };
        let dist = (self.player.a.x - sp.a.x).hypot(self.player.a.y - sp.a.y);
        if step && dist < 700.0 && self.sfx_vol.len() < 8 {
            self.sfx_vol.push(("skitter", 0.05 + 0.13 * (1.0 - dist / 700.0)));
        }
    }

    /// Weckt die Spinne, wenn man einem Brückenkopf nahe kommt oder die Bohlen betritt: sie huscht
    /// unter der Brücke zu diesem Kopf und springt herauf (Revier = das an diesem Kopf). `true`, wenn
    /// sie geweckt wurde.
    pub(super) fn spider_wake(&mut self, si: usize) -> bool {
        let w = &self.world.prolog_walkway;
        let (Some(&h_sw), Some(&h_ne), Some((_, d, _))) = (w.first(), w.last(), self.bridge_line()) else { return false };
        let (px, py) = (self.player.a.x, self.player.a.y);
        let (dsw, dne) = ((px - h_sw.0).hypot(py - h_sw.1), (px - h_ne.0).hypot(py - h_ne.1));
        let in_arena = |k: &str| self.world.arenas.get(k).is_some_and(|a| ((px - a.x) / a.r).hypot((py - a.y) / a.ry) < 1.0);
        let near = dsw.min(dne) < 300.0 || self.world.on_deck(px, py) || in_arena("prolog") || in_arena("prolog2");
        if !near {
            return false;
        }
        // zum näheren Kopf (nach Nordost, wenn man auf der Nordostseite steht)
        let ne_side = dne <= dsw;
        let (head, key, out) = if ne_side { (h_ne, "prolog", 1.0) } else { (h_sw, "prolog2", -1.0) };
        let land = (head.0 + d.0 * out * 110.0, head.1 + d.1 * out * 110.0);
        let to = (head.0 - d.0 * out * 40.0, head.1 - d.1 * out * 40.0);
        let b = &mut self.bosses[si];
        let from = (b.a.x, b.a.y);
        if let Some(a) = self.world.arenas.get(key) {
            b.arena = (a.x, a.y, a.r, a.ry);
        }
        self.rise = Some(Rise { from, to, land });
        true
    }

    /// Aufstieg der Spinne (Intro): huschen, Sprung über die Kante, Brüllen. `true`, wenn fertig.
    pub(super) fn spider_rise(&mut self, b: &mut boss::Boss, dt: f32) -> bool {
        let Some(r) = self.rise else {
            b.under = false;
            b.hop = 0.0;
            return true;
        };
        let run = (r.to.0 - r.from.0).hypot(r.to.1 - r.from.1) / DASH;
        let t = b.st_t;
        if t < run {
            let k = (t / run.max(0.01)).min(1.0);
            b.a.x = r.from.0 + (r.to.0 - r.from.0) * k;
            b.a.y = r.from.1 + (r.to.1 - r.from.1) * k;
            b.a.face(r.to.0 - r.from.0, r.to.1 - r.from.1);
            b.a.anim = "walk";
            b.a.frame = t * 11.0;
            b.under = true;
            if (t * 9.0).floor() != ((t - dt) * 9.0).floor() && self.sfx_vol.len() < 8 {
                self.sfx_vol.push(("skitter", 0.35));
            }
            return false;
        }
        // der Satz: unter der Kante hervor, in hohem Bogen auf den Rand
        let k = ((t - run) / LEAP).min(1.0);
        let e = k * k * (3.0 - 2.0 * k);
        b.under = k < 0.35;
        b.a.x = r.to.0 + (r.land.0 - r.to.0) * e;
        b.a.y = r.to.1 + (r.land.1 - r.to.1) * e;
        b.hop = (k * PI).sin() * 120.0;
        b.a.anim = "cast";
        b.a.frame = t * 5.0;
        if k < 1.0 {
            return false;
        }
        b.under = false;
        b.hop = 0.0;
        self.rise = None;
        true
    }

    /// Bohlen über dem Schlund: Brücke (Stücke dicht an dicht) und runde Plattform flach unter allen
    /// Figuren, Geländerpfosten mit Seilen darüber
    pub(super) fn draw_prolog_decks(&self, art: &Art, f: &mut Frame) {
        if self.zone_key != Zone::Prolog {
            return;
        }
        let Some((sw, d, len)) = self.bridge_line() else { return };
        let (vx, vy, vw, vh) = f.view();
        let vis = |x: f32, y: f32, m: f32| x > vx - m && x < vx + vw + m && y > vy - m && y < vy + vh + m;
        let (cx, cy) = (sw.0 + d.0 * len * 0.5, sw.1 + d.1 * len * 0.5);
        if !vis(cx, cy, len * 0.5 + 300.0) {
            return;
        }
        if let Some(pl) = art.prop("deckPlank") {
            let n = (len / DECK_STEP).ceil() as i32;
            for k in 0..=n {
                let s = (k as f32 * DECK_STEP).min(len);
                let (x, y) = (sw.0 + d.0 * s, sw.1 + d.1 * s);
                if vis(x, y, 80.0) {
                    f.sprite_z(&pl.spr, x, y, DECK_SORT, SprOpt::default());
                }
            }
        }
        let plat = self.world.prolog_plat.map(|(x0, y0, x1, y1)| ((x0 + x1) * 0.5, (y0 + y1) * 0.5));
        if let (Some(pr), Some((px, py))) = (art.prop("deckRound"), plat) {
            f.sprite_z(&pr.spr, px, py, DECK_SORT + 1.0, SprOpt::default());
        }
        // Geländer: Pfosten an beiden Rändern der Brücke (nicht über der Plattform), Seile dazwischen
        let Some(post) = art.prop("deckPost") else { return };
        let side = (-d.1, d.0);
        let hw = sw_art::alegre::DECK_W * 0.5 - 3.0;
        let on_plat = |x: f32, y: f32| plat.is_some_and(|(px, py)| (x - px).hypot(y - py) < PLAT_R - 6.0);
        for sg in [-1.0f32, 1.0] {
            let mut prev: Option<(f32, f32)> = None;
            let mut s = 20.0;
            while s <= len - 20.0 {
                let (x, y) = (sw.0 + d.0 * s + side.0 * hw * sg, sw.1 + d.1 * s + side.1 * hw * sg);
                if on_plat(x, y) {
                    prev = None;
                } else {
                    if vis(x, y, 60.0) {
                        f.sprite_z(&post.spr, x, y, y, SprOpt::default());
                    }
                    if let Some(p) = prev {
                        if vis(x, y, 80.0) {
                            rope(f, (p.0, p.1 - 15.0), (x, y - 15.0));
                        }
                    }
                    prev = Some((x, y));
                }
                s += 64.0;
            }
        }
        // Pfosten rund um die Plattform (bis an die Brücke)
        if let Some((px, py)) = plat {
            let mut prev: Option<(f32, f32)> = None;
            for k in 0..=24 {
                let a = k as f32 * PI / 12.0;
                let (x, y) = (px + a.cos() * (PLAT_R - 8.0), py + a.sin() * (PLAT_R - 8.0));
                // Lücken, wo die Brücke ansetzt
                let along = ((x - px) * d.0 + (y - py) * d.1).abs();
                let across = ((x - px) * side.0 + (y - py) * side.1).abs();
                if across < hw + 14.0 && along > 40.0 {
                    prev = None;
                    continue;
                }
                if vis(x, y, 60.0) {
                    f.sprite_z(&post.spr, x, y, y, SprOpt::default());
                }
                if let Some(p) = prev {
                    rope(f, (p.0, p.1 - 15.0), (x, y - 15.0));
                }
                prev = Some((x, y));
            }
        }
    }

    /// Die Spinne kopfüber unter der Brücke (dunkler, die Bohlen verdecken den Leib zum Teil)
    pub(super) fn draw_spider_under(&self, art: &Art, f: &mut Frame, b: &boss::Boss) {
        let Some(sh) = art.chars.get(b.monster) else { return };
        if sh.f.is_empty() {
            return;
        }
        let ai = anim_index(if b.a.anim == "walk" { "walk" } else { "idle" });
        let dir = b.a.dir();
        let n = sh.f[dir.min(2)][ai].len().max(1);
        let s = sh.get(dir, ai, (b.a.frame.max(0.0) as usize) % n);
        let fl = if b.a.flash > 0.0 { flags::FLASH } else { 0 };
        // unter den Bohlen hängend: im Bild ein Stück tiefer als die Brücke (die Bohlen verdecken die Füße)
        f.sprite_z(&s, b.a.x, b.a.y + 46.0, DECK_SORT - 1.0, SprOpt { rot: PI, flip: !b.a.flip(), flags: fl, tint: [175, 175, 195, 255], ev: 0.0, ..Default::default() });
        let c = super::data::el_col(b.el);
        f.light(LightDef { x: b.a.x, y: b.a.y + 40.0, z: 20.0, r: 170.0, col: [c[0] * 0.7, c[1] * 0.7, c[2] * 0.7], flicker: 0.2 });
    }
}

/// Seil zwischen zwei Pfosten (leicht durchhängend, Weltliste)
fn rope(f: &mut Frame, a: (f32, f32), b: (f32, f32)) {
    let n = 6;
    for k in 0..n {
        let (u0, u1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let sag = |u: f32| (u * PI).sin() * 5.0;
        let p0 = (a.0 + (b.0 - a.0) * u0, a.1 + (b.1 - a.1) * u0 + sag(u0));
        let p1 = (a.0 + (b.0 - a.0) * u1, a.1 + (b.1 - a.1) * u1 + sag(u1));
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        let l = dx.hypot(dy).max(0.5);
        let (nx, ny) = (-dy / l * 0.8, dx / l * 0.8);
        let mut q = Frame::quad_rect(0.0, 0.0, 1.0, 1.0, [96, 78, 50, 255], modes::SOLID, 0);
        q.p = [[p0.0 + nx, p0.1 + ny], [p1.0 + nx, p1.1 + ny], [p1.0 - nx, p1.1 - ny], [p0.0 - nx, p0.1 - ny]];
        f.world_q(p0.1.max(p1.1) + 1.0, q);
    }
}
