use sw_art::canvas::Canvas;
use sw_art::color::*;
use sw_art::flora::*;
use sw_art::light::*;
use sw_art::png;
use sw_art::terrain::*;

struct Flat(Biome, Mat);
impl TerrainMap for Flat {
    fn size(&self) -> (i32, i32) { (64, 64) }
    fn mat(&self, _tx: i32, _ty: i32) -> Mat { self.1 }
    fn level(&self, _tx: i32, _ty: i32) -> u8 { 0 }
    fn face(&self, _tx: i32, _ty: i32) -> Option<(i32, i32, u8, u8)> { None }
    fn stairs(&self, _tx: i32, _ty: i32) -> bool { false }
    fn biome(&self, _tx: i32, _ty: i32) -> Biome { self.0 }
}

/// Stufe zum Testen der Kanten: oben Ebene 1 (wellige Kante), unten Ebene 0
struct Steps(Biome, Mat);
impl TerrainMap for Steps {
    fn size(&self) -> (i32, i32) { (64, 64) }
    fn mat(&self, _tx: i32, _ty: i32) -> Mat { self.1 }
    fn level(&self, _tx: i32, ty: i32) -> u8 { if ty < 10 { 1 } else { 0 } }
    fn lpx(&self, px: i32, py: i32) -> u8 { if (py as f32) < 300.0 + (px as f32 / 37.0).sin() * 14.0 && px > 40 && px < 216 && py > 60 { 1 } else { 0 } }
    fn face(&self, _tx: i32, _ty: i32) -> Option<(i32, i32, u8, u8)> { None }
    fn stairs(&self, tx: i32, ty: i32) -> bool { (tx == 4 || tx == 5) && (7..=9).contains(&ty) }
    fn biome(&self, _tx: i32, _ty: i32) -> Biome { self.0 }
}

fn save_lit(c: &Canvas, path: &str, scale: u32) {
    let env = LightEnv {
        ambient: [0.5, 0.52, 0.62],
        sun_dir: [-0.55, -0.15, 0.82],
        sun_col: [0.75, 0.68, 0.55],
        lights: vec![PLight { x: 300.0, y: 520.0, z: 50.0, r: 300.0, col: [1.4, 0.9, 0.4] }],
    };
    let lit = shade_canvas(c, &env, 0.0, 0.0, 0.55);
    let (w, h) = (c.w as u32, c.h as u32);
    let mut big = vec![0u8; (w * h * scale * scale * 4) as usize];
    for y in 0..h * scale {
        for x in 0..w * scale {
            let s = (((y / scale) * w + x / scale) * 4) as usize;
            let d = ((y * w * scale + x) * 4) as usize;
            big[d..d + 4].copy_from_slice(&lit[s..s + 4]);
        }
    }
    png::save(path, w * scale, h * scale, &big);
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/prev".into());
    let what = std::env::args().nth(2).unwrap_or("trees".into());
    std::fs::create_dir_all(&out).ok();
    let mut mats = Materials::new();
    let en = EdgeNoise::new();
    let (w, h) = (1280, 720);
    let mut bg = bake_chunk(&Flat(Biome::Hub, Mat::Grass), &mut mats, &en, 0, 0, 1280);
    bg = bg.crop(0, 0, w, h);
    match what.as_str() {
        "trees" => {
            let t = std::time::Instant::now();
            let items: Vec<(TreeOut, i32, i32)> = vec![
                (blossom_tree("blossom", Some("pink"), 1, 3), 160, 300),
                (blossom_tree("violet", Some("violet"), 0, 5), 420, 280),
                (blossom_tree("blue", None, 0, 7), 640, 300),
                (blossom_tree("teal", None, 0, 8), 860, 290),
                (blossom_tree("red", None, 0, 9), 1080, 300),
                (palm("palmleaf", 2), 140, 640),
                (swamp_tree(4), 380, 660),
                (dead_tree(5, true), 600, 650),
                (blossom_tree("snowy", None, 0, 11), 800, 660),
            ];
            eprintln!("Bäume {:?}", t.elapsed());
            for (tr, x, y) in &items {
                bg.place(&tr.c, *x, *y, tr.ax, tr.ay);
            }
            let b1 = bush("blue", 1, 64, 50);
            let b2 = bush("pink", 2, 56, 44);
            let b3 = bush("teal", 3, 50, 40);
            bg.place(&b1, 980, 560, 32, 48);
            bg.place(&b2, 1060, 600, 28, 42);
            bg.place(&b3, 1180, 560, 25, 38);
            let f = fern(1, "green");
            bg.place(&f, 1000, 680, 27, 37);
            let bl = big_leaves(2, "teal", 5);
            bg.place(&bl, 1100, 700, 35, 57);
            let rk = rock(3, 60, 40, Some(&FPal::get("green")), &FPal::get("stone"));
            bg.place(&rk, 1220, 700, 30, 38);
            let cr = crystal(hex(0x5FC8F2), 2);
            bg.place(&cr, 930, 700, 17, 45);
            let fl = flowers(hex(0xF6F2E4), 1);
            bg.place(&fl, 500, 700, 13, 8);
            let tf = tuft(&biome_pal(Biome::Hub).grass, 1, true);
            bg.place(&tf, 520, 690, 13, 26);
            save_lit(&bg, &format!("{out}/trees.png"), 1);
        }
        "props" => {
            use sw_art::buildings::*;
            use sw_art::props::*;
            let mut bg = bake_chunk(&Flat(Biome::Hub, Mat::Dirt), &mut mats, &en, 0, 0, 1280).crop(0, 0, w, h);
            let list: Vec<(PropArt, i32, i32)> = vec![
                (townhouse(0), 110, 230), (townhouse(1), 310, 230), (tavern(), 560, 240), (forge(), 800, 200),
                (wreck(), 1100, 200),
                (saberfire(), 60, 330), (torch(), 110, 330), (lamppost(), 150, 330), (lantern_pole(1), 190, 330),
                (glow_flower(), 240, 330), (marble_pillar(), 290, 340), (marble_stone(), 340, 330), (guardian(), 400, 350),
                (marble_arch(), 500, 350), (rim_post(), 570, 330), (fence_h(), 640, 330), (fence_post(2), 690, 330),
                (bench(), 750, 330), (table(), 820, 330), (crates(), 890, 330), (barrels(), 950, 330), (well(), 1030, 340),
                (stall(0), 1130, 350), (stall(1), 1230, 350),
                (rowboat(), 70, 450), (anchor_deco(), 150, 450), (nets(), 220, 450), (signpost(), 280, 450), (laundry(2), 370, 450),
                (flower_pot(1), 440, 450), (stone_column(2), 490, 460), (bridge_post(), 530, 450), (log_pile(), 590, 450),
                (tent(), 690, 460), (haybale(), 770, 450), (cannon(), 840, 450), (flag_pole(), 900, 460), (chest(false), 950, 450), (chest(true), 1000, 450),
                (grave(0), 1050, 450), (grave(1), 1090, 450), (skull_pile(), 1140, 450), (pedestal("figureheadSlot", None), 1200, 450),
                (figurehead("fire"), 60, 600), (figurehead("ice"), 120, 600), (figurehead("wind"), 180, 600), (figurehead("earth"), 240, 600),
                (fog_gate(), 330, 600), (sunken_figurehead(), 420, 600),
                (hub_tree(), 800, 700), (hub_crown(), 800, 560),
            ];
            for (pa, x, y) in &list {
                bg.place(&pa.c, *x, *y, pa.ax, pa.ay);
            }
            save_lit(&bg, &format!("{out}/props.png"), 1);
        }
        "village" => {
            // Dorf im Dark-Fantasy-Stil (Häuser, Taverne, Brunnen, Stände, Lumpen, Bannpfahl, Galgen)
            use sw_art::buildings::*;
            use sw_art::props::*;
            let mut bg = bake_chunk(&Flat(Biome::Wind, Mat::Cobble), &mut mats, &en, 0, 0, 1280).crop(0, 0, w, h);
            let list: Vec<(PropArt, i32, i32)> = vec![
                (townhouse(0), 110, 250), (townhouse(1), 330, 250), (townhouse(2), 580, 250), (tavern(), 900, 260),
                (well(), 120, 420), (stall(0), 260, 440), (stall(1), 400, 440), (laundry(2), 520, 420),
                (flower_pot(1), 600, 420), (ward_post(0), 660, 430), (sw_art::grave::gibbet(0), 760, 460), (lamppost(), 860, 430),
            ];
            for (pa, x, y) in &list {
                let c = sw_art::pixstyle::pixel_style(&pa.c);
                bg.place(&c, *x, *y, pa.ax + (c.w - pa.c.w) / 2, pa.ay + (c.h - pa.c.h) / 2);
            }
            save_lit(&bg, &format!("{out}/village.png"), 1);
        }
        "dutchpl" => {
            // PixelLab-Holländer (×8) neben dem eigenen Schiff, dazu Spiegelmond und Kettenglieder
            let t = std::time::Instant::now();
            let (c, ax, ay) = sw_art::pixellab::dutchman();
            eprintln!("Holländer (PixelLab): {:?} {}×{} Fuß {ax},{ay}", t.elapsed(), c.w, c.h);
            let pl = sw_art::ships::ship_frame("player", 4, Default::default());
            let mut bg = Canvas::new(1800, 1200);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x1E3A4A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water[2]; } }
            bg.place(&c, 640, 1080, ax, ay);
            bg.place(&pl, 1450, 1100, pl.w / 2, pl.h - 92);
            let m = sw_art::malakor::moon_orb();
            bg.place(&m, 1500, 300, 70, 70);
            let l0 = sw_art::malakor::chain_link(false);
            let l1 = sw_art::malakor::chain_link(true);
            for k in 0..8 {
                let l = if k % 2 == 0 { &l0 } else { &l1 };
                bg.place(l, 1380 + k * 14, 470, 9, l.h / 2);
            }
            save_lit(&bg, &format!("{out}/dutchpl.png"), 1);
        }
        "dutchman" => {
            let t = std::time::Instant::now();
            let c = sw_art::ships::ship_frame("dutchman", std::env::var("K").ok().and_then(|v| v.parse().ok()).unwrap_or(4), Default::default());
            eprintln!("Holländer: {:?} {:?}", t.elapsed(), c.bounds());
            let pl = sw_art::ships::ship_frame("player", 4, Default::default());
            let mut bg = Canvas::new(2000, 1400);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x1E3A4A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water[2]; } }
            bg.place(&c, 900, 1200, c.w / 2, c.h - 300);
            eprintln!("{:?}", c.bounds());
            bg.place(&pl, 1800, 1300, pl.w / 2, pl.h - 92);
            save_lit(&bg, &format!("{out}/dutchman.png"), 1);
        }
        "shipsize" => {
            for (st, u) in [("player", 0u8), ("player", 5), ("player", 10), ("fire", 0)] {
                let mut a = sw_art::atlas::Atlas::new();
                a.lim = 2040;
                for k in 0..=8 {
                    if st != "player" && k % 2 == 1 { continue; }
                    let c = sw_art::ships::ship_frame(st, k, sw_art::ships::Upg { speed: u, def: u, atk: u });
                    let b = c.bounds().unwrap();
                    eprintln!("{st} {k}: {}x{}", b.2 - b.0, b.3 - b.1);
                    a.add_trim(&format!("{k}"), &c, c.w / 2, c.h - 10);
                }
                eprintln!("{st} {u}: used {:.0} px", a.used() * 2048.0);
            }
        }
        "grave" => {
            use sw_art::grave::*;
            use sw_art::props::PropArt;
            let mut bg = bake_chunk(&Flat(Biome::Coast, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 900, 420);
            let list: Vec<(PropArt, i32, i32)> = vec![
                (gallows(0), 90, 170), (gallows(1), 250, 170), (gibbet(0), 360, 170), (gibbet(1), 440, 170),
                (coffin(0, 0), 520, 120), (coffin(1, 0), 580, 120), (coffin(2, 1), 640, 120), (coffin(3, 2), 720, 120),
                (buried(0), 520, 200), (buried(1), 590, 200), (buried(2), 660, 200), (open_grave(0), 750, 200),
                (sitting_dead(0), 830, 120), (sitting_dead(1), 830, 200),
            ];
            // eingesponnene Leiche: liegend und im offenen Sarg
            let wh = sw_art::structures::wrapped_body(false);
            bg.place(&wh, 140, 300, 32, 26);
            let cf = coffin(1, 0);
            bg.place(&cf.c, 260, 330, cf.ax, cf.ay);
            let wv = sw_art::structures::wrapped_body(true);
            bg.place(&wv, 260, 330 - 11, 18, 58);
            for (pa, x, y) in &list {
                bg.place(&pa.c, *x, *y, pa.ax, pa.ay);
                for (k, f) in pa.frames.iter().enumerate().step_by(4) {
                    let ox = if pa.name.starts_with("gallows") { [-38, 0, 38][k / 4 % 3] } else { 42 - pa.ax + 14 };
                    let top = if pa.name.starts_with("gallows") { *y - 136 + 18 } else { *y - 150 + 12 };
                    bg.place(f, *x + ox, top + f.h - 2, f.w / 2, f.h - 2);
                    if !pa.name.starts_with("gallows") { break; }
                }
            }
            let lid = coffin_lid(0);
            bg.place(&lid, 100, 330, 20, 56);
            for (k, f) in hanged_frames(2, 9).iter().enumerate() {
                bg.place(f, 200 + k as i32 * 70, 400, f.w / 2, f.h - 2);
            }
            save_lit(&bg, &format!("{out}/grave.png"), 2);
        }
        "kraken" => {
            use sw_art::malakor::*;
            let mut bg = Canvas::new(1500, 640);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x2E3A3A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water[2]; } }
            let a = red_mantle(); bg.place(&a, 170, 360, 150, 330);
            let b0 = bone_mantle(false); bg.place(&b0, 480, 360, 150, 330);
            let b1 = bone_mantle(true); bg.place(&b1, 790, 360, 150, 330);
            let v = vertebra(); bg.place(&v, 1000, 100, 22, 20);
            let t = tentacle_seg(0x8A1E16, 0x3A0A0A, 0xE8A08A); bg.place(&t, 1060, 100, 20, 20);
            for k in 0..2 { let s = shark_skeleton(k); bg.place(&s.c, 1080 + k * 160 + 75 - 75, 250 + k * 80, s.ax, s.ay); }
            save_lit(&bg, &format!("{out}/kraken.png"), 1);
        }
        "malakor" => {
            use sw_art::chars::*;
            let (l, sc) = preset("malakor");
            let mut bg = bake_chunk(&Flat(Biome::Wind, Mat::Sand), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1100, 420);
            let mut x = 70;
            for (d, anim, f) in [("down", "idle", 0), ("down", "idle", 2), ("down", "walk", 1), ("down", "atk", 2), ("side", "idle", 0), ("side", "atk", 3), ("up", "idle", 0), ("down", "cast", 2)] {
                let fr = frame(&l, d, anim, f, sc);
                bg.place(&fr, x, 200, fr.w / 2, fr.h - 4);
                x += 130;
            }
            save_lit(&bg, &format!("{out}/malakor.png"), 2);
        }
        "detail" => {
            // Großansicht für Detailvergleiche: alte und neue Truhe, Säbelfeuer, Figuren und Gegner
            use sw_art::chars::*;
            let mut bg = bake_chunk(&Flat(Biome::Hub, Mat::Dirt), &mut mats, &en, 0, 0, 1280).crop(0, 0, 400, 200);
            let old_c = sw_art::props::chest(false);
            bg.place(&old_c.c, 40, 70, old_c.ax, old_c.ay);
            for (k, open) in [false, true].iter().enumerate() {
                let pa = sw_art::structures::chest_rig(*open);
                bg.place(&pa.c, 100 + k as i32 * 60, 70, pa.ax, pa.ay);
            }
            let sf = sw_art::props::saberfire();
            bg.place(&sf.c, 240, 74, sf.ax, sf.ay);
            let pl = player_look(&[0, 1, 1, 5, 0, 0, 0, 0, 0], "cutlass");
            let mut x = 30;
            for (l, s) in [(pl.clone(), 1.0)].into_iter().chain(["skeleton", "drowned", "stormSailor", "smith", "lanternMaid", "villagerA", "abyssPirate", "voodoo", "kingFire"].iter().map(|n| preset(n))) {
                let fr = frame(&l, "down", "idle", 0, s);
                bg.place(&fr, x, 180, fr.w / 2, fr.h - (4.0 * s) as i32);
                x += 38;
            }
            save_lit(&bg, &format!("{out}/detail.png"), 3);
        }
        "chars" => {
            use sw_art::chars::*;
            let mut bg = bake_chunk(&Flat(Biome::Hub, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 640, 360);
            let pl = player_look(&[0, 1, 1, 5, 0, 0, 0, 0, 0], "cutlass");
            let mut x = 30;
            for (anim, n) in ANIMS.iter() {
                for f in 0..*n {
                    let fr = frame(&pl, "down", anim, f, 1.0);
                    bg.place(&fr, x, 70, fr.w / 2, fr.h - 4);
                    x += 34;
                    if x > 620 { break; }
                }
                if x > 620 { break; }
            }
            let mut x = 30;
            for d in ["down", "up", "side"] {
                for f in 0..6 {
                    let fr = frame(&pl, d, "walk", f, 1.0);
                    bg.place(&fr, x, 150, fr.w / 2, fr.h - 4);
                    x += 34;
                }
            }
            let mut x = 30;
            for nm in ["skeleton", "skelBrute", "drowned", "stormSailor", "lanternMaid", "smith", "innkeep", "carver", "crewFire", "crewIce", "villagerA", "villagerD", "ashSkeleton"] {
                let (l, s) = preset(nm);
                let fr = frame(&l, "down", "idle", 0, s);
                bg.place(&fr, x, 230, fr.w / 2, fr.h - 4);
                x += 46;
            }
            let mut x = 50;
            for nm in ["kingFire", "kingIce", "kingWind", "kingEarth"] {
                let (l, s) = preset(nm);
                let fr = frame(&l, "down", "idle", 0, s);
                bg.place(&fr, x, 345, fr.w / 2, fr.h - 4);
                x += 80;
            }
            for (i, hat) in [1, 2, 3, 4].iter().enumerate() {
                let l = player_look(&[i as i32 % 2, i as i32, 2 + i as i32 % 3, i as i32, i as i32, *hat, i as i32 + 1, (i % 2) as i32, (i / 2 % 2) as i32], "rapier");
                let fr = frame(&l, "down", "idle", 0, 1.0);
                bg.place(&fr, 380 + i as i32 * 40, 345, fr.w / 2, fr.h - 4);
                let fr = frame(&l, "side", "atk", 3, 1.0);
                bg.place(&fr, 380 + i as i32 * 40, 290, fr.w / 2, fr.h - 4);
            }
            save_lit(&bg, &format!("{out}/chars.png"), 2);
        }
        "sexes" => {
            // Spielfigur als Mann und Frau mit verschiedenen Haaren, Hüten und Mänteln (vorn, Seite, hinten)
            use sw_art::chars::*;
            let mut bg = Canvas::new(560, 230);
            let floor = sw_art::color::hex(0x3A3440);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = floor; } }
            for k in 0..8 {
                let female = (k % 2) as i32;
                let v = [k as i32 / 4, k as i32 % 4, [1, 2, 3, 4][k / 2], (k as i32 * 2) % 6, if female == 1 { 0 } else { 2 }, [0, 1, 2, 4][k / 2], k as i32 % 6, 0, female];
                let l = player_look(&v, "cutlass");
                for (j, (dir, anim)) in [("down", "idle"), ("side", "walk"), ("up", "idle")].iter().enumerate() {
                    let fr = frame(&l, dir, anim, 1, 1.0);
                    bg.place(&fr, 34 + k as i32 * 66, 70 + j as i32 * 74, fr.w / 2, fr.h - 4);
                }
            }
            save_lit(&bg, &format!("{out}/sexes.png"), 2);
        }
        "beasts" => {
            use sw_art::creatures::*;
            let mut bg = bake_chunk(&Flat(Biome::Coast, Mat::Sand), &mut mats, &en, 0, 0, 1280).crop(0, 0, 640, 360);
            let wp = whirlpool();
            bg.place(&wp, 470, 350, 110, 150);
            save_lit(&bg, &format!("{out}/beasts.png"), 2);
        }
        "humans" => {
            use sw_art::chars::*;
            let mut bg = bake_chunk(&Flat(Biome::Hub, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 720);
            let arg: Option<Vec<String>> = std::env::args().nth(3).map(|a| a.split(',').map(|x| x.to_string()).collect());
            let names: Vec<String> = arg.unwrap_or_else(|| ["abyssPirate", "voodoo", "orcCaptain", "stormHarpy", "bellConstruct", "gorgonQueen", "clockStorm"].iter().map(|x| x.to_string()).collect());
            for (ri, nm) in names.iter().enumerate() {
                let (l, s) = preset(nm);
                let y = 20 + (ri as i32 + 1) * if names.len() <= 4 { 150 } else { 98 };
                let mut x = 40;
                for (d, a, f) in [("down", "idle", 0), ("side", "idle", 1), ("up", "idle", 2), ("side", "walk", 1), ("down", "walk", 4), ("side", "atk", 0), ("side", "atk", 3), ("down", "atk", 3), ("down", "cast", 2), ("down", "shoot", 1), ("down", "hurt", 0), ("down", "dead", 0)] {
                    let fr = frame(&l, d, a, f, s);
                    bg.place(&fr, x, y, fr.w / 2, fr.h - (4.0 * s) as i32);
                    x += (fr.w as f32 * 0.8) as i32;
                }
            }
            save_lit(&bg, &format!("{out}/humans.png"), 1);
        }
        "ground" => {
            // Bodenmaterialien mit Pixelstil (wie im Spiel), 4×4 Raster
            let list = [
                (Biome::Coast, Mat::Sand), (Biome::Hub, Mat::Grass), (Biome::Wind, Mat::Meadow), (Biome::Coast, Mat::Dirt),
                (Biome::Earth, Mat::Mud), (Biome::Earth, Mat::Moss), (Biome::Frost, Mat::Rock), (Biome::Frost, Mat::Snow),
                (Biome::Frost, Mat::Ice), (Biome::Fire, Mat::Ash), (Biome::Fire, Mat::Hex), (Biome::Hub, Mat::Cobble),
                (Biome::Hub, Mat::Marble), (Biome::Hub, Mat::Plank), (Biome::Wind, Mat::Cobble), (Biome::Fire, Mat::Rock),
            ];
            let sz = 160;
            let mut big = Canvas::new(sz * 4 + 10, sz * 4 + 10);
            for (k, (b, m)) in list.iter().enumerate() {
                let mut mm = Materials::new();
                let c = bake_chunk(&Flat(*b, *m), &mut mm, &en, 0, 0, sz);
                let (ox, oy) = ((k % 4) as i32 * (sz + 2) + 2, (k / 4) as i32 * (sz + 2) + 2);
                big.blit(&c, ox, oy, false);
            }
            save_lit(&big, &format!("{out}/ground.png"), 2);
            let t = std::time::Instant::now();
            let mut mm = Materials::new();
            for (b, m) in list.iter() {
                mm.get(*m, *b);
            }
            eprintln!("{} Materialien mit Pixelstil in {:?}", list.len(), t.elapsed());
            let t = std::time::Instant::now();
            let mut mm = Materials::new();
            mm.pixel = false;
            for (b, m) in list.iter() {
                mm.get(*m, *b);
            }
            eprintln!("{} Materialien ohne in {:?}", list.len(), t.elapsed());
        }
        "budget" => {
            // Atlasfläche je Bogen (beschnittene Bilder, einzigartige Bilder)
            use sw_art::beasts::*;
            use sw_art::chars;
            let mut total = 0i64;
            for k in KINDS.iter() {
                let t = std::time::Instant::now();
                let mut seen = std::collections::HashSet::new();
                let mut area = 0i64;
                for (di, d) in chars::DIRS.iter().enumerate() {
                    for (anim, n) in chars::ANIMS {
                        let wanted = if k.only.is_some() { anim == "idle" } else { matches!(anim, "idle" | "walk" | "atk" | "hurt") || (anim == "dead" && di == 0) || (anim == "shoot" && k.shoot) };
                        if !wanted { continue; }
                        for i in 0..n {
                            let ci = canon(k.key, anim, i);
                            let rd = if anim == "dead" { "down" } else { k.only.unwrap_or(d) };
                            if !seen.insert((rd, anim, ci)) { continue; }
                            let c = beast_frame(k.key, rd, anim, ci);
                            if let Some((x0, y0, x1, y1)) = c.bounds() { area += ((x1 - x0 + 3) * (y1 - y0 + 3)) as i64; }
                        }
                    }
                }
                total += area;
                eprintln!("{:16} {:4} Bilder {:8} px  {:?}", k.key, seen.len(), area, t.elapsed());
            }
            for nm in chars::PRESET_NAMES {
                let (l, s) = chars::preset(nm);
                let role = chars::preset_role(nm);
                let mut area = 0i64;
                let mut cnt = 0;
                for d in chars::DIRS {
                    for (anim, n) in chars::ANIMS {
                        let wanted = chars::wants_anim(role, anim);
                        if !wanted || (d != "down" && anim == "dead") { continue; }
                        for i in 0..n {
                            let c = chars::frame(&l, d, anim, i, s);
                            if let Some((x0, y0, x1, y1)) = c.bounds() { area += ((x1 - x0 + 3) * (y1 - y0 + 3)) as i64; cnt += 1; }
                        }
                    }
                }
                total += area;
                eprintln!("{:16} {:4} Bilder {:8} px", nm, cnt, area);
            }
            eprintln!("gesamt {} px = {:.2} Seiten", total, total as f64 / (2048.0 * 2048.0));
        }
        "ships" => {
            use sw_art::ships::*;
            let styles: Vec<&str> = std::env::args().nth(3).map(|a| a.split(',').map(|s| Box::leak(s.to_string().into_boxed_str()) as &str).collect()).unwrap_or_else(|| vec!["player", "fire", "ice", "wind", "earth"]);
            let mut bg = Canvas::new(2600, 520 * styles.len() as i32);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x1E5A7A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let v = ((x / 7 + y / 5) % 9 == 0) as usize + 2; let i = bg.idx(x, y); bg.col[i] = water[v]; } }
            let t = std::time::Instant::now();
            for (ri, st0) in styles.iter().enumerate() {
                // "player7" = eigenes Schiff mit allen Ausbauten auf Stufe 7
                let (st, u) = match st0.strip_prefix("player") {
                    Some(n) if !n.is_empty() => {
                        let n: u8 = n.parse().unwrap_or(0);
                        ("player", Upg { speed: n, def: n, atk: n })
                    }
                    _ => (*st0, Upg::default()),
                };
                let (w, h, foot) = ship_size(st);
                let mut x = 20;
                for k in [0usize, 2, 4, 6, 8, 3] {
                    let c = ship_frame(st, k, u);
                    if let Some((x0, _, x1, _)) = c.bounds() {
                        bg.place(&c, x - x0 + c.w / 2, ri as i32 * 520 + 480, c.w / 2, h - foot);
                        x += x1 - x0 + 14;
                    }
                    let _ = w;
                }
            }
            eprintln!("Schiffe: {:?}", t.elapsed());
            save_lit(&bg, &format!("{out}/ships.png"), 1);
        }
        "bridge" => {
            // hohe Steinbrücke der Glutwacht über dunklem Wasser
            let t = std::time::Instant::now();
            let g = sw_art::structures::hub_bridge(768.0, 150.0, 36.0);
            eprintln!("Brücke: {:?}, {}×{}", t.elapsed(), g.c.w, g.c.h);
            let mut bg = Canvas::new(g.c.w + 40, g.c.h + 80);
            let water = sw_art::color::hex(0x10222A);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water; } }
            let (bw, bh) = (bg.w, bg.h);
            bg.place(&g.c, bw / 2, bh - 40, g.ax, g.ay);
            save_lit(&bg, &format!("{out}/bridge.png"), 1);
        }
        "sin" => {
            let g = sw_art::structures::sin_statue();
            let mut bg = Canvas::new(200, 160);
            let floor = sw_art::color::hex(0x3A3440);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = floor; } }
            bg.place(&g.c, 100, 140, g.ax, g.ay);
            save_lit(&bg, &format!("{out}/sin.png"), 3);
        }
        "seagate" => {
            // Seetor vor einer 384 px hohen Mauerfront, darunter Wasser
            let g = sw_art::structures::sea_gate();
            let mut bg = Canvas::new(700, 560);
            let (wall, water) = (sw_art::color::hex(0x2A2630), sw_art::color::hex(0x10222A));
            for y in 0..bg.h {
                for x in 0..bg.w {
                    let i = bg.idx(x, y);
                    let in_gap = (x - 350).abs() < 146;
                    bg.col[i] = if y > 500 || (in_gap && y > 116) { water } else if y > 116 { wall } else { sw_art::color::hex(0x3A3440) };
                }
            }
            bg.place(&g.c, 350, 500, g.ax, g.ay);
            save_lit(&bg, &format!("{out}/seagate.png"), 1);
        }
        "cliffs" => {
            // Kanten zwischen zwei Ebenen in mehreren Gebieten (Natur) und die Festungsmauer
            let list = [(Biome::Coast, Mat::Grass), (Biome::Fire, Mat::Ash), (Biome::Frost, Mat::Snow), (Biome::Wind, Mat::Grass), (Biome::Hub, Mat::Cobble)];
            let (cw, chh) = (256, 512);
            let mut bg = Canvas::new(cw * list.len() as i32, chh);
            let t = std::time::Instant::now();
            for (k, (b, m)) in list.iter().enumerate() {
                let c = bake_chunk(&Steps(*b, *m), &mut mats, &en, 0, 0, cw);
                let c2 = bake_chunk(&Steps(*b, *m), &mut mats, &en, 0, cw, cw);
                bg.place(&c, k as i32 * cw, 0, 0, 0);
                bg.place(&c2, k as i32 * cw, cw, 0, 0);
            }
            eprintln!("Kanten: {:?}", t.elapsed());
            save_lit(&bg, &format!("{out}/cliffs.png"), 1);
        }
        "webs" => {
            // Netze der Meeresspinne: Klumpen, fliegendes Netz, am Boden klebend (zwei Abwandlungen)
            use sw_art::structures::*;
            let parts = [web_ball(), web_net(), web_ground(0), web_ground(1)];
            let w: i32 = parts.iter().map(|c| c.w + 8).sum();
            let mut bg = Canvas::new(w, 64);
            let ground = sw_art::color::hex(0x3A3428);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = ground; } }
            let mut x = 4;
            for c in parts.iter() {
                bg.place(c, x + c.w / 2, 32, c.w / 2, c.h / 2);
                x += c.w + 8;
            }
            save_lit(&bg, &format!("{out}/webs.png"), 4);
        }
        "playerfit" => {
            // passt der Spieler-Bogen (alle Richtungen und Animationen, Pixelstil) in den Spielerstreifen (2040 × 208)?
            use sw_art::chars::*;
            let l = player_look(&[0, 0, 0, 0, 0, 0, 0, 0, 0], "cutlass");
            let mut a = sw_art::atlas::Atlas::new();
            a.lim = 2040;
            a.style = true;
            let t = std::time::Instant::now();
            let mut atk = vec![];
            for dir in DIRS {
                for (anim, n) in ANIMS {
                    if dir != "down" && anim == "dead" {
                        continue;
                    }
                    for i in 0..n {
                        let c = frame(&l, dir, anim, i, 1.0);
                        if anim == "atk" || (anim == "idle" && i == 0) {
                            atk.push(c.clone());
                        }
                        let ay = c.h - 4;
                        a.add_trim(&format!("{dir}:{anim}:{i}"), &c, c.w / 2, ay);
                    }
                }
            }
            eprintln!("Spieler-Bogen: belegt {:.0} px von 208, {} Seiten ({:?})", a.used() * 2048.0, a.pages.len(), t.elapsed());
            if !atk.is_empty() {
                let (w, h) = (atk[0].w, atk[0].h);
                let mut bg = Canvas::new(w * atk.len() as i32, h);
                for (k, c) in atk.iter().enumerate() {
                    bg.place(c, k as i32 * w + w / 2, h - 4, c.w / 2, c.h - 4);
                }
                save_lit(&bg, &format!("{out}/player_attack.png"), 3);
            }
        }
        "shipfit" => {
            // passt das eigene Schiff (9 Kurse, Pixelstil +2 px) in den Schiffsstreifen (2040 × 300)?
            use sw_art::ships::*;
            for n in [0u8, 10, 20] {
                let u = Upg { speed: n, def: n, atk: n };
                let (_, h, foot) = ship_size("player");
                let mut a = sw_art::atlas::Atlas::new();
                a.lim = 2040;
                a.style = true;
                let t = std::time::Instant::now();
                for k in 0..=8 {
                    let c = ship_frame("player", k, u);
                    a.add_trim(&format!("s{k}"), &c, c.w / 2, h - foot);
                }
                eprintln!("Stufe {n}: belegt {:.0} px von 300 ({:?})", a.used() * 2048.0, t.elapsed());
            }
        }
        "title" => {
            let t = std::time::Instant::now();
            let c = sw_art::ships::title_ship(3.2, 760, 700, 150);
            eprintln!("Titelschiff: {:?}", t.elapsed());
            let mut bg = Canvas::new(800, 720);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x1E3A4A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water[2]; } }
            bg.place(&c, 400, 640, c.w / 2, c.h - 150);
            save_lit(&bg, &format!("{out}/title.png"), 1);
        }
        "throne" => {
            let t = std::time::Instant::now();
            let th = sw_art::throne::throne();
            let cr = sw_art::throne::crown();
            let p0 = sw_art::throne::pillar(0);
            let p1 = sw_art::throne::pillar(1);
            eprintln!("Thron: {:?}", t.elapsed());
            let mut bg = Canvas::new(1280, 720);
            let water = sw_art::color::ramp_n(sw_art::color::hex(0x1E3A4A), 6, 1.0);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = water[2]; } }
            bg.place(&p0, 200, 600, p0.w / 2, p0.h - 4);
            bg.place(&p1, 1080, 640, p1.w / 2, p1.h - 4);
            bg.place(&th, 640, 700, th.w / 2, th.h - 6);
            bg.place(&cr, 640, 360, cr.w / 2, cr.h);
            save_lit(&bg, &format!("{out}/throne.png"), 1);
        }
        "dfont" => {
            // Zierschrift: alle Zeichen in zwei Größen, gold eingefärbt auf dunklem Grund
            let mut bg = Canvas::new(1280, 360);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = [14, 18, 24, 255]; } }
            for (row, (k, text)) in [(2.0f32, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"), (2.0, "ÄÖÜ 0123456789 .,·:-'!?()"), (3.4, "THRONE OF THE DROWNED"), (2.0, "GLUTWACHT · HAFEN RABENWACHT")].iter().enumerate() {
                let mut x = 20;
                let y = 30 + row as i32 * 80;
                for ch in text.chars() {
                    if ch == ' ' { x += (5.0 * k) as i32; continue; }
                    if let Some((g, adv, top)) = sw_art::font::display_glyph(ch, *k) {
                        let mut gc = g.clone();
                        for yy in 0..gc.h { for xx in 0..gc.w { let i = gc.idx(xx, yy); if gc.col[i][3] > 0 { let l = gc.col[i][0] as f32 / 255.0; gc.col[i] = [(242.0 * l) as u8, (196.0 * l) as u8, (110.0 * l) as u8, 255]; } } }
                        bg.blit(&gc, x - (2.0 * k).ceil() as i32 - 2, y - top, false);
                        x += adv;
                    }
                }
            }
            let (w, h) = (bg.w as u32, bg.h as u32);
            png::save(&format!("{out}/dfont.png"), w, h, &bg.col.iter().flat_map(|c| c.iter().copied()).collect::<Vec<u8>>());
        }
        "heads" => {
            use sw_art::buildings::*;
            let mut bg = bake_chunk(&Flat(Biome::Fire, Mat::Ash), &mut mats, &en, 0, 0, 1280).crop(0, 0, 640, 220);
            let mut x = 70;
            for el in ["fire", "ice", "wind", "earth"] {
                let f = figurehead(el);
                bg.place(&f.c, x, 200, f.ax, f.ay);
                x += 110;
            }
            let f = figurehead_slot();
            bg.place(&f.c, x, 200, f.ax, f.ay);
            save_lit(&bg, &format!("{out}/heads.png"), 2);
        }
        "wrecktown" => {
            // Wrackstadt des Prologs (29.11.)
            use sw_art::wrecktown::*;
            let mut bg = bake_chunk(&Flat(Biome::Coast, Mat::Mud), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 720);
            let items = vec![
                (wreck_tavern(), 220, 300),
                (boat_house(0), 500, 260),
                (boat_house(1), 680, 260),
                (stern_house(0), 850, 280),
                (stern_house(1), 1000, 280),
                (bell_mast(), 1150, 300),
                (wreck_wall(0), 120, 470),
                (wreck_wall(1), 210, 470),
                (mast_post(), 290, 480),
                (mast_gallows(0), 380, 500),
                (mast_gallows(1), 470, 500),
                (belly_rib(), 540, 470),
                (porthole(), 590, 470),
                (ghost_ship(), 900, 700),
                (ferry_raft().swap_remove(2), 1150, 620),
                (lighthouse_tavern(), 420, 700),
                (foot_bridge(80.0, 16.0, 26.0), 640, 690),
                (foot_bridge_ns(80.0, 16.0, 26.0), 1180, 420),
            ];
            for (pa, x, y) in &items {
                bg.place(&pa.c, *x, *y, pa.ax, pa.ay);
            }
            save_lit(&bg, &format!("{out}/wrecktown.png"), 1);
        }
        "alegre" => {
            // Startgebiet nach der Karte des Nutzers (30.11.): Mauerecke, Tor, Bögen, Türme, Hütten
            use sw_art::alegre::*;
            // HD: Bilder mit 2 Texeln je Weltpixel, Hintergrund und Lagen doppelt
            let bg0 = bake_chunk(&Flat(Biome::Coast, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 720);
            let mut bg = Canvas::new(2560, 1440);
            for y in 0..1440 {
                for x in 0..2560 {
                    let (i, j) = (bg0.idx(x / 2, y / 2), bg.idx(x, y));
                    bg.col[j] = bg0.col[i];
                }
            }
            let t = std::time::Instant::now();
            let put = |bg: &mut Canvas, pa: &sw_art::props::PropArt, x: i32, y: i32| bg.place(&pa.c, x * pa.k, y * pa.k, pa.ax, pa.ay);
            // Mauerecke: West–Ost, schräg „\“ nach Südosten, Nord–Süd; links schräg „/“
            let (wh, ws) = (town_wall(0), [town_wall(1), town_wall(2), town_wall(3)]);
            let d = (WALL_LEN_S * std::f32::consts::FRAC_1_SQRT_2) as i32;
            for k in 0..4 {
                put(&mut bg, &ws[2], 120 - d / 2 - k * d, 190 + d / 2 + k * d + 10);
            }
            for k in 0..3 {
                put(&mut bg, &wh, 152 + k * 64, 200);
            }
            let (x0, y0) = (120 + 3 * 64, 190);
            for k in 0..4 {
                put(&mut bg, &ws[0], x0 + d / 2 + k * d, y0 + d / 2 + k * d + 10);
            }
            let (x1, y1) = (x0 + 4 * d, y0 + 4 * d);
            for k in 0..4 {
                put(&mut bg, &ws[1], x1, y1 + 16 + k * 32 + 10);
            }
            let dp = deck_plank();
            for k in 0..8 {
                let s = k as f32 * DECK_STEP * std::f32::consts::FRAC_1_SQRT_2;
                put(&mut bg, &dp, 120 + s as i32, 700 - s as i32);
            }
            put(&mut bg, &deck_round(), 980, 560);
            for (pa, x, y) in [
                (town_gate(), 660, 250),
                (river_arch(0), 880, 230),
                (river_arch(1), 1050, 250),
                (lighthouse_rw(), 1200, 380),
                (lighthouse_dark(), 1200, 700),
                (cottage(0), 120, 470),
                (cottage(1), 260, 470),
                (cottage(2), 390, 470),
                (cottage(3), 520, 470),
                (sailboat(0), 640, 470),
                (sailboat(1), 760, 470),
                (deck_post(), 840, 470),
            ] {
                put(&mut bg, &pa, x, y);
            }
            eprintln!("alegre in {:.2} s", t.elapsed().as_secs_f32());
            save_lit(&bg, &format!("{out}/alegre.png"), 1);
        }
        "clip" => {
            // Prüft alle HD-Bilder des Startgebiets: berührt Deckendes den Bildrand, ist etwas abgeschnitten
            use std::sync::atomic::Ordering::Relaxed;
            fn edges(c: &Canvas) -> String {
                let mut s = String::new();
                let any = |f: &dyn Fn(i32) -> (i32, i32), n: i32| (0..n).any(|i| { let (x, y) = f(i); c.a(x, y) != 0 });
                if any(&|x| (x, 0), c.w) { s.push_str("oben "); }
                if any(&|y| (0, y), c.h) { s.push_str("links "); }
                if any(&|y| (c.w - 1, y), c.h) { s.push_str("rechts "); }
                if any(&|x| (x, c.h - 1), c.w) { s.push_str("unten "); }
                s
            }
            let mut all: Vec<sw_art::props::PropArt> = vec![];
            all.extend(sw_art::dorf::all());
            all.extend(sw_art::wald::all());
            {
                use sw_art::alegre as al;
                for k in 0..4 {
                    all.push(al::town_wall(k));
                    all.push(al::cottage(k));
                }
                all.extend([al::town_gate(), al::river_arch(0), al::river_arch(1), al::lighthouse_rw(), al::lighthouse_dark(), al::sailboat(0), al::sailboat(1), al::deck_plank(), al::deck_round(), al::deck_post()]);
            }
            {
                use sw_art::wrecktown as wt;
                wt::HD.store(true, Relaxed);
                all.extend([wt::wreck_tavern(), wt::bell_mast(), wt::mast_post(), wt::belly_rib(), wt::porthole(), wt::ghost_ship(), wt::lighthouse_tavern(), wt::foot_bridge(80.0, 16.0, 26.0), wt::foot_bridge_ns(80.0, 16.0, 26.0)]);
                for i in 0..2 {
                    all.extend([wt::boat_house(i), wt::stern_house(i), wt::wreck_wall(i), wt::mast_gallows(i)]);
                }
                all.extend(wt::ferry_raft());
                wt::HD.store(false, Relaxed);
            }
            {
                use sw_art::structures as stc;
                stc::HD.store(true, Relaxed);
                all.extend([stc::tavern_counter(), stc::tavern_shelf(0), stc::tavern_shelf(1), stc::tavern_stool(), stc::tavern_chair(0), stc::tavern_chair(1), stc::tavern_chair(2), stc::tavern_round_table(0), stc::tavern_round_table(1), stc::tavern_hearth(), stc::tavern_kegs(), stc::tavern_chandelier(), stc::tavern_notice(), stc::tavern_rug(), stc::tavern_post()]);
                for i in 0..2 {
                    all.push(stc::spider_web(i));
                    all.push(stc::cocoon(i));
                }
                stc::HD.store(false, Relaxed);
            }
            let tiled = |n: &str| n.starts_with("townWall") || n.starts_with("deck");
            let mut bad = 0;
            for pa in &all {
                let e = edges(&pa.c);
                // gereihte Stücke stoßen absichtlich an
                if !e.is_empty() && !tiled(&pa.name) {
                    println!("CLIP {} {}x{}: {}", pa.name, pa.c.w, pa.c.h, e);
                    bad += 1;
                }
                for (i, f) in pa.frames.iter().enumerate() {
                    let e = edges(f);
                    if !e.is_empty() && pa.k > 1 {
                        println!("CLIP {}:f{} {}x{}: {}", pa.name, i, f.w, f.h, e);
                        bad += 1;
                    }
                }
            }
            let mut nfr = 0;
            let tf = std::time::Instant::now();
            for name in ["drownA", "drownB", "drownC", "drownD", "drownKeeper", "ferryman", "skeleton", "skelCaptain", "weaver", "drowned"] {
                let (l, s) = sw_art::chars::preset(name);
                let role = sw_art::chars::preset_role(name);
                for dir in sw_art::chars::DIRS {
                    for (anim, n) in sw_art::chars::ANIMS {
                        // nur Bilder, die das Spiel für diese Figur auch baut
                        if !sw_art::chars::wants_anim(role, anim) || (dir != "down" && anim == "dead") {
                            continue;
                        }
                        for i in 0..n {
                            let (c, _, _) = sw_art::figur::frame_hd(&l, dir, anim, i, s);
                            nfr += 1;
                            let e = edges(&c);
                            if !e.is_empty() {
                                println!("CLIP Figur {name} {dir} {anim} {i}: {e}");
                                bad += 1;
                            }
                        }
                    }
                }
            }
            for dir in sw_art::chars::DIRS {
                for (anim, n) in [("idle", 4usize), ("walk", 6), ("atk", 5), ("hurt", 1), ("dead", 1), ("cast", 3)] {
                    for i in 0..n {
                        let c = sw_art::beasts::beast_frame("seaSpider", dir, anim, i);
                        nfr += 1;
                        let e = edges(&c);
                        if !e.is_empty() {
                            println!("CLIP Spinne {dir} {anim} {i}: {e}");
                            bad += 1;
                        }
                    }
                }
            }
            println!("CLIP geprüft: {} Requisiten, {} Figurenbilder ({:.2} s), {} abgeschnitten", all.len(), nfr, tf.elapsed().as_secs_f32(), bad);
        }
        "spinne" => {
            // Riesenspinne des Schlunds, Redesign (2.12.)
            let mut bg = Canvas::new(1500, 700);
            for i in 0..bg.col.len() {
                bg.col[i] = [40, 44, 40, 255];
            }
            let t = std::time::Instant::now();
            let frames = [("down", "idle", 0usize), ("side", "walk", 1), ("up", "walk", 3), ("down", "atk", 1), ("side", "atk", 3), ("down", "dead", 0), ("down", "cast", 1)];
            for (k, (dir, anim, f)) in frames.iter().enumerate() {
                let c = sw_art::beasts::beast_frame("seaSpider", dir, anim, *f);
                let (x, y) = (20 + (k as i32 % 4) * 370, 20 + (k as i32 / 4) * 340);
                bg.place(&c, x, y, 0, 0);
            }
            eprintln!("spinne: {} Bilder in {:.2} s", frames.len(), t.elapsed().as_secs_f32());
            save_lit(&bg, &format!("{out}/spinne.png"), 1);
        }
        "fig" => {
            // Figuren des Startgebiets mit doppelter Größe neu gemalt (Comic/Tusche, 2.12.)
            let mut bg = Canvas::new(1500, 420);
            for i in 0..bg.col.len() {
                bg.col[i] = [46, 52, 40, 255];
            }
            let mut x = 20;
            for name in ["drownA", "drownB", "drownKeeper", "ferryman", "skeleton", "skelCaptain", "weaver", "drowned"] {
                let (l, s) = sw_art::chars::preset(name);
                for (k, (dir, anim, f)) in [("down", "idle", 0usize), ("side", "walk", 2), ("up", "walk", 1), ("side", "atk", 2)].iter().enumerate() {
                    let (c, ax, ay) = sw_art::figur::frame_hd(&l, dir, anim, *f, s);
                    bg.place(&c, x + 60, 30 + k as i32 * 150 + ay, ax, ay);
                }
                x += 180;
            }
            save_lit(&bg, &format!("{out}/fig.png"), 1);
        }
        "dorf" => {
            // HD-Comic-Requisiten von Stillwasser (2.12.)
            let bg0 = bake_chunk(&Flat(Biome::Coast, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 800);
            let mut bg = Canvas::new(2560, 1000);
            for y in 0..1000 {
                for x in 0..2560 {
                    let (i, j) = (bg0.idx(x / 2, y / 2), bg.idx(x, y));
                    bg.col[j] = bg0.col[i];
                }
            }
            let t = std::time::Instant::now();
            let all = sw_art::dorf::all();
            eprintln!("dorf: {} Requisiten in {:.2} s", all.len(), t.elapsed().as_secs_f32());
            let (mut x, mut y, mut row_h) = (20, 20, 0);
            for pa in &all {
                if x + pa.c.w > 2540 {
                    x = 20;
                    y += row_h + 10;
                    row_h = 0;
                }
                bg.place(&pa.c, x + pa.ax, y + pa.ay, pa.ax, pa.ay);
                x += pa.c.w + 6;
                row_h = row_h.max(pa.c.h);
            }
            save_lit(&bg, &format!("{out}/dorf.png"), 1);
        }
        "wald" => {
            // Waldstil nach dem Video des Nutzers (1.12.)
            // HD: Bilder liegen mit 2 Texeln je Weltpixel vor, der Hintergrund wird passend vergrößert
            let bg0 = bake_chunk(&Flat(Biome::Coast, Mat::Grass), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 800);
            let mut bg = Canvas::new(2560, 1600);
            for y in 0..1600 {
                for x in 0..2560 {
                    let i = bg0.idx(x / 2, y / 2);
                    let j = bg.idx(x, y);
                    bg.col[j] = bg0.col[i];
                }
            }
            let t = std::time::Instant::now();
            let all = sw_art::wald::all();
            eprintln!("wald: {} Requisiten in {:.2} s", all.len(), t.elapsed().as_secs_f32());
            let (mut x, mut y, mut row_h) = (20, 20, 0);
            for pa in &all {
                if x + pa.c.w > 2540 {
                    x = 20;
                    y += row_h + 10;
                    row_h = 0;
                }
                bg.place(&pa.c, x + pa.ax, y + pa.ay, pa.ax, pa.ay);
                x += pa.c.w + 6;
                row_h = row_h.max(pa.c.h);
            }
            save_lit(&bg, &format!("{out}/wald.png"), 1);
        }
        "fort" => {
            use sw_art::structures::*;
            let mut bg = bake_chunk(&Flat(Biome::Fire, Mat::Cobble), &mut mats, &en, 0, 0, 1280).crop(0, 0, 1280, 720);
            let t = std::time::Instant::now();
            let items = vec![
                (keep(), 170, 330),
                (tower("fortTower", 30.0, 130.0), 400, 330),
                (tower("gateTower", 20.0, 104.0), 500, 330),
                (wall_h(0), 640, 330),
                (wall_h(1), 790, 330),
                (wall_v(), 900, 330),
                (brazier(), 1000, 330),
                (brazier(), 1100, 330),
                (sword_grave(0), 1150, 330),
                (candles(0), 1200, 330),
                (hooded_statue(), 1240, 330),
                (banner_pole(), 60, 700),
                (berth(), 110, 700),
                (wreck("fire"), 250, 700),
                (wreck("earth"), 450, 700),
                (sea_stack(0, false), 580, 700),
                (iceberg(1), 680, 700),
                (lava_spire(2), 760, 700),
                (burning_wreck(0), 900, 700),
                (coral_spire(1), 1030, 700),
                (kelp_tall(2), 1090, 700),
                (buoy(), 1130, 700),
                (sunk_mast(0), 1200, 700),
                (ice_floe(1), 1240, 610),
                (sea_rocks(0), 1240, 680),
            ];
            eprintln!("Bauwerke: {:?}", t.elapsed());
            for (pa, x, y) in items {
                bg.place(&pa.c, x, y, pa.ax, pa.ay);
            }
            save_lit(&bg, &format!("{out}/fort.png"), 1);
        }
        "spider" => {
            // Riesige Meeresspinne: vorn, Seite, Lauf, Angriff und die drei Kletterbilder
            use sw_art::beasts::*;
            let kd = kind("seaSpider");
            let list: Vec<(&str, &str, usize)> = vec![("down", "idle", 0), ("side", "walk", 2), ("up", "idle", 0), ("down", "atk", 1), ("down", "cast", 0), ("down", "cast", 1), ("down", "cast", 2)];
            let mut bg = Canvas::new(2600, 440);
            for y in 0..bg.h { for x in 0..bg.w { let i = bg.idx(x, y); bg.col[i] = [58, 66, 64, 255]; } }
            let mut x = 10;
            for (d, a, f) in list {
                let c = beast_frame("seaSpider", d, a, f);
                if let Some((x0, _, x1, _)) = c.bounds() {
                    bg.place(&c, x - x0 + c.w / 2 - c.w / 2, 430, 0, c.h - kd.foot);
                    x += x1 - x0 + 14;
                }
            }
            save_lit(&bg, &format!("{out}/spider.png"), 1);
        }
        "monsters" => {
            // alle Wesen: je Zeile vorn/Seite/hinten stehend, Lauf, Angriff, Treffer, Tod
            use sw_art::beasts::*;
            let which: Vec<&str> = std::env::args().nth(3).map(|a| a.split(',').map(|s| Box::leak(s.to_string().into_boxed_str()) as &str).collect()).unwrap_or_else(|| KINDS.iter().map(|k| k.key).collect());
            let rows = which.len() as i32;
            let mut maxh = 0;
            for k in &which { maxh = maxh.max(kind(k).h); }
            let rh = maxh + 6;
            let mut bg = bake_chunk(&Flat(Biome::Coast, Mat::Sand), &mut mats, &en, 0, 0, 1280);
            let mut big = Canvas::new(1280, (rows * rh).max(64));
            for y in 0..big.h { for x in 0..big.w { let i = bg.idx(x % bg.w, y % bg.h); let j = big.idx(x, y); big.col[j] = bg.col[i]; } }
            bg = big;
            for (ri, key) in which.iter().enumerate() {
                let kd = kind(key);
                let y = ri as i32 * rh + rh - 4;
                let mut x = 10;
                let list: Vec<(&str, &str, usize)> = vec![("down", "idle", 0), ("side", "idle", 1), ("up", "idle", 2), ("side", "walk", 0), ("side", "walk", 2), ("down", "walk", 3), ("side", "atk", 1), ("side", "atk", 3), ("down", "atk", 1), ("down", "atk", 3), ("down", "hurt", 0), ("down", "dead", 0), ("down", "shoot", 1), ("down", "cast", 0), ("down", "cast", 1)];
                for (d, a, f) in list {
                    let c = beast_frame(key, d, a, f);
                    if let Some((x0, _, x1, _)) = c.bounds() {
                        let w = x1 - x0 + 1;
                        bg.place(&c, x - x0 + c.w / 2 - c.w / 2, y, 0, c.h - kd.foot);
                        x += w + 6;
                    }
                    if x > 1240 { break; }
                }
            }
            let t = std::time::Instant::now();
            for k in KINDS.iter() { let _ = beast_frame(k.key, "down", "idle", 0); }
            eprintln!("alle Wesen einmal: {:?}", t.elapsed());
            save_lit(&bg, &format!("{out}/monsters.png"), 1);
        }
        _ => {}
    }
}
