//! Atlas-Seiten (2048²) mit drei Ebenen: Farbe, Normale+Höhe, Leuchten+Glanz.
use crate::canvas::Canvas;
use std::collections::HashMap;

pub const PAGE: i32 = 2048;

#[derive(Clone, Copy, Debug, Default)]
pub struct Spr {
    pub page: u16,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    /// Ankerpunkt (Fuß) relativ zur linken oberen Ecke
    pub ax: i16,
    pub ay: i16,
    /// Texel je Weltpixel (0/1 = Pixelgrafik, 2 = HD: doppelt so fein gespeichert, weich gefiltert);
    /// w, h, ax, ay bleiben in Weltpixeln, das Texelrechteck ist w·k × h·k groß
    pub k: u8,
}
impl Spr {
    /// Texeldichte (mindestens 1; Bit 7 von `k` = weich filtern, siehe `smooth`)
    pub fn tk(&self) -> f32 {
        (self.k & 0x7F).max(1) as f32
    }
    /// weich (bilinear) zeichnen: HD-Bilder und fein überabgetastete Bilder in einfacher Dichte
    pub fn smooth(&self) -> bool {
        (self.k & 0x7F) > 1 || self.k & 0x80 != 0
    }
}

pub struct Page {
    pub w: i32,
    pub h: i32,
    pub col: Vec<u8>,
    pub nrm: Vec<u8>,
    pub dirty: bool,
}
impl Page {
    fn new() -> Self {
        Self::with_size(PAGE, PAGE)
    }
    pub fn with_size(w: i32, h: i32) -> Self {
        let n = (w * h * 4) as usize;
        let mut nrm = vec![0u8; n];
        for i in (0..n).step_by(4) {
            nrm[i] = 128;
            nrm[i + 1] = 128;
        }
        Page { w, h, col: vec![0; n], nrm, dirty: true }
    }
}

pub struct Atlas {
    pub pages: Vec<Page>,
    pub map: HashMap<String, Spr>,
    x: i32,
    y: i32,
    row: i32,
    /// Normalstärke
    pub nk: f32,
    /// nutzbare Breite (für Bilder, die später in einen schmaleren Streifen kopiert werden)
    pub lim: i32,
    /// Seitenhöhe (Standard: `PAGE`, bei Teilbereichen kleiner)
    pub page_h: i32,
    /// Bilder beim Einfügen in den Pixelstil umsetzen (`pixstyle`): Welt-Grafik ja, Oberfläche,
    /// Schrift und fertige PixelLab-Bilder nein
    pub style: bool,
    /// Texeldichte der nächsten Bilder (1 = Pixelgrafik; 2 = HD, Bild liegt doppelt so fein vor,
    /// Anker in Bildtexeln; ohne Pixelstil)
    pub k: i32,
    /// Comic/Tusche: Pixelbilder beim Einfügen mit `hd::comicize` in HD (2 Texel je Weltpixel) umsetzen
    pub comic: bool,
    /// neue Bilder weich filtern (fein überabgetastet, z. B. die Riesenspinne): setzt Bit 7 von `Spr.k`
    pub smooth: bool,
}

impl Default for Atlas {
    fn default() -> Self {
        Self::new()
    }
}

impl Atlas {
    pub fn new() -> Self {
        let mut a = Atlas { pages: vec![Page::new()], map: HashMap::new(), x: 4, y: 4, row: 0, nk: 0.68, lim: PAGE, page_h: PAGE, style: false, k: 1, comic: false, smooth: false };
        // weißes Texel für Flächen
        for j in 0..2 {
            for i in 0..2 {
                let o = ((j * PAGE + i) * 4) as usize;
                a.pages[0].col[o..o + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        a
    }
    /// Arbeitsatlas in genau passender Streifengröße `(w, h)` – spart bis zu 33 MB pro Umbau.
    pub fn with_size(w: i32, h: i32) -> Self {
        Atlas { pages: vec![Page::with_size(w, h)], map: HashMap::new(), x: 4, y: 4, row: 0, nk: 0.68, lim: w, page_h: h, style: false, k: 1, comic: false, smooth: false }
    }
    pub fn get(&self, name: &str) -> Spr {
        match self.map.get(name) {
            Some(s) => *s,
            None => {
                eprintln!("Sprite fehlt: {name}");
                Spr { page: 0, x: 0, y: 0, w: 1, h: 1, ax: 0, ay: 0, k: 1 }
            }
        }
    }
    pub fn has(&self, name: &str) -> bool {
        self.map.contains_key(name)
    }
    /// Freie Fläche reservieren (z. B. für Bilder, die später ersetzt werden): Seite, x, y.
    pub fn reserve(&mut self, w: i32, h: i32) -> (usize, i32, i32) {
        self.place(w, h)
    }
    /// Belegte Seiten (letzte Seite anteilig) – für das Log.
    pub fn used(&self) -> f32 {
        (self.pages.len() - 1) as f32 + (self.y + self.row) as f32 / self.page_h as f32
    }
    /// Belegte Höhe in Pixeln auf der aktuellen Seite.
    pub fn used_px(&self) -> i32 {
        self.y + self.row
    }
    fn place(&mut self, w: i32, h: i32) -> (usize, i32, i32) {
        if self.x + w + 2 > self.lim {
            self.x = 4;
            self.y += self.row + 3;
            self.row = 0;
        }
        let pad_y = if self.page_h < PAGE { 0 } else { 2 };
        if self.y + h + pad_y > self.page_h {
            self.pages.push(Page::with_size(self.lim, self.page_h));
            self.x = 4;
            self.y = 4;
            self.row = 0;
        }
        let r = (self.pages.len() - 1, self.x, self.y);
        self.x += w + 3;
        self.row = self.row.max(h);
        r
    }
    /// Sprite einfügen; (ax, ay) = Fußpunkt.
    pub fn add(&mut self, name: &str, c: &Canvas, ax: i32, ay: i32) -> Spr {
        if self.comic && self.k <= 1 {
            let cc = crate::hd::comicize(c);
            self.k = crate::hd::K;
            let s = self.add_hd(name, &cc, ax * 2 + 2, ay * 2 + 2);
            self.k = 1;
            return s;
        }
        if self.k > 1 {
            return self.add_hd(name, c, ax, ay);
        }
        if self.style {
            // Pixelstil: Umriss rundherum, Fußpunkt rückt um (1, 1)
            let sc = crate::pixstyle::pixel_style(c);
            self.style = false;
            let s = self.add(name, &sc, ax + 1, ay + 1);
            self.style = true;
            return s;
        }
        assert!(c.w <= self.lim && c.h <= self.page_h, "zu groß: {name}");
        let (pi, px, py) = self.place(c.w, c.h);
        let nk = self.nk;
        let pg = &mut self.pages[pi];
        let pw = pg.w;
        pg.dirty = true;
        for y in 0..c.h {
            for x in 0..c.w {
                let i = c.idx(x, y);
                if c.col[i][3] == 0 {
                    continue;
                }
                let o = (((py + y) * pw + px + x) * 4) as usize;
                let (cc, nn) = encode_px(c, x, y, nk, Some(ay));
                pg.col[o..o + 4].copy_from_slice(&cc);
                pg.nrm[o..o + 4].copy_from_slice(&nn);
            }
        }
        let s = Spr { page: pi as u16, x: px as u16, y: py as u16, w: c.w as u16, h: c.h as u16, ax: ax as i16, ay: ay as i16, k: if self.smooth { 0x81 } else { 1 } };
        self.map.insert(name.to_string(), s);
        s
    }
    /// HD-Bild (Texeldichte `self.k`): Platz für ein Vielfaches von k, Höhen in Weltpixel umgerechnet,
    /// Anker (in Bildtexeln) auf Weltpixel gerundet
    fn add_hd(&mut self, name: &str, c: &Canvas, ax: i32, ay: i32) -> Spr {
        let k = self.k;
        let (w, h) = ((c.w + k - 1) / k, (c.h + k - 1) / k);
        assert!(w * k <= self.lim && h * k <= self.page_h, "zu groß: {name}");
        let (pi, px, py) = self.place(w * k, h * k);
        let nk = self.nk;
        let pg = &mut self.pages[pi];
        let pw = pg.w;
        pg.dirty = true;
        for y in 0..c.h {
            for x in 0..c.w {
                let i = c.idx(x, y);
                if c.col[i][3] == 0 {
                    continue;
                }
                let o = (((py + y) * pw + px + x) * 4) as usize;
                let (cc, mut nn) = encode_px(c, x, y, nk, Some(ay));
                nn[2] = (nn[2] as f32 / k as f32).round() as u8;
                pg.col[o..o + 4].copy_from_slice(&cc);
                pg.nrm[o..o + 4].copy_from_slice(&nn);
            }
        }
        let r = |v: i32| (v as f32 / k as f32).round() as i16;
        let s = Spr { page: pi as u16, x: px as u16, y: py as u16, w: w as u16, h: h as u16, ax: r(ax), ay: r(ay), k: k as u8 };
        self.map.insert(name.to_string(), s);
        s
    }
    /// Sprite mit automatisch beschnittenem Rand.
    pub fn add_trim(&mut self, name: &str, c: &Canvas, ax: i32, ay: i32) -> Spr {
        match c.bounds() {
            Some((x0, y0, x1, y1)) => {
                // HD: Beschnitt auf das Texelraster k ausrichten (Anker bleibt ganzzahlig in Weltpixeln)
                let k = self.k.max(1);
                let (x0, y0) = (x0 - x0.rem_euclid(k), y0 - y0.rem_euclid(k));
                let cc = c.crop(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
                // (der Fußpunkt steht schon richtig im Eintrag, im Pixelstil um (1, 1) verschoben)
                self.add(name, &cc, ax - x0, ay - y0)
            }
            None => self.add(name, c, ax, ay),
        }
    }
}

/// Kodiert ein Pixel für die GPU:
/// Farbe: rgb, Alpha 255 = deckend, 128..254 = deckend + Leuchten (Stärke), 0 = leer.
/// Normale: r,g = Normale xy, b = Höhe über Grund / 2, a = Glanz.
pub fn encode_px(c: &Canvas, x: i32, y: i32, nk: f32, anchor_y: Option<i32>) -> ([u8; 4], [u8; 4]) {
    let i = c.idx(x, y);
    let col = c.col[i];
    if col[3] == 0 {
        // durchsichtig: Boden-Chunks tragen hier Uferabstand und Wasserart (sonst 0)
        let e = c.emi[i];
        return ([0, 0, 0, 0], [128, 128, e[0], e[1]]);
    }
    let n = c.normal_at(x, y, nk);
    let elev = if c.ev[i] >= 0.0 {
        c.ev[i]
    } else if c.standing {
        anchor_y.map(|ay| (ay - y) as f32).unwrap_or(0.0)
    } else {
        0.0
    };
    let e = c.emi[i];
    let mut a = 255u8;
    let mut rgb = [col[0], col[1], col[2]];
    let el = e[0].max(e[1]).max(e[2]);
    if el > 8 {
        // Leuchtfarbe übernimmt die Pixelfarbe, Stärke aus Helligkeit
        let k = el as f32 / 255.0; // 0..1
        rgb = [e[0].max(col[0] / 2), e[1].max(col[1] / 2), e[2].max(col[2] / 2)];
        a = (128.0 + (k * 0.5).min(0.49) * 254.0) as u8; // Shader: (a-0.5)*4 → bis ~2
        a = a.min(254);
    }
    (
        [rgb[0], rgb[1], rgb[2], a],
        [((n[0] * 0.5 + 0.5) * 255.0) as u8, ((n[1] * 0.5 + 0.5) * 255.0) as u8, (elev * 0.5).clamp(0.0, 255.0) as u8, e[3]],
    )
}

/// Ganze Leinwand kodieren (z. B. Boden-Chunks).
pub fn encode_canvas(c: &Canvas, nk: f32) -> (Vec<u8>, Vec<u8>) {
    let n = (c.w * c.h * 4) as usize;
    let mut col = vec![0u8; n];
    let mut nrm = vec![0u8; n];
    encode_rows(c, nk, 0, c.h, &mut col, &mut nrm);
    (col, nrm)
}

/// Zeilen y0..y1 einer Leinwand in fertige Puffer (Breite × Höhe × 4) kodieren.
pub fn encode_rows(c: &Canvas, nk: f32, y0: i32, y1: i32, col: &mut [u8], nrm: &mut [u8]) {
    for y in y0.max(0)..y1.min(c.h) {
        for x in 0..c.w {
            let (a, b) = encode_px(c, x, y, nk, None);
            let o = ((y * c.w + x) * 4) as usize;
            col[o..o + 4].copy_from_slice(&a);
            nrm[o..o + 4].copy_from_slice(&b);
        }
    }
}
