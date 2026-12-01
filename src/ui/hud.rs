//! Oberfläche im Spiel (UI-Pixel): HUD nach Spezifikation (Lebensleiste mit Anker, Ausdauer,
//! Geist, Bullaugen für Waffen, Rum, Schnellplätze, Perlen), Bossleiste, Namen, Sprechblase,
//! Banner, Hinweise, Dialogbox, Listenmenüs, Seekarte und Legende.

use super::text::{self, col, Al};
use crate::art::Art;
use crate::game::actors::*;
use crate::game::boss::BS;
use crate::game::data::*;
use crate::game::dialog::{Choice, Cmd, Entry};
use crate::game::input::{Act, Input};
use crate::game::{Game, Hover};
use crate::gfx::{Frame, SprOpt};
use crate::world::{MH, MW, TS, ZONES};
use sw_art::terrain::Mat;

pub struct Banner {
    pub title: String,
    pub sub: String,
    pub kind: &'static str,
    pub dur: f32,
    pub t: f32,
}
pub struct Dialog {
    pub name: String,
    pub pages: Vec<String>,
    pub choices: Vec<Choice>,
    pub page: usize,
    pub chars: f32,
    pub sel: usize,
}
pub struct List {
    pub title: String,
    pub items: Vec<Entry>,
    pub sel: usize,
    pub back: Cmd,
    pub desc: bool,
    pub wide: bool,
}

#[derive(Default)]
pub struct Ui {
    pub banners: Vec<Banner>,
    /// Testlauf (`&nobanner`): keine Banner (Bildschirmfotos)
    pub mute_banners: bool,
    pub toast_t: f32,
    pub toast_text: String,
    /// Gedanke/Vorahnung: leise Zeile in der Bildmitte, die auf- und wieder abblendet
    pub whisper_t: f32,
    pub whisper_text: String,
    /// Erzählseite über dem Schwarz (Epilog): Überschrift, Text, Deckkraft
    pub story: Option<(String, String, f32)>,
    pub dialog: Option<Dialog>,
    pub list: Option<List>,
    pub map_open: bool,
    pub legend_open: bool,
    pub fade: f32,
    pub t: f32,
    pub sfx: Vec<&'static str>,
    dialog_box: Option<[f32; 4]>,
    choice_rects: Vec<[f32; 4]>,
    list_rects: Vec<[f32; 4]>,
    list_box: Option<[f32; 4]>,
    map_cache: Vec<[u8; 4]>,
    /// hochgeladener Stand der Seekarte
    map_ver: u64,
    /// Seekarte: Zoomstufe (0 ganze Welt, 1 Umgebung, 2 nah), Verschiebung (Kartenanteile), Fläche
    pub map_zoom: usize,
    pub map_pan: (f32, f32),
    map_rect: [f32; 4],
}

/// Dauer eines Gedankens (`Ui::whisper`) in Sekunden
const WHISPER: f32 = 4.4;

/// Seekarte: zwei Kacheln je Bildpunkt
pub const MAP_W: i32 = MW / 2;
pub const MAP_H: i32 = MH / 2;

fn inside(r: &[f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]
}

impl Ui {
    pub fn modal(&self) -> bool {
        self.dialog.is_some() || self.list.is_some() || self.map_open || self.legend_open
    }
    pub fn banner(&mut self, title: &str, sub: &str, kind: &'static str, dur: f32) {
        if self.mute_banners {
            return;
        }
        // immer nur ein Banner: das neue ersetzt das alte (sonst überlagern sich die Schriften)
        self.banners.clear();
        self.banners.push(Banner { title: title.into(), sub: sub.into(), kind, dur, t: 0.0 });
    }
    pub fn toast(&mut self, s: &str) {
        self.toast_text = s.into();
        self.toast_t = 2.6;
    }
    pub fn whisper(&mut self, s: &str) {
        self.whisper_text = s.into();
        self.whisper_t = WHISPER;
    }
    pub fn open_dialog(&mut self, name: &str, pages: Vec<String>, choices: Vec<Choice>) {
        self.dialog = Some(Dialog { name: name.into(), pages, choices, page: 0, chars: 0.0, sel: 0 });
    }
    pub fn open_list(&mut self, title: &str, items: Vec<Entry>, back: Cmd, desc: bool, wide: bool) {
        let sel = items.iter().position(|i| !i.disabled).unwrap_or(0);
        self.list = Some(List { title: title.into(), items, sel, back, desc, wide });
    }

    /// Eingaben für Menüs; gibt einen auszuführenden Befehl zurück und ob ein Menü offen ist.
    pub fn update(&mut self, dt: f32, inp: &Input) -> (Option<Cmd>, bool) {
        self.t += dt;
        for b in self.banners.iter_mut() {
            b.t += dt;
        }
        self.banners.retain(|b| b.t < b.dur);
        self.toast_t -= dt;
        self.whisper_t -= dt;
        let (mx, my, click) = (inp.mouse.x, inp.mouse.y, inp.click);
        if self.legend_open {
            if inp.pressed(Act::Legend) || inp.pressed(Act::Menu) || inp.pressed(Act::Interact) || inp.pressed(Act::Confirm) || click {
                self.legend_open = false;
            }
            return (None, true);
        }
        if self.map_open {
            // Zoom: Enter/J/Leertaste oder Tippen auf die Karte; schieben mit den Richtungstasten
            let zoom = inp.pressed(Act::Confirm) || inp.pressed(Act::Attack) || inp.pressed(Act::Roll) || (click && inside(&self.map_rect, mx, my));
            if inp.pressed(Act::Map) || inp.pressed(Act::Menu) || inp.pressed(Act::Interact) || (click && !inside(&self.map_rect, mx, my)) {
                self.map_open = false;
                self.map_zoom = 0;
                self.map_pan = (0.0, 0.0);
            } else if zoom {
                self.map_zoom = (self.map_zoom + 1) % 3;
                self.map_pan = (0.0, 0.0);
                self.sfx.push("click");
            }
            if self.map_zoom > 0 {
                let a = inp.axis();
                let k = dt * 0.35 / [1.0, 2.5, 5.0][self.map_zoom];
                self.map_pan.0 += a.x * k;
                self.map_pan.1 += a.y * k;
            }
            return (None, true);
        }
        let ok = inp.pressed(Act::Interact) || inp.pressed(Act::Confirm) || inp.pressed(Act::Attack);
        if let Some(d) = self.dialog.as_mut() {
            let len = d.pages.get(d.page).map(|p| p.chars().count()).unwrap_or(0) as f32;
            d.chars = (d.chars + dt * 60.0).min(len);
            let at_end = d.page + 1 >= d.pages.len() && d.chars >= len;
            if at_end && !d.choices.is_empty() {
                let n = d.choices.len();
                if inp.pressed(Act::Up) {
                    d.sel = (d.sel + n - 1) % n;
                    self.sfx.push("click");
                }
                if inp.pressed(Act::Down) {
                    d.sel = (d.sel + 1) % n;
                    self.sfx.push("click");
                }
                let mut pick = None;
                if inp.mouse_moved || click {
                    for (i, r) in self.choice_rects.iter().enumerate() {
                        if inside(r, mx, my) {
                            d.sel = i;
                            if click {
                                pick = Some(i);
                            }
                        }
                    }
                }
                if ok {
                    pick = Some(d.sel);
                }
                if let Some(i) = pick {
                    if !d.choices[i].disabled {
                        let c = d.choices[i].cmd.clone();
                        self.dialog = None;
                        return (Some(c), true);
                    }
                }
                if inp.pressed(Act::Menu) {
                    self.dialog = None;
                    return (Some(Cmd::EndTalk), true);
                }
            } else if ok || inp.pressed(Act::Menu) || (click && self.dialog_box.map(|b| my >= b[1] - 60.0).unwrap_or(true)) {
                if d.chars < len {
                    d.chars = len;
                } else if d.page + 1 < d.pages.len() {
                    d.page += 1;
                    d.chars = 0.0;
                } else {
                    self.dialog = None;
                    return (Some(Cmd::EndTalk), true);
                }
            }
            return (None, true);
        }
        if let Some(l) = self.list.as_mut() {
            let n = l.items.len().max(1);
            if inp.pressed(Act::Up) {
                l.sel = (l.sel + n - 1) % n;
                self.sfx.push("click");
            }
            if inp.pressed(Act::Down) {
                l.sel = (l.sel + 1) % n;
                self.sfx.push("click");
            }
            let mut pick = None;
            let mut hit = false;
            if inp.mouse_moved || click {
                for (i, r) in self.list_rects.iter().enumerate() {
                    if inside(r, mx, my) && i < l.items.len() {
                        hit = true;
                        l.sel = i;
                        if click {
                            pick = Some(i);
                        }
                    }
                }
            }
            if ok {
                pick = Some(l.sel);
            }
            if let Some(i) = pick {
                if let Some(it) = l.items.get(i) {
                    if !it.disabled && it.cmd != Cmd::None {
                        return (Some(it.cmd.clone()), true);
                    }
                }
            }
            let outside = click && !hit && self.list_box.map(|b| !inside(&b, mx, my)).unwrap_or(false);
            if inp.pressed(Act::Menu) || inp.pressed(Act::Roll) || outside {
                let b = l.back.clone();
                self.list = None;
                return (Some(b), true);
            }
            return (None, true);
        }
        (None, false)
    }

    // ------------------------------------------------------------ Zeichenhilfen
    pub fn rect(f: &mut Frame, x: f32, y: f32, w: f32, h: f32, c: [u8; 4]) {
        f.ui_rect(x.round(), y.round(), w.round(), h.round(), c);
    }
    /// Comic/Tusche (Startgebiet): Sprechblase – Papier mit abgerundeten Ecken und Tuschrand, Zipfel
    /// nach oben links (zum Porträt bzw. Sprecher), wenn `tail`
    pub fn bubble(f: &mut Frame, x: f32, y: f32, w: f32, h: f32, tail: bool) {
        let ink = [20, 17, 24, 255];
        let paper = [242, 234, 214, 250];
        // Tusche: Rechteck mit gekappten Ecken, darin das Papier
        Self::rect(f, x + 3.0, y - 2.0, w - 6.0, h + 4.0, ink);
        Self::rect(f, x - 2.0, y + 3.0, w + 4.0, h - 6.0, ink);
        Self::rect(f, x, y, w, h, ink);
        Self::rect(f, x + 3.0, y, w - 6.0, h, paper);
        Self::rect(f, x, y + 3.0, w, h - 6.0, paper);
        Self::rect(f, x + 1.0, y + 1.0, w - 2.0, h - 2.0, paper);
        if tail {
            // Zipfel: schräg nach oben links, Reihe für Reihe schmaler
            for i in 0..9 {
                let fi = i as f32;
                let (tx, ty, tw) = (x + 26.0 - fi * 1.6, y - 1.0 - fi, 12.0 - fi * 1.3);
                Self::rect(f, tx - 2.0, ty - 1.0, tw + 4.0, 2.0, ink);
                if tw > 1.0 {
                    Self::rect(f, tx, ty, tw, 1.5, paper);
                }
            }
        }
    }
    pub fn panel(f: &mut Frame, art: &Art, x: f32, y: f32, w: f32, h: f32) {
        Self::rect(f, x, y, w, h, col::PANEL);
        Self::rect(f, x, y, w, 1.0, col::BRASS);
        Self::rect(f, x, y + h - 1.0, w, 1.0, col::BRASS_D);
        Self::rect(f, x, y, 1.0, h, col::BRASS);
        Self::rect(f, x + w - 1.0, y, 1.0, h, col::BRASS_D);
        if let Some(c) = art.map.get("ui:corner") {
            let s = c.w as f32;
            f.ui_spr(c, x - 2.0, y - 2.0, SprOpt::default());
            f.ui_spr(c, x + w - s + 2.0, y - 2.0, SprOpt { flip: true, ..Default::default() });
            f.ui_spr(c, x - 2.0, y + h - s + 2.0, SprOpt::default());
            f.ui_spr(c, x + w - s + 2.0, y + h - s + 2.0, SprOpt { flip: true, ..Default::default() });
        }
    }
    /// große Zeile in der Zierschrift (Versalhöhe 7·scale), zu breite Zeilen werden kleiner gesetzt
    fn big(f: &mut Frame, art: &Art, s: &str, x: f32, y: f32, c: [u8; 4], scale: f32) {
        let (w, _) = f.ui_size();
        let mut size = 7.0 * scale;
        let tw = text::display_width(art, s, size);
        if tw > w - 24.0 {
            size *= (w - 24.0) / tw;
        }
        text::display(f, art, s, x, y, c, Al::C, size);
    }

    pub fn draw_overlays(&mut self, f: &mut Frame, art: &Art) {
        let (w, h) = f.ui_size();
        for b in &self.banners {
            let a = (b.t * 3.0).min((b.dur - b.t) * 2.0).clamp(0.0, 1.0);
            match b.kind {
                "death" => {
                    Self::rect(f, 0.0, h * 0.42 - 20.0, w, 48.0, [10, 5, 8, (180.0 * a) as u8]);
                    Self::big(f, art, &b.title, w / 2.0, h * 0.42 - 8.0, [160, 30, 36, (255.0 * a) as u8], 3.0);
                }
                "small" => text::tc(f, art, &b.title, w / 2.0, h * 0.24, text::a(col::GOLD, a)),
                _ => {
                    let bh = if b.sub.is_empty() { 34.0 } else { 46.0 };
                    Self::rect(f, 0.0, h * 0.3 - 14.0, w, bh, [10, 15, 22, (150.0 * a) as u8]);
                    Self::rect(f, w * 0.2, h * 0.3 - 14.0, w * 0.6, 1.0, [232, 164, 67, (128.0 * a) as u8]);
                    let c = if b.kind == "boss" { [220, 90, 72, 255] } else { [232, 192, 115, 255] };
                    Self::big(f, art, &b.title, w / 2.0, h * 0.3 - 7.0, text::a(c, a), 2.1);
                    if !b.sub.is_empty() {
                        text::tc(f, art, &b.sub, w / 2.0, h * 0.3 + 16.0, text::a(col::BONE, a * 0.9));
                    }
                }
            }
        }
        if self.whisper_t > 0.0 {
            // blendet langsam auf, steht, verklingt; fahle Schrift auf einem Hauch von Schatten
            let a = ((WHISPER - self.whisper_t) / 0.8).min(self.whisper_t / 1.3).clamp(0.0, 1.0);
            let y = h * 0.64;
            // lange Gedanken (Überlieferungen) brechen in höchstens zwei Zeilen um
            let lines = text::wrap(art, &self.whisper_text, (w * 0.86).min(520.0));
            let tw = lines.iter().map(|l| text::width(art, l)).fold(0.0f32, f32::max) + 28.0;
            let n = lines.len().min(2);
            Self::rect(f, w / 2.0 - tw / 2.0, y - 5.0, tw, 5.0 + 10.0 * n as f32, [4, 6, 10, (120.0 * a) as u8]);
            for (i, l) in lines.iter().take(2).enumerate() {
                text::tc(f, art, l, w / 2.0, y + i as f32 * 10.0, text::a([200, 212, 216, 255], a));
            }
        }
        if self.toast_t > 0.0 {
            let a = (self.toast_t * 2.0).min(1.0);
            let tw = text::width(art, &self.toast_text) + 14.0;
            Self::rect(f, w / 2.0 - tw / 2.0, h - 74.0, tw, 14.0, [10, 15, 22, (180.0 * a) as u8]);
            text::tc(f, art, &self.toast_text, w / 2.0, h - 71.0, text::a(col::BONE, a));
        }
        if self.dialog.is_some() {
            self.draw_dialog(f, art);
        }
        if self.list.is_some() {
            self.draw_list(f, art);
        }
        if self.legend_open {
            draw_legend(f, art);
        }
    }

    fn draw_dialog(&mut self, f: &mut Frame, art: &Art) {
        let (w, h) = f.ui_size();
        let d = self.dialog.as_ref().unwrap();
        let bw = (w - 16.0).min(440.0);
        let bh = 66.0;
        let bx = (w / 2.0 - bw / 2.0).round();
        let by = h - bh - 10.0;
        self.dialog_box = Some([bx, by, bw, bh]);
        let comic = art.comic.load(std::sync::atomic::Ordering::Relaxed);
        if comic {
            // Startgebiet: Sprechblase mit Tuschschrift, der Name als gelber Erzählkasten
            Self::bubble(f, bx, by, bw, bh, true);
            let nw = text::width(art, &d.name) + 10.0;
            Self::rect(f, bx + bw - nw - 8.0, by - 13.0, nw + 2.0, 13.0, [20, 17, 24, 255]);
            Self::rect(f, bx + bw - nw - 7.0, by - 12.0, nw, 11.0, [236, 200, 92, 255]);
            text::draw(f, art, &d.name, bx + bw - nw - 2.0, by - 10.0, [20, 17, 24, 255], text::Al::L, 1.0, false);
        } else {
            Self::panel(f, art, bx, by, bw, bh);
            text::t(f, art, &d.name, bx + 8.0, by - 11.0, col::GOLD);
        }
        let page = d.pages.get(d.page).cloned().unwrap_or_default();
        let shown: String = page.chars().take(d.chars as usize).collect();
        for (i, l) in text::wrap(art, &shown, bw - 16.0).iter().enumerate().take(5) {
            if comic {
                text::draw(f, art, l, bx + 8.0, by + 8.0 + i as f32 * 11.0, [26, 20, 26, 255], text::Al::L, 1.0, false);
            } else {
                text::t(f, art, l, bx + 8.0, by + 8.0 + i as f32 * 11.0, col::BONE);
            }
        }
        let full = page.chars().count() as f32 <= d.chars;
        self.choice_rects.clear();
        if full && d.page + 1 >= d.pages.len() && !d.choices.is_empty() {
            let cw = d.choices.iter().map(|c| text::width(art, &c.label)).fold(0.0, f32::max) + 26.0;
            let ch = d.choices.len() as f32 * 13.0 + 6.0;
            let cx = bx + bw - cw;
            let cy = by - ch - 6.0 - if comic { 14.0 } else { 0.0 };
            if comic {
                Self::bubble(f, cx, cy, cw, ch, false);
            } else {
                Self::panel(f, art, cx, cy, cw, ch);
            }
            for (i, c) in d.choices.iter().enumerate() {
                self.choice_rects.push([cx, cy + 3.0 + i as f32 * 13.0, cw, 13.0]);
                if i == d.sel {
                    let comp = art.spr(&format!("ui:comp{}", (self.t * 8.0) as usize % 4));
                    f.ui_spr(&comp, cx + 4.0, cy + 4.0 + i as f32 * 13.0, SprOpt { scale: 0.6, ..Default::default() });
                }
                if comic {
                    let cc = if c.disabled { [120, 112, 110, 255] } else if i == d.sel { [150, 40, 30, 255] } else { [26, 20, 26, 255] };
                    text::draw(f, art, &c.label, cx + 16.0, cy + 6.0 + i as f32 * 13.0, cc, text::Al::L, 1.0, false);
                } else {
                    let cc = if c.disabled { col::GREY } else if i == d.sel { col::GOLD } else { col::BONE_DIM };
                    text::t(f, art, &c.label, cx + 16.0, cy + 6.0 + i as f32 * 13.0, cc);
                }
            }
        } else if full && (self.t * 2.0) as i32 % 2 == 1 {
            Self::rect(f, bx + bw - 10.0, by + bh - 8.0, 4.0, 3.0, if comic { [20, 17, 24, 255] } else { col::GOLD });
        }
    }

    fn draw_list(&mut self, f: &mut Frame, art: &Art) {
        let (w, h) = f.ui_size();
        let l = self.list.as_ref().unwrap();
        let lw = (w - 16.0).min(if l.wide { 400.0 } else { 300.0 });
        let ih = 14.0;
        // lange Listen (z. B. die Feuer der großen Welt) rollen mit der Auswahl mit
        let extra = 32.0 + if l.desc { 34.0 } else { 0.0 };
        let rows = (((h - 24.0 - extra) / ih).floor() as usize).max(3).min(l.items.len().max(1));
        let first = l.sel.saturating_sub(rows / 2).min(l.items.len().saturating_sub(rows));
        let lh = rows as f32 * ih + extra;
        let lx = (w / 2.0 - lw / 2.0).round();
        let ly = (h / 2.0 - lh / 2.0).max(8.0).round();
        self.list_box = Some([lx, ly, lw, lh]);
        Self::panel(f, art, lx, ly, lw, lh);
        text::display(f, art, &l.title, lx + 8.0, ly + 6.0, col::GOLD, Al::L, 8.0);
        Self::rect(f, lx + 6.0, ly + 19.0, lw - 12.0, 1.0, [232, 164, 67, 90]);
        self.list_rects.clear();
        if first > 0 {
            text::tc(f, art, "↑", lx + lw - 10.0, ly + 7.0, col::BONE_DIM);
        }
        if first + rows < l.items.len() {
            text::tc(f, art, "↓", lx + lw - 10.0, ly + 24.0 + rows as f32 * ih - 4.0, col::BONE_DIM);
        }
        for (i, it) in l.items.iter().enumerate() {
            if i < first || i >= first + rows {
                // unsichtbare Zeilen: leere Fläche, damit die Indizes zur Liste passen
                self.list_rects.push([-1000.0, -1000.0, 0.0, 0.0]);
                continue;
            }
            let y = ly + 24.0 + (i - first) as f32 * ih;
            self.list_rects.push([lx, y - 2.0, lw, ih]);
            if i == l.sel {
                Self::rect(f, lx + 2.0, y - 3.0, lw - 4.0, ih, [232, 164, 67, 26]);
                let comp = art.spr(&format!("ui:comp{}", (self.t * 8.0) as usize % 4));
                f.ui_spr(&comp, lx + 5.0, y - 1.0, SprOpt { scale: 0.6, ..Default::default() });
            }
            let c = if it.disabled { col::GREY } else if i == l.sel { col::GOLD } else { col::BONE };
            text::t(f, art, &it.label, lx + 18.0 + if i == l.sel { 2.0 } else { 0.0 }, y, c);
            if !it.right.is_empty() {
                text::tr(f, art, &it.right, lx + lw - 8.0, y, if it.disabled { col::GREY } else { col::BONE_DIM });
            }
        }
        if l.desc {
            if let Some(cur) = l.items.get(l.sel) {
                for (i, s) in text::wrap(art, &cur.desc, lw - 16.0).iter().take(3).enumerate() {
                    text::t(f, art, s, lx + 8.0, ly + lh - 34.0 + i as f32 * 10.0, col::MIST);
                }
            }
        }
    }
}

fn draw_legend(f: &mut Frame, art: &Art) {
    let (w, h) = f.ui_size();
    let rows = [
        ("WASD / Pfeile", "Laufen"),
        ("J", "Hieb (Shift+J / L: schwer)"),
        ("Leertaste", "Rolle"),
        ("Q", "Parieren"),
        ("R", "Rum trinken"),
        ("2", "Seelenphiole"),
        ("1", "Bombe werfen"),
        ("K", "Pistole / Gezeitenstoß"),
        ("C / X", "Zauber wirken / wechseln"),
        ("Tab", "Gegner fixieren"),
        ("E", "Interagieren, rasten, an Bord"),
        ("Alt", "Namen aller Gegenstände"),
        ("M", "Seekarte"),
        ("F", "Shanty auf See"),
        ("Esc", "Menü"),
    ];
    let lw = 280.0;
    let lh = rows.len() as f32 * 12.0 + 28.0;
    let lx = (w / 2.0 - lw / 2.0).round();
    let ly = (h / 2.0 - lh / 2.0).round();
    Ui::panel(f, art, lx, ly, lw, lh);
    text::t(f, art, "Steuerung", lx + 8.0, ly + 7.0, col::GOLD);
    for (i, (k, v)) in rows.iter().enumerate() {
        text::t(f, art, k, lx + 8.0, ly + 22.0 + i as f32 * 12.0, col::SOUL);
        text::t(f, art, v, lx + 96.0, ly + 22.0 + i as f32 * 12.0, col::BONE);
    }
}

/// Weltpunkt → UI-Pixel (mit Schrägsicht)
pub fn w2ui(f: &Frame, x: f32, y: f32) -> (f32, f32) {
    let (u, v, _) = f.world_to_screen(x, y);
    let (w, h) = f.ui_size();
    (u * w, v * h)
}
pub fn world_k(f: &Frame) -> f32 {
    f.screen.0 as f32 / f.view().2 / f.ui_scale
}

// ================================================================= HUD
impl Game {
    pub fn draw_ui(&mut self, f: &mut Frame, art: &Art) {
        let (w, h) = f.ui_size();
        self.draw_world_labels(f, art);
        if !self.hide_hud && self.cutscene.is_none() {
            // außerhalb von Kämpfen blendet sich die Anzeige aus (alle Vierecke dieser Anzeige)
            let i0 = f.ui.len();
            if self.sailing {
                self.draw_ship_hud(f, art);
            } else {
                self.draw_hud(f, art);
            }
            if self.hud_a < 0.999 {
                for q in f.ui[i0..].iter_mut() {
                    q.col[3] = (q.col[3] as f32 * self.hud_a) as u8;
                }
            }
        }
        if self.zone_t > 0.0 && self.ui.banners.is_empty() {
            // Ortsname: Buchstabe für Buchstabe steigt er auf und rückt zusammen, darunter wächst
            // eine feine Linie aus der Mitte
            let age = 4.0 - self.zone_t;
            let a_out = self.zone_t.min(1.0);
            let size = 13.0;
            let name = self.zone_name;
            let n = name.chars().count();
            let tw = text::display_width(art, name, size);
            let spread = (1.0 - (age / 1.3).min(1.0)).powi(2) * 5.0;
            let total = tw + spread * n.saturating_sub(1) as f32;
            let x0 = w / 2.0 - total / 2.0;
            for (i, (bi, ch)) in name.char_indices().enumerate() {
                let ci = ((age * 16.0 - i as f32) / 4.0).clamp(0.0, 1.0);
                if ci <= 0.0 {
                    continue;
                }
                let x = x0 + text::display_width(art, &name[..bi], size) + spread * i as f32;
                let s = &name[bi..bi + ch.len_utf8()];
                text::display(f, art, s, x.round(), 14.0 + ((1.0 - ci) * 5.0).round(), text::a(col::BONE, ci * a_out), Al::L, size);
            }
            let lk = ((age - 0.25) / 0.9).clamp(0.0, 1.0);
            let lw = ((tw + 24.0) * lk * lk * (3.0 - 2.0 * lk)).round();
            if lw > 1.0 {
                Ui::rect(f, (w / 2.0 - lw / 2.0).round(), 14.0 + size + 6.0, lw, 1.0, [196, 168, 118, (a_out * 170.0) as u8]);
            }
        }
        // Porträt des Gesprächspartners über dem Dialog (Kopf und Schultern, vergrößert)
        if self.ui.dialog.is_some() {
            if let Some(n) = self.talk_to.and_then(|i| self.npcs.get(i)) {
                if let Some(sh) = art.chars.get(n.def.preset).filter(|sh| sh.f.first().is_some_and(|d| d.first().is_some_and(|a| !a.is_empty()))) {
                    let s = sh.get(0, 0, ((self.t * 2.5) as usize) % sh.f[0][0].len().max(1));
                    let bw = (w - 16.0).min(440.0);
                    let (bx, by) = ((w / 2.0 - bw / 2.0).round(), h - 66.0 - 10.0);
                    let (pw, ph) = (56.0, 56.0);
                    let (px, py) = (bx, by - ph - 18.0);
                    if art.comic.load(std::sync::atomic::Ordering::Relaxed) {
                        // Startgebiet: Porträt als Comic-Panel (Papier mit Tuschrand)
                        Ui::bubble(f, px, py, pw, ph, false);
                    } else {
                        Ui::panel(f, art, px, py, pw, ph);
                    }
                    // Ausschnitt: Mitte des Bildes, oberer Teil der Figur (aus dem Ankerpunkt)
                    // (HD-Bögen: k Texel je Weltpixel)
                    let page = sw_art::atlas::PAGE as f32;
                    let tk = s.tk();
                    let cw = 26.0f32.min(s.w as f32);
                    let top = (s.ay as f32 - 64.0).max(0.0);
                    let (u0, v0) = ((s.x as f32 + (s.ax as f32 - cw / 2.0) * tk) / page, (s.y as f32 + top * tk) / page);
                    let (u1, v1) = (u0 + cw * tk / page, v0 + 26.0 * tk / page);
                    f.ui.push(crate::gfx::Q {
                        p: [[px + 3.0, py + 3.0], [px + pw - 3.0, py + 3.0], [px + pw - 3.0, py + ph - 3.0], [px + 3.0, py + ph - 3.0]],
                        uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
                        col: [255; 4],
                        ext: [s.page as u8, crate::gfx::modes::ATLAS, 0, 0],
                        prm: [0.0, 0.0],
                        sway: 0,
                    });
                }
            }
        }
        self.ui.draw_overlays(f, art);
        if self.ui.map_open {
            self.draw_map(f, art);
        }
        // Blitz, Trefferblitz, Abblende
        if self.flash_c[3] > 0.0 {
            let c = self.flash_c;
            Ui::rect(f, 0.0, 0.0, w, h, [(c[0].min(1.0) * 255.0) as u8, (c[1].min(1.0) * 255.0) as u8, (c[2].min(1.0) * 255.0) as u8, (c[3] * 0.5 * 255.0) as u8]);
        }
        if self.ui.fade > 0.0 {
            // mit hohen Effekten läuft die Schwärze wie Tinte ins Bild (Endbild-Shader); über
            // der Anzeige wird es erst zum Schluss schwarz
            let a = if self.opt.fx_high { ((self.ui.fade - 0.72) / 0.28).clamp(0.0, 1.0) } else { self.ui.fade };
            Ui::rect(f, 0.0, 0.0, w, h, [0, 0, 0, (a * 255.0) as u8]);
        }
        // Erzählseite über dem Schwarz (Epilog der Letzten Flut)
        if let Some((title, body, a)) = &self.ui.story {
            let a = a.clamp(0.0, 1.0);
            let mut y = h * 0.42;
            if !title.is_empty() {
                text::display(f, art, title, w / 2.0, y - 30.0, text::a([232, 192, 115, 255], a), Al::C, 13.0);
                Ui::rect(f, w / 2.0 - 60.0, y - 8.0, 120.0, 1.0, [232, 164, 67, (110.0 * a) as u8]);
                y += 4.0;
            }
            for (i, l) in text::wrap(art, body, (w * 0.72).min(320.0)).iter().enumerate() {
                text::tc(f, art, l, w / 2.0, y + i as f32 * 13.0, text::a([214, 220, 224, 255], a));
            }
        }
    }

    fn draw_world_labels(&self, f: &mut Frame, art: &Art) {
        let k = world_k(f);
        // Lebensbalken über verletzten Gegnern
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.valid || e.state == ES::Dead || e.hp >= e.max_hp || e.state == ES::Lurk {
                continue;
            }
            let hh = if matches!(self.edefs[e.def].body, Body::Sheet(_)) { e.h + 14.0 } else { e.h + 8.0 };
            let (x, y) = w2ui(f, e.a.x, e.a.y - hh - 8.0);
            let bw = 30.0;
            Ui::rect(f, x - bw / 2.0 - 1.0, y - 1.0, bw + 2.0, 4.0, [10, 8, 10, 200]);
            Ui::rect(f, x - bw / 2.0, y, bw * (e.hp / e.max_hp).max(0.0), 2.0, col::BLOOD_L);
            let _ = i;
        }
        // Gegenstandsnamen (nah, Alt oder Hover)
        let show_all = self.input.held(Act::Names);
        for (i, it) in self.items.iter().enumerate() {
            let near = (it.x - self.player.a.x).hypot(it.y - self.player.a.y) < 88.0;
            if !show_all && !near && self.hover != Hover::Item(i) {
                continue;
            }
            let itm = item(it.item);
            let (x, y) = w2ui(f, it.x, it.y - 50.0);
            let tw = text::width(art, itm.name) + 8.0;
            Ui::rect(f, x - tw / 2.0, y - 3.0, tw, 12.0, [10, 15, 22, 180]);
            text::tc(f, art, itm.name, x, y, itm.rarity.col());
        }
        // Sprechblase (Pergament)
        if let Some(fo) = &self.focus {
            if !self.ui.modal() && self.player.state != PS::Dead && self.player.state != PS::Sit && self.player.state != PS::Talk {
                let label = if self.input.using_touch { fo.label.clone() } else { format!("E  {}", fo.label) };
                let tw = text::width(art, &label) + 12.0;
                let (cx, cy) = w2ui(f, fo.x, fo.y - fo.h);
                let x = (cx - tw / 2.0).round();
                let y = (cy - 22.0).round();
                Ui::rect(f, x, y, tw, 14.0, col::PARCH);
                Ui::rect(f, x, y + 13.0, tw, 1.0, col::PARCH_D);
                Ui::rect(f, x + tw - 1.0, y, 1.0, 14.0, col::PARCH_D);
                Ui::rect(f, x + tw / 2.0 - 1.0, y + 14.0, 3.0, 1.0, col::PARCH);
                Ui::rect(f, x + tw / 2.0, y + 15.0, 1.0, 1.0, col::PARCH);
                if !self.input.using_touch {
                    Ui::rect(f, x + 4.0, y + 2.0, 8.0, 10.0, [122, 26, 34, 70]);
                }
                text::draw(f, art, &label, x + 6.0, y + 4.0, [26, 20, 18, 255], Al::L, 1.0, false);
            }
        }
        // Name über fixiertem/überfahrenem Gegner
        let t = self.lock.or(match self.hover {
            Hover::T(t) => Some(t),
            _ => None,
        });
        if let Some(t) = t {
            let name = match t {
                Target::Enemy(i) => self.enemies.get(i).map(|e| self.edefs[e.def].name.to_string()),
                Target::Ghost(i) => self.ghosts.get(i).map(|g| g.name.to_string()),
                Target::Shark(_) => Some("Knochenhai".into()),
                Target::SeaMon(i) => self.seamons.get(i).map(|m| crate::game::seamon::species(m.k).name.to_string()),
                Target::Kraken => Some("Kraken".into()),
                Target::SeaBoss(_) => None,
                _ => None,
            };
            if let (Some(n), Some((x, y, _, by))) = (name, self.target_pos(t)) {
                let (ux, uy) = w2ui(f, x, y - (by * 2.0).max(60.0) - 22.0);
                text::tc(f, art, &n, ux, uy, [216, 207, 184, 230]);
                if self.lock == Some(t) {
                    let (lx, ly) = w2ui(f, x, y - by);
                    let b = ((self.ui.t * 4.0) as i32 % 2) as f32;
                    Ui::rect(f, lx - 2.0, ly - 2.0 - b, 4.0, 4.0, col::SOUL);
                }
            }
        }
        // Perlenfleck: Seelenring
        if let Some(st) = &self.save.stain {
            let (x, y) = w2ui(f, st.x, st.y);
            for i in 0..9 {
                let a = i as f32 / 9.0 * std::f32::consts::TAU + self.stain_t;
                let kk = 0.6 + 0.4 * (self.stain_t * 3.0).sin();
                Ui::rect(f, x + a.cos() * 10.0 * k / 2.0, y + a.sin() * 6.0 * k / 2.0, 1.0, 1.0, [95, 242, 200, (255.0 * kk) as u8]);
            }
        }
    }

    fn draw_hud(&self, f: &mut Frame, art: &Art) {
        let (w, h) = f.ui_size();
        let p = &self.player;
        let s = &self.save;
        // Lebensleiste 140×8 mit Ankerhaken
        if let Some(fr) = art.map.get("ui:hp") {
            f.ui_spr(fr, -2.0, 2.0, SprOpt::default());
        }
        // Versalzung: der verlorene Teil der Leiste ist mit Salz verkrustet
        let bw = (140.0 * salt_k(s)).round();
        let hpw = (bw * p.hp.max(0.0) / p.d.max_hp).round();
        Ui::rect(f, 16.0, 7.0, 140.0, 8.0, [15, 10, 12, 230]);
        if bw < 140.0 {
            Ui::rect(f, 16.0 + bw, 7.0, 140.0 - bw, 8.0, [168, 174, 170, 215]);
            let mut x = 16.0 + bw + 1.0;
            while x < 155.0 {
                let hgt = 2.0 + ((x * 7.3).sin() * 0.5 + 0.5) * 4.0;
                Ui::rect(f, x, 8.0 + (6.0 - hgt), 1.0, hgt, [222, 228, 224, 230]);
                x += 3.0;
            }
        }
        if self.hp_ghost > p.hp {
            Ui::rect(f, 16.0, 7.0, (bw * self.hp_ghost / p.d.max_hp).round(), 8.0, [190, 150, 115, 200]);
        }
        Ui::rect(f, 16.0, 7.0, hpw, 8.0, col::BLOOD);
        Ui::rect(f, 16.0, 7.0, hpw, 2.0, col::BLOOD_L);
        Ui::rect(f, 16.0, 13.0, hpw, 2.0, [76, 12, 20, 255]);
        // Ausdauer: vier Segmente
        let seg = p.d.max_st / 4.0;
        for i in 0..4 {
            let fr = ((p.st - i as f32 * seg) / seg).clamp(0.0, 1.0);
            let x = 16.0 + i as f32 * 10.0;
            Ui::rect(f, x, 18.0, 8.0, 3.0, [15, 20, 26, 230]);
            Ui::rect(f, x, 18.0, (8.0 * fr).round(), 3.0, if fr >= 1.0 { [140, 190, 115, 255] } else { [96, 128, 82, 255] });
            Ui::rect(f, x, 18.0, (8.0 * fr).round(), 1.0, [190, 230, 150, 255]);
        }
        // Geist
        let mpw = (54.0 * p.mp / p.d.max_mp).round();
        Ui::rect(f, 58.0, 18.0, 54.0, 3.0, [15, 20, 26, 230]);
        Ui::rect(f, 58.0, 18.0, mpw, 3.0, [56, 153, 133, 255]);
        Ui::rect(f, 58.0, 18.0, mpw, 1.0, col::SOUL);
        // Bullaugen: Haupt- und Zweithand
        let (wx, wy) = (10.0, 26.0);
        let port = art.spr("ui:port22");
        let off_icon = offhand(&s.off).map(|o| o.icon).unwrap_or("bullets");
        f.ui_spr(&port, wx + 14.0, wy + 6.0, SprOpt::default());
        f.ui_spr(&art.spr(&format!("i:{off_icon}")), wx + 17.0, wy + 9.0, SprOpt { tint: if s.off == "none" { [255, 255, 255, 64] } else { [255; 4] }, ..Default::default() });
        f.ui_spr(&port, wx, wy, SprOpt::default());
        f.ui_spr(&art.spr(&format!("i:{}", weapon(&s.weapon).icon)), wx + 3.0, wy + 3.0, SprOpt::default());
        // Seelenring um das aktive Bullauge
        let kk = 0.6 + 0.4 * (self.ui.t * 3.0).sin();
        for i in 0..52 {
            let a = i as f32 / 52.0 * std::f32::consts::TAU;
            Ui::rect(f, wx + 11.0 + a.cos() * 11.5, wy + 11.0 + a.sin() * 11.5, 1.0, 1.0, [95, 242, 200, (200.0 * kk) as u8]);
        }
        if s.weapon_level > 0 {
            text::t(f, art, &format!("+{}", s.weapon_level), wx + 18.0, wy + 1.0, col::GOLD);
        }
        if s.off == "pistol" {
            text::t(f, art, &s.bullets.to_string(), wx + 36.0, wy + 22.0, col::BONE);
        }
        // Verbrauchsgüter unten links
        let (cx, cy) = (8.0, h - 36.0);
        f.ui_spr(&art.spr("ui:port26"), cx, cy, SprOpt::default());
        f.ui_spr(&art.spr("i:rum"), cx + 5.0, cy + 5.0, SprOpt { tint: if p.flasks > 0 { [255; 4] } else { [255, 255, 255, 80] }, ..Default::default() });
        text::t(f, art, &p.flasks.to_string(), cx + 24.0, cy + 19.0, col::BONE);
        let q1 = art.spr("ui:port16");
        let slots = [("i:bomb", s.bombs, true, "1"), ("i:phial", p.phials, true, "2")];
        for (i, (ic, n, _, key)) in slots.iter().enumerate() {
            let x = cx + i as f32 * 20.0;
            f.ui_spr(&q1, x, cy - 22.0, SprOpt::default());
            f.ui_spr(&art.spr(ic), x, cy - 22.0, SprOpt { tint: if *n > 0 { [255; 4] } else { [255, 255, 255, 80] }, scale: 1.0, ..Default::default() });
            text::t(f, art, &n.to_string(), x + 13.0, cy - 11.0, col::BONE_DIM);
            if !self.input.using_touch {
                text::t(f, art, key, x + 1.0, cy - 31.0, [143, 163, 168, 180]);
            }
        }
        if let Some(sp) = s.spells.get(s.spell) {
            let spd = spell(sp);
            let x = cx + 40.0;
            f.ui_spr(&q1, x, cy - 22.0, SprOpt::default());
            f.ui_spr(&art.spr(&format!("i:{}", spd.icon)), x, cy - 22.0, SprOpt { tint: if p.mp >= spd.mp { [255; 4] } else { [255, 255, 255, 90] }, ..Default::default() });
            if !self.input.using_touch {
                text::t(f, art, "C", x + 1.0, cy - 31.0, [143, 163, 168, 180]);
            }
        }
        if !self.input.using_touch {
            text::t(f, art, "R", cx + 32.0, cy + 2.0, [143, 163, 168, 180]);
        }
        // Perlen unten rechts
        let pt = if self.save.inf_pearls.is_some() { "unendlich".to_string() } else { (self.pearl_shown as i64).to_string() };
        let pw = text::width(art, &pt);
        f.ui_spr(&art.spr("i:pearl"), w - 26.0 - pw, h - 24.0, SprOpt::default());
        text::tr(f, art, &pt, w - 8.0, h - 18.0, col::BONE);
        if self.pearl_gain > 0 {
            text::tr(f, art, &format!("+{}", self.pearl_gain), w - 8.0, h - 30.0, text::a(col::SOUL, self.pearl_gain_t));
        }
        // Bossleiste
        if let Some(bi) = self.boss {
            let b = &self.bosses[bi];
            if !b.dead() && b.state != BS::Dormant {
                let bw = (w - 60.0).min(320.0);
                let bx = (w / 2.0 - bw / 2.0).round();
                let by = h - 28.0;
                text::t(f, art, &b.name, bx, by - 12.0, col::BONE);
                Ui::rect(f, bx - 1.0, by - 1.0, bw + 2.0, 7.0, col::BRASS_D);
                Ui::rect(f, bx, by, bw, 5.0, [15, 10, 12, 255]);
                if self.boss_ghost > b.hp {
                    Ui::rect(f, bx, by, (bw * self.boss_ghost / b.max_hp).round(), 5.0, [190, 150, 115, 200]);
                }
                let kk = (b.hp / b.max_hp).max(0.0);
                Ui::rect(f, bx, by, (bw * kk).round(), 5.0, col::BLOOD);
                Ui::rect(f, bx, by, (bw * kk).round(), 1.0, col::BLOOD_L);
                if b.phase == 1 && b.key != "spider" {
                    Ui::rect(f, bx + bw / 2.0, by - 1.0, 1.0, 7.0, col::BRASS);
                }
                // Haltung: wächst von der Mitte aus; voll = der Boss taumelt
                let pk = self.posture_k(bi);
                if pk > 0.01 {
                    let pw = (bw * 0.6 * pk).round();
                    let warm = (pk * 255.0) as u8;
                    Ui::rect(f, (bx + bw / 2.0 - pw / 2.0).round(), by + 7.0, pw, 2.0, [230, 150 + warm / 3, 60, 230]);
                }
            }
        }
        if self.slow_t > 0.0 {
            // im Prolog sind es Netzklumpen der Spinne, sonst Frost
            let (label, c) = if self.save.prolog { ("Eingesponnen", [225, 228, 215, 255]) } else { ("Unterkühlt", [150, 215, 255, 255]) };
            text::t(f, art, label, 16.0, 60.0, c);
        }
    }

    fn draw_sea_boss_bar(&self, f: &mut Frame, art: &Art) {
        let bar = if let Some(si) = self.sea_boss {
            let b = &self.sea_bosses[si];
            Some((b.name(), b.hp, b.max_hp))
        } else if let Some(b) = self.end.bar() {
            Some(b)
        } else {
            None
        };
        if let Some((name, hp, max_hp)) = bar {
            struct B {
                hp: f32,
                max_hp: f32,
            }
            let b = B { hp, max_hp };
            let (w, h) = f.ui_size();
            let bw = (w - 60.0).min(320.0);
            let bx = (w / 2.0 - bw / 2.0).round();
            let by = h - 28.0;
            text::t(f, art, name, bx, by - 12.0, col::BONE);
            Ui::rect(f, bx - 1.0, by - 1.0, bw + 2.0, 7.0, col::BRASS_D);
            Ui::rect(f, bx, by, bw, 5.0, [15, 10, 12, 255]);
            if self.boss_ghost > b.hp {
                Ui::rect(f, bx, by, (bw * self.boss_ghost / b.max_hp).round(), 5.0, [190, 150, 115, 200]);
            }
            let kk = (b.hp / b.max_hp).max(0.0);
            Ui::rect(f, bx, by, (bw * kk).round(), 5.0, col::BLOOD);
            Ui::rect(f, bx, by, (bw * kk).round(), 1.0, col::BLOOD_L);
            Ui::rect(f, bx + bw / 2.0, by - 1.0, 1.0, 7.0, col::BRASS);
        }
    }

    fn draw_ship_hud(&self, f: &mut Frame, art: &Art) {
        self.draw_sea_boss_bar(f, art);
        let (w, h) = f.ui_size();
        let sh = &self.ship;
        text::t(f, art, "Rumpf", 8.0, 6.0, col::BONE_DIM);
        Ui::rect(f, 44.0, 7.0, 100.0, 6.0, [15, 10, 12, 230]);
        let k = (sh.hp / sh.max_hp).max(0.0);
        Ui::rect(f, 44.0, 7.0, (100.0 * k).round(), 6.0, [122, 86, 56, 255]);
        Ui::rect(f, 44.0, 7.0, (100.0 * k).round(), 1.0, [190, 140, 90, 255]);
        text::t(f, art, "Segel", 8.0, 18.0, col::BONE_DIM);
        for i in 0..3 {
            Ui::rect(f, 44.0 + i as f32 * 12.0, 19.0, 10.0, 5.0, if i < sh.sail { col::BONE } else { [50, 56, 66, 200] });
        }
        text::t(f, art, &format!("Backbord {}", if sh.cool[0] > 0.0 { "…" } else { "bereit" }), 8.0, 30.0, if sh.cool[0] > 0.0 { col::BONE_DIM } else { col::GOLD });
        text::t(f, art, &format!("Steuerbord {}", if sh.cool[1] > 0.0 { "…" } else { "bereit" }), 8.0, 41.0, if sh.cool[1] > 0.0 { col::BONE_DIM } else { col::GOLD });
        // Crew-Geschütze und Kraken
        let n = self.save.crew.len();
        if n > 0 {
            let names = ["Mörser", "Kettenkugeln", "Flammenwerfer"];
            let list: Vec<&str> = names.iter().take(n.min(3)).copied().collect();
            text::t(f, art, &format!("Crew: {}", list.join(" · ")), 8.0, 52.0, col::BONE_DIM);
            if n >= 4 {
                let kc = self.crew_guns.kraken_cool;
                let (s, c) = if self.crew_guns.kraken.is_some() { ("Kraken kämpft".to_string(), col::SOUL) } else if kc > 0.0 { (format!("Kraken {} s", kc.ceil() as i32), col::BONE_DIM) } else { ("Kraken rufen (C)".to_string(), col::SOUL) };
                text::t(f, art, &s, 8.0, 63.0, c);
            }
        }
        if self.shanty_t > 0.0 {
            text::tc(f, art, &format!("♪ {}", self.shanty_name), w / 2.0, 30.0, col::SOUL);
        }
        let pt = if self.save.inf_pearls.is_some() { "unendlich".to_string() } else { (self.pearl_shown as i64).to_string() };
        let pw = text::width(art, &pt);
        f.ui_spr(&art.spr("i:pearl"), w - 26.0 - pw, h - 24.0, SprOpt::default());
        text::tr(f, art, &pt, w - 8.0, h - 18.0, col::BONE);
        if !self.input.using_touch {
            text::tc(f, art, "←→ steuern · ↑↓ Segel · J/L Breitseite · F Shanty · E anlegen", w / 2.0, h - 12.0, [143, 163, 168, 200]);
        }
    }

    /// Grundbild der Seekarte (zwei Kacheln je Bildpunkt): Wasser nach Tiefe, Land nach Biom
    /// wie auf vergilbtem Papier, Küstenlinien in Tinte.
    fn build_map(&mut self) {
        let (cw, chh) = (MAP_W, MAP_H);
        let mut v = vec![[0u8; 4]; (cw * chh) as usize];
        let w = &self.world;
        let land = |tx: i32, ty: i32| !matches!(w.g(tx, ty), Mat::Water | Mat::Abyss);
        for y in 0..chh {
            for x in 0..cw {
                let (tx, ty) = (x * 2, y * 2);
                let i = crate::world::idx(tx, ty);
                let g = w.g(tx, ty);
                let n = sw_art::noise::h01(x, y, 17) * 10.0;
                let mut c: [f32; 3] = match g {
                    Mat::Water => {
                        // Tiefe: am Ufer hell türkis, draußen tiefes Tintenblau
                        let d = (w.shore[i] as f32 / 14.0).min(1.0);
                        let (a, b) = ([78.0, 120.0, 128.0], [22.0, 40.0, 62.0]);
                        [a[0] + (b[0] - a[0]) * d, a[1] + (b[1] - a[1]) * d, a[2] + (b[2] - a[2]) * d]
                    }
                    Mat::Abyss => [10.0, 6.0, 10.0],
                    _ => match w.biome[i] {
                        sw_art::terrain::Biome::Frost => [196.0, 196.0, 184.0],
                        sw_art::terrain::Biome::Fire => [150.0, 104.0, 82.0],
                        sw_art::terrain::Biome::Earth => [112.0, 120.0, 82.0],
                        sw_art::terrain::Biome::End => [120.0, 54.0, 58.0],
                        sw_art::terrain::Biome::Wind => [150.0, 146.0, 118.0],
                        sw_art::terrain::Biome::Hub => [140.0, 112.0, 92.0],
                        _ => [134.0, 136.0, 104.0],
                    },
                };
                if g != Mat::Water && g != Mat::Abyss {
                    // Höhe dunkelt das Papier ab, Wege und Klippen in Tinte
                    let l = w.lv(tx, ty) as f32;
                    c = [c[0] - l * 9.0, c[1] - l * 9.0, c[2] - l * 7.0];
                    if g == Mat::Sand {
                        c = [176.0, 160.0, 120.0];
                    }
                    if w.path[i] {
                        c = [112.0, 86.0, 62.0];
                    }
                    if w.cliff[i] {
                        c = [58.0, 50.0, 44.0];
                    }
                    // Küstenlinie
                    if [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|&(dx, dy)| !land(tx + dx, ty + dy)) {
                        c = [40.0, 34.0, 30.0];
                    }
                } else if g == Mat::Water && w.shore[i] < 2 && [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|&(dx, dy)| land(tx + dx, ty + dy)) {
                    c = [150.0, 186.0, 182.0];
                }
                // Wellenschraffur auf hoher See
                if g == Mat::Water && w.shore[i] > 8 && (x + y * 3) % 23 == 0 && (y / 6) % 3 == 0 {
                    c = [c[0] + 14.0, c[1] + 18.0, c[2] + 22.0];
                }
                v[(y * cw + x) as usize] = [(c[0] + n).clamp(0.0, 255.0) as u8, (c[1] + n).clamp(0.0, 255.0) as u8, (c[2] + n * 0.8).clamp(0.0, 255.0) as u8, 255];
            }
        }
        self.ui.map_cache = v;
    }

    fn draw_map(&mut self, f: &mut Frame, art: &Art) {
        if self.ui.map_cache.is_empty() {
            self.build_map();
        }
        // Bild hochladen, wenn sich die aufgedeckten Felder geändert haben (Nebel über dem Rest)
        if self.ui.map_ver != self.chart_ver {
            self.ui.map_ver = self.chart_ver;
            let (cw, chh) = (MAP_W, MAP_H);
            let cell = CHART_CELL / 2;
            let mut data = vec![0u8; (cw * chh * 4) as usize];
            for y in 0..chh {
                for x in 0..cw {
                    let o = ((y * cw + x) * 4) as usize;
                    let c = self.ui.map_cache[(y * cw + x) as usize];
                    let seen = chart_has(&self.save.chart, x / cell, y / cell);
                    let px = if seen {
                        c
                    } else {
                        // Nebel: dunkles, fleckiges Papier, an den Rändern zu bekannten Feldern weich
                        let near = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| chart_has(&self.save.chart, x / cell + dx, y / cell + dy));
                        let n = sw_art::noise::h01(x / 2, y / 2, 5);
                        let k = if near { 0.32 + n * 0.12 } else { 0.12 + n * 0.06 };
                        let base = [52.0, 44.0, 36.0];
                        [(base[0] * k * 2.0 + c[0] as f32 * k * 0.5) as u8, (base[1] * k * 2.0 + c[1] as f32 * k * 0.5) as u8, (base[2] * k * 2.0 + c[2] as f32 * k * 0.5) as u8, 255]
                    };
                    data[o..o + 4].copy_from_slice(&px);
                }
            }
            f.uploads.push(crate::gfx::Upload { tex: crate::gfx::Tex::Map, layer: 0, x: 0, y: 0, w: cw as u32, h: chh as u32, data });
        }
        let (w, h) = f.ui_size();
        let (cw, chh) = (MAP_W as f32, MAP_H as f32);
        let sc = ((w - 24.0) / cw).min((h - 44.0) / chh).max(0.2);
        let (mw, mh) = (cw * sc, chh * sc);
        let mx = (w / 2.0 - mw / 2.0).round();
        let my = (h / 2.0 - mh / 2.0).round() + 6.0;
        self.ui.map_rect = [mx, my, mw, mh];
        Ui::rect(f, 0.0, 0.0, w, h, [5, 8, 12, 220]);
        Ui::panel(f, art, mx - 4.0, my - 4.0, mw + 8.0, mh + 8.0);
        // Ausschnitt: ganze Welt oder um die eigene Position (Anteile 0..1 der Karte)
        let zf = [1.0f32, 2.5, 5.0][self.ui.map_zoom.min(2)];
        let (px, py) = if self.sailing { (self.ship.hull.x, self.ship.hull.y) } else { (self.player.a.x, self.player.a.y) };
        let (ww, wh) = ((MW * TS) as f32, (MH * TS) as f32);
        let half = (0.5 / zf, 0.5 / zf);
        let mut cxu = (px / ww + self.ui.map_pan.0).clamp(half.0, 1.0 - half.0);
        let mut cyu = (py / wh + self.ui.map_pan.1).clamp(half.1, 1.0 - half.1);
        if zf <= 1.0 {
            cxu = 0.5;
            cyu = 0.5;
        }
        self.ui.map_pan = (cxu - px / ww, cyu - py / wh);
        let (u0, v0) = (cxu - half.0, cyu - half.1);
        f.ui_map(mx, my, mw, mh, [u0, v0, u0 + half.0 * 2.0, v0 + half.1 * 2.0], [255, 255, 255, 255]);
        // Welt-Pixel → Bildschirm (UI) im Ausschnitt; außerhalb: None
        let to_ui = |x: f32, y: f32| -> Option<(f32, f32)> {
            let (u, v) = ((x / ww - u0) * zf, (y / wh - v0) * zf);
            (u >= 0.0 && v >= 0.0 && u <= 1.0 && v <= 1.0).then(|| (mx + u * mw, my + v * mh))
        };
        let k = sc / (2.0 * TS as f32);
        let _ = k;
        let seen_px = |s: &Self, x: f32, y: f32| chart_has(&s.save.chart, (x / TS as f32) as i32 / CHART_CELL, (y / TS as f32) as i32 / CHART_CELL);
        for z in ZONES {
            let d = z.def();
            let key = d.key.to_string();
            if self.save.explored.contains(&key) {
                let (x, y) = (((d.cx * TS) as f32), ((d.cy - d.ry) * TS) as f32);
                if let Some((ux, uy)) = to_ui(x, y) {
                    text::tc(f, art, d.name, ux, uy - 12.0, col::BONE);
                }
            }
        }
        // wilde Inseln: Namen, sobald man dort war; sonst nur ein Fragezeichen, wenn aufgedeckt
        for wi in &self.world.wild {
            let (x, y) = (((wi.r.cx * TS) as f32), ((wi.r.cy * TS) as f32));
            let Some((ux, uy)) = to_ui(x, y) else { continue };
            if self.save.explored.contains(&wi.key) {
                text::tc(f, art, wi.name, ux, uy - wi.r.ry as f32 * TS as f32 / wh * mh * zf - 10.0, col::BONE_DIM);
            } else if seen_px(self, x, y) {
                text::tc(f, art, "?", ux, uy - 3.0, col::BONE_DIM);
            }
        }
        // Seegebiete der Seebosse
        for sr in crate::world::SEAS.iter() {
            let (cx, cy) = sr.center();
            if !seen_px(self, cx, cy) {
                continue;
            }
            let Some((ux, uy)) = to_ui(cx, cy) else { continue };
            let done = self.save.sea_kings.get(sr.el).copied().unwrap_or(false);
            let c = match sr.el {
                "fire" => [220, 110, 60, 255],
                "ice" => [150, 210, 240, 255],
                "wind" => [180, 190, 220, 255],
                _ => [120, 210, 120, 255],
            };
            text::tc(f, art, sr.name, ux, uy - 12.0, if done { col::BONE_DIM } else { c });
            if !done {
                Ui::rect(f, ux - 2.0, uy - 2.0, 4.0, 4.0, c);
            }
        }
        for fi in &self.world.fires {
            if self.save.lit_fires.contains(&fi.id) {
                if let Some((ux, uy)) = to_ui(fi.x, fi.y) {
                    Ui::rect(f, ux - 1.5, uy - 1.5, 3.0, 3.0, col::SOUL);
                }
            }
        }
        let blink = (self.ui.t * 3.0) as i32 % 2 == 0;
        if let Some((ux, uy)) = to_ui(px, py) {
            Ui::rect(f, ux - 2.5, uy - 2.5, 5.0, 5.0, if blink { col::GOLD } else { col::BLOOD_L });
        }
        if self.whirlpool_open {
            let (wx, wy) = self.world.whirlpool;
            if let Some((ux, uy)) = to_ui(wx, wy) {
                Ui::rect(f, ux - 2.5, uy - 2.5, 5.0, 5.0, col::SOUL);
            }
        }
        let zl = ["Ganze Welt", "Umgebung", "Nah"][self.ui.map_zoom.min(2)];
        text::tr(f, art, zl, mx + mw - 4.0, my + mh + 6.0, col::BONE_DIM);
        text::display(f, art, "Seekarte", w / 2.0, 5.0, col::GOLD, Al::C, 10.0);
        text::tc(f, art, if self.input.using_touch { "Karte antippen: Zoom · außerhalb: schließen" } else { "Enter/J Zoom · Pfeile schieben · M schließen" }, w / 2.0, h - 12.0, col::BONE_DIM);
    }
}
