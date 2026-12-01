//! Prolog (Nutzerwunsch): Wer die Ertrunkenen von Stillwasser angreift, bringt das ganze Dorf gegen
//! sich auf – sie sind viel zu stark. Erschlagen sie einen, hängen sie den Leichnam am Galgenweg
//! auf und stehen stumm darunter; dann sinkt die Nacht herab, die Menge verläuft sich im Nebel,
//! und der Fährmann kommt mit seiner Laterne vom Steg herauf, schneidet den Strick durch und trägt
//! den Leichnam zu seiner Barke (Entwurf 4). Auf der Spinneninsel übernimmt die Spinne – von da an
//! wie die Niederlage gegen sie (`coffin.rs`): einspinnen, zum Sarg auf dem Abgrund-Steg schleifen,
//! hinein, Deckel zu, die Arme ziehen den Sarg in die Tiefe. Ist die Spinne tot, blendet es ab.

use super::draw::draw_char;
use super::fx::*;
use super::*;

/// Schlüssel des Dorfs in `Save::hostile`
pub const TOWN: &str = "stillwasser";

/// Zeitplan (s ab dem Tod)
const DRAG_T: f32 = 1.4; // die Menge stürzt sich auf den Leichnam, es wird schwarz
const BLACK: f32 = 2.4; // schwarz: der Leichnam hängt jetzt am Galgen
const SHOW: f32 = 3.3; // aufgeblendet
const NIGHT0: f32 = 7.2; // die Nacht sinkt herab, die Menge geht
const NIGHT1: f32 = 10.2; // tiefe Nacht
const SPIDER0: f32 = 10.6; // der Fährmann kommt mit seiner Laterne vom Steg herauf
const SPIDER1: f32 = 14.6; // er steht unter dem Galgen
const CUT: f32 = 15.6; // er schneidet den Strick durch
const LAND: f32 = 16.05; // der Leichnam schlägt auf
const CARRY: f32 = 17.0; // er hebt ihn auf, es wird schwarz
pub const END: f32 = 18.6; // weiter mit der Sarg-Sequenz auf der Spinneninsel
/// ohne Spinne: so lange dauert das Abblenden nach der Nacht
const FADE_END: f32 = 12.4;

/// Haken des mittleren Gehängten (px über dem Galgenfuß), Länge des Stricks bis zum Kopf
const HOOK_Y: f32 = 118.0;
const ROPE: f32 = 10.0;

/// Ausgang eines Bilds der Galgen-Sequenz
pub enum Step {
    Go,
    /// weiter mit der Niederlage am Sarg
    Coffin,
    /// ohne Spinne: der Prolog endet
    End,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn part(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a).max(1e-4)).clamp(0.0, 1.0)
}

/// Wo der Leichnam nach dem Schnitt landet (x)
/// Punkt und Richtung bei Anteil `k` (0…1) der Weglänge eines Linienzugs
fn along_path(path: &[(f32, f32)], k: f32) -> (f32, f32, f32, f32) {
    let len: f32 = path.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    let mut rest = k.clamp(0.0, 1.0) * len;
    for w in path.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let l = dx.hypot(dy);
        if rest <= l && l > 0.0 {
            let u = rest / l;
            return (w[0].0 + dx * u, w[0].1 + dy * u, dx, dy);
        }
        rest -= l;
    }
    let n = path.len();
    let (a, b) = (path[n.saturating_sub(2)], path[n - 1]);
    (b.0, b.1, b.0 - a.0, b.1 - a.1)
}

fn land_x(gx: f32) -> f32 {
    gx + 6.0
}

/// Stimmung der Galgennacht: Mond hinter Wolken, schwarzer Nebel, nur Fackeln und Pilze leuchten
pub fn night_k(t: f32) -> f32 {
    smooth(part(t, NIGHT0, NIGHT1))
}

impl Game {
    /// Galgen, an dem der Leichnam hängt: der Galgen auf dem Galgenplatz von La Isla Alegre
    fn gallows_prop(&self) -> Option<usize> {
        let ax = self.world.prolog_split;
        self.world
            .props
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind.starts_with("gallows") && !p.hidden && self.world.zone_at(p.x, p.y) == Zone::Prolog && p.x < ax)
            .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
            .map(|(i, _)| i)
    }

    /// Tod durch die Ertrunkenen: die Galgen-Sequenz beginnen (sonst die Niederlage am Sarg)
    pub fn start_gallows(&mut self) {
        let Some(pi) = self.gallows_prop() else {
            self.start_coffin(true);
            return;
        };
        self.lock = None;
        self.shots.clear();
        self.player.a.flash = 0.0;
        let (x0, y0) = (self.player.a.x, self.player.a.y);
        bevy::log::info!("Prolog: am Galgen gerichtet (Galgen {pi})");
        self.cutscene = Some(Cut::Gallows { t: 0.0, pi, x0, y0 });
    }

    /// Schwarz: der Leichnam hängt am Galgen, der Mob ist fort (die Menge zeichnet die Sequenz)
    fn gallows_setup(&mut self, pi: usize) {
        let (gx, gy) = (self.world.props[pi].x, self.world.props[pi].y);
        self.world.hang_free = Some(pi);
        for e in self.enemies.iter_mut() {
            if e.folk == Some(TOWN) {
                e.valid = false;
            }
        }
        self.player.hidden = true;
        self.player.a.x = gx;
        self.player.a.y = gy + 6.0;
        self.cam_f = (gx, gy - 56.0);
        self.fx.clear();
    }

    /// Ein Bild der Galgen-Sequenz.
    pub(super) fn update_gallows(&mut self, t0: f32, t: f32, pi: usize, from: (f32, f32)) -> Step {
        let crossed = |m: f32| t0 < m && t >= m;
        let (gx, gy) = (self.world.props[pi].x, self.world.props[pi].y);
        let land = (gx + 6.0, gy + 18.0);
        let spider_alive = self.bosses.iter().any(|b| b.key == "spider" && !b.dead());
        // ---- erschlagen: die Menge stürzt sich auf den Leichnam, es wird schwarz
        if t < BLACK {
            self.cam_hold = Some((from.0, from.1 - 20.0));
            self.ui.fade = smooth(part(t, DRAG_T, BLACK - 0.1));
        }
        if crossed(DRAG_T + 0.3) {
            self.sfx("crush");
        }
        if crossed(BLACK) {
            self.gallows_setup(pi);
            self.sfx("creak");
        }
        if t >= BLACK {
            self.cam_hold = Some((gx, gy - 56.0));
            let fade_in = 1.0 - smooth(part(t, BLACK + 0.25, SHOW));
            let fade_out = if spider_alive { 0.0 } else { smooth(part(t, NIGHT1, FADE_END)) };
            self.ui.fade = fade_in.max(fade_out);
        }
        // ---- am Galgen: Glocke, Gemurmel der Menge, dann die Nacht
        if crossed(SHOW + 0.4) {
            self.sfx("bell");
        }
        if crossed(SHOW + 0.9) {
            self.ui.whisper("Stillwasser vergibt nicht.");
        }
        if t > SHOW && t < NIGHT0 + 1.6 && (t * 0.85).floor() != (t0 * 0.85).floor() && self.sfx_vol.len() < 8 {
            self.sfx_vol.push(("rustle", 0.22));
        }
        if crossed(NIGHT0) {
            self.sfx("bell");
            self.ui.whisper("… die Nacht sinkt über den Galgenplatz …");
        }
        if !spider_alive {
            return if t >= FADE_END { Step::End } else { Step::Go };
        }
        // ---- der Fährmann kommt mit seiner Laterne herauf und schneidet den Strick durch
        if crossed(SPIDER0 + 0.6) {
            self.ui.whisper("… eine Laterne schwankt den Weg vom Steg herauf …");
        }
        if t >= SPIDER0 && t < SPIDER1 && (t * 1.6).floor() != (t0 * 1.6).floor() && self.sfx_vol.len() < 8 {
            self.sfx_vol.push(("rustle", 0.25));
        }
        if crossed(SPIDER1) {
            self.sfx("chain");
        }
        if crossed(CUT) {
            self.sfx("crit");
            self.fx.burst("dust", gx, gy - HOOK_Y + 6.0, 6, BurstOpt { speed: Some(40.0), up: Some(10.0), col: Some([0.5, 0.4, 0.28, 0.9]), ..Default::default() });
        }
        if crossed(LAND) {
            self.sfx("thud");
            self.shake(4.0);
            self.fx.burst("dust", land.0, land.1, 12, BurstOpt { speed: Some(70.0), up: Some(30.0), ..Default::default() });
            // ab jetzt liegt der Leichnam als Spielfigur am Boden (die Sarg-Sequenz übernimmt ihn)
            self.player.hidden = false;
            self.player.a.x = land.0;
            self.player.a.y = land.1;
            self.player.state = PS::Dead;
            self.player.a.anim = "dead";
            self.player.a.frame = 0.0;
        }
        // er hebt den Leichnam auf und trägt ihn zur Barke – schwarz
        if crossed(CARRY - 0.3) {
            self.ui.whisper("Der Fährmann hebt dich auf. „Die Wächterin wartet schon.“ Dann das Plätschern der Ruder …");
        }
        if t >= CARRY {
            self.ui.fade = smooth(part(t, CARRY, END - 0.3));
        }
        if t >= END {
            Step::Coffin
        } else {
            Step::Go
        }
    }

    /// Testlauf (`&prolog&gallows=<s>`): das Dorf ist feindlich, die Ertrunkenen erschlagen einen,
    /// die Sequenz beginnt ab Sekunde `t`.
    pub fn debug_gallows(&mut self, t: f32) {
        if !self.save.prolog {
            return;
        }
        if !self.save.hostile.iter().any(|h| h == TOWN) {
            self.save.hostile.push(TOWN.into());
        }
        self.folk_kill = true;
        self.player.hp = 0.0;
        self.player_died();
        self.coffin_due = false;
        self.start_gallows();
        if let Some(Cut::Gallows { t: ref mut ct, pi, .. }) = self.cutscene {
            *ct = t;
            if t >= BLACK {
                self.gallows_setup(pi);
                self.ui.fade = 0.0;
            }
        }
        self.ui.banners.clear();
    }

    /// Der Gehängte, der Strick, die stumme Menge mit Fackeln.
    pub(super) fn draw_gallows(&self, art: &Art, f: &mut Frame) {
        let Some(Cut::Gallows { t, pi, .. }) = self.cutscene else { return };
        if t < BLACK {
            return;
        }
        let (gx, gy) = (self.world.props[pi].x, self.world.props[pi].y);
        let hook = (gx, gy - HOOK_Y);
        // ---- der Gehängte (bis er fällt): das Leichen-Bild der Spielfigur (ohne Waffe, fahl) liegt
        // im Bogen um 90° gedreht – aufgerichtet hängt es mit dem Kopf am Strick und pendelt leicht
        if t < LAND {
            let sh = &art.player;
            if !sh.f.is_empty() {
                let s = sh.get(0, anim_index("dead"), 0);
                let sway = if t > CUT { 0.0 } else { (t * 1.25).sin() * 0.055 + (t * 0.55).sin() * 0.025 };
                let fall = if t > CUT { let u = (t - CUT) / (LAND - CUT); u * u * 74.0 } else { 0.0 };
                // die unterste Zeile des Liegebilds trägt die Blutlache: weglassen
                let cut = (5.0 / s.h as f32).min(0.2);
                let (w, hc) = (s.w as f32, s.h as f32 * (1.0 - cut));
                let (ax, ay) = (s.ax as f32, s.ay as f32);
                let body = w;
                let foot_y = hook.1 + ROPE + body + fall;
                let mut q = Frame::quad_spr(&s, 0.0, 0.0, &SprOpt { cut_bottom: cut, flags: flags::HERO, ev: (gy - foot_y).max(0.0), ..Default::default() });
                // Kopf (rechte Bildkante) nach oben drehen, dann am Hals unter den Haken hängen
                let (nx, ny) = (hc * 0.5 - ay, -(w - ax));
                let (ps, pc) = sway.sin_cos();
                for c in q.p.iter_mut() {
                    let (rx, ry) = (c[1] - nx, -c[0] - ny + ROPE);
                    c[0] = hook.0 + rx * pc - ry * ps;
                    c[1] = hook.1 + rx * ps + ry * pc + fall;
                }
                f.shadow(hook.0, gy + 2.0, 9.0, 3.0, 0.22 + 0.25 * (fall / 74.0));
                f.world_q(gy + 1.0, q);
                // Strick (bis zum Biss)
                let col = [74, 56, 38, 255];
                if t < CUT {
                    let len = ROPE + 3.0;
                    for k in 0..(len as i32) {
                        let k = k as f32;
                        f.world_q(gy + 1.1, Frame::quad_rect(hook.0 - ps * k - 0.75, hook.1 + pc * k, 1.5, 1.2, col, modes::SOLID, 0));
                    }
                } else {
                    // der Rest des Stricks hängt am Haken
                    f.world_q(gy + 1.1, Frame::quad_rect(hook.0 - 0.75, hook.1, 1.5, 5.0, col, modes::SOLID, 0));
                }
            }
        }
        // ---- der Fährmann: vom Steg herauf, mit Laterne; schneidet den Strick, beugt sich zum Leichnam
        if t >= SPIDER0 {
            if let Some(sh) = art.chars.get("ferryman") {
                // den Weg herauf, über die Kuppentreppe, bis neben den Galgen
                let fallback = [(gx - 40.0, gy + 320.0), (gx + 34.0, gy + 4.0)];
                let path: &[(f32, f32)] = if self.world.prolog_gallows_walk.len() >= 2 { &self.world.prolog_gallows_walk } else { &fallback };
                let stand = path[path.len() - 1];
                let k = part(t, SPIDER0, SPIDER1);
                let (x, y, dx, dy) = along_path(path, k);
                let mut act = Actor::new(x, y);
                if k < 1.0 {
                    act.face(dx, dy);
                    act.anim = "walk";
                    act.frame = t * 7.0;
                } else if t < CUT + 0.25 {
                    act.face(gx - stand.0, -1.0);
                    act.anim = "atk";
                    act.frame = (part(t, SPIDER1 + 0.3, CUT) * 3.0).min(2.9);
                } else {
                    act.face(land_x(gx) - stand.0, 0.4);
                    act.anim = "idle";
                    act.frame = t * 2.0;
                }
                draw_char(f, sh, &act, 0, [255, 255, 255, 255], 0.35);
                f.glow(act.x + 9.0, act.y - 28.0, 6.0, [170, 255, 240, 220]);
                f.light(LightDef { x: act.x + 9.0, y: act.y, z: 34.0, r: 190.0, col: [0.55, 1.05, 0.95], flicker: 0.1 });
            }
        }
        // ---- die Menge: stumm unter dem Galgen, den Blick hinauf; mit der Nacht geht sie fort
        let presets = ["drownA", "drownB", "drownKeeper", "drownC", "drownD", "drownA", "drownB", "drownC"];
        let n = presets.len();
        for (k, pr) in presets.iter().enumerate() {
            let fade0 = NIGHT0 + 0.4 + k as f32 * 0.32;
            let gone = part(t, fade0, fade0 + 1.4);
            if gone >= 1.0 {
                continue;
            }
            let Some(sh) = art.chars.get(*pr) else { continue };
            let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / (n - 1) as f32);
            let r = 92.0 + ((k * 37) % 23) as f32;
            let mut act = Actor::new(gx + a.cos() * r, gy + 34.0 + a.sin() * r * 0.5 + gone * 46.0);
            act.face(gx - act.x, (gy - 70.0) - act.y);
            if gone > 0.0 {
                // sie wenden sich ab und gehen in den Nebel
                act.face(act.x - gx, 1.0);
                act.anim = "walk";
                act.frame = t * 8.0 + k as f32;
            } else {
                act.anim = "idle";
                act.frame = t * 2.0 + k as f32 * 0.7;
                act.at = t + k as f32;
            }
            let al = ((1.0 - gone) * 255.0) as u8;
            draw_char(f, sh, &act, 0, [215, 235, 228, al], 0.35 * (1.0 - gone));
            // jeder Dritte trägt eine Fackel
            if k % 3 == 1 {
                let side = if act.fx < 0.0 { -1.0 } else { 1.0 };
                let (tx, ty) = (act.x + side * 9.0, act.y - 30.0);
                let fl = 0.85 + 0.15 * (t * 13.0 + k as f32).sin();
                f.glow(tx, ty, 5.0, [255, 190, 110, (al as f32 * 0.9) as u8]);
                f.light(LightDef { x: tx, y: act.y, z: 30.0, r: 150.0 * (1.0 - gone), col: [1.5 * fl, 0.75 * fl, 0.3 * fl], flicker: 0.35 });
            }
        }
    }
}
