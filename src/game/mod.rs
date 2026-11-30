//! Die Spielszene: Spieler, Gegner, Bosse, NPCs, Segeln, Säbelfeuer, Tod und Perlen, Speichern.

pub mod actors;
pub mod boss;
pub mod coffin;
pub mod critters;
pub mod crew;
pub mod data;
pub mod endboss;
pub mod dialog;
pub mod draw;
pub mod env;
pub mod fx;
pub mod input;
pub mod seaboss;
pub mod seamon;
pub mod ship;
pub mod summon;
pub mod hostile;
pub mod prolog;
mod crossing;
pub mod look;
pub mod feel;
pub mod sealife;
pub mod gallows;
pub mod hub;
pub mod surf;
pub mod tide;
pub mod ferry;

pub use crate::art::{anim_index, Art, CharSheet};
pub use crate::gfx::{flags, modes, Frame, LightDef, SprOpt};
pub use crate::world::view::WorldView;
pub use crate::world::{NpcDef, Spawn, World, Zone, TS, ZONES};
pub use sw_art::terrain::Mat;

use crate::ui::hud::Ui;
use actors::*;
use boss::*;
use critters::Critter;
use crew::CrewGuns;
use data::*;
use dialog::*;
use endboss::*;
use env::Env;
use fx::*;
use input::{Act, Input};
use seaboss::*;
use seamon::*;
use ship::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hover {
    None,
    T(Target),
    Npc(usize),
    Item(usize),
    Ship,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    Fire(usize),
    Npc(usize),
    Item(usize),
    Chest(usize),
    Gate(usize),
    Slot(usize),
    Board(usize),
    Call(usize),
    /// beim ersten Mal: das Flaschenschiff vom Steg ins Meer werfen
    Bottle(usize),
    /// noch kein Schiff (Flaschenschiff fehlt)
    NoShip,
    /// Sündenstatue der Glutwacht: Frieden mit feindlichen Siedlungen erkaufen
    Sin,
    Stain,
    /// Laden betreten / verlassen
    Enter(usize),
    Leave(usize),
    /// Prolog: nach dem Sieg über die Spinne in den Sarg am Wasserfall steigen (vorher nur ansehen)
    Coffin,
    CoffinEmpty,
    /// Prolog-Fundstelle (Wasserfass, Erinnerung, Kokon)
    Lore(usize),
    /// Prolog-Ablauf: 0 Lenes Tuch aufheben, 1 am Rastfeuer des Galgenwegs rasten
    Quest(u8),
}

#[derive(Clone)]
pub struct Focus {
    pub x: f32,
    pub y: f32,
    pub h: f32,
    pub label: String,
    pub act: Use,
    pub prop: Option<usize>,
}

pub enum Timed {
    Banner(String, String),
    /// leiser Gedanke (`Ui::whisper`), z. B. die Überlieferung eines eben gefundenen Gegenstands
    Whisper(String),
    Whirl,
}

/// Beschriftung für die nächste Fahrt
pub fn ng_label(n: i32) -> String {
    if n <= 1 {
        "Neue Fahrt beginnen (NG+)".into()
    } else {
        format!("Neue Fahrt beginnen (NG+{n})")
    }
}

#[derive(Clone, Copy)]
pub enum Cut {
    Travel { t: f32, fire: usize, moved: bool },
    Whirl { t: f32, moved: bool },
    /// durch eine Ladentür gehen (abblenden, versetzen, aufblenden)
    Door { t: f32, door: usize, enter: bool, moved: bool },
    /// allererster Start: der Ertrunkene schiebt den Sargdeckel weg und steigt heraus
    Wake { t: f32 },
    /// Prolog-Anfang: man liegt zwischen den Wracks und kommt zu sich
    Washed { t: f32 },
    /// Prolog-Ende am Sarg beim Wasserfall (`coffin.rs`): nach dem Sieg steigt man hinein, nach
    /// der Niederlage legt die Spinne den eingesponnenen Leichnam hinein; dann ziehen zwei Arme aus
    /// der Tiefe den Sarg hinab. (x0, y0) Spieler bzw. Leichnam, (sx, sy) Spinne, a/c Wegzeiten.
    Coffin { t: f32, defeat: bool, x0: f32, y0: f32, sx: f32, sy: f32, a: f32, c: f32 },
    /// das Schiff am Steg rufen (`summon.rs`): Blasen, es steigt aus der Tiefe, Wasser läuft ab,
    /// dann an Bord; `first` = beim ersten Mal wird vorher das Flaschenschiff ins Meer geworfen
    Summon { t: f32, di: usize, first: bool },
    /// Prolog: von den Ertrunkenen erschlagen und am Galgen `pi` aufgehängt, die Nacht sinkt herab,
    /// die Spinne holt den Leichnam (`gallows.rs`); (x0, y0) = Todesort
    Gallows { t: f32, pi: usize, x0: f32, y0: f32 },
    /// Sieg über Malakor: die Letzte Flut (`tide.rs`) – Ketten reißen, die Spinne hängt den Mond
    /// zurück an den Himmel, das Meer kehrt zurück, die Ertrunkenen ziehen heim
    Tide { t: f32 },
    /// nach dem Prolog: der Sarg treibt mit anderen Särgen durch die Regennacht zur Galgenfeste,
    /// Skelette werfen ihn auf den Sarghaufen (`ferry.rs`), dann folgt das Erwachen
    Ferry { t: f32 },
    /// Festungs-Finale nach dem Erwachen: Kielholer im Blitz, die Skelette am Kai erwachen
    Finale { t: f32 },
    /// Überfahrt mit dem Fährmann zwischen Galgeninsel und Spinneninsel
    Crossing { t: f32, to_si: bool },
}

/// Zeitplan des Erwachens (s): Dunkel mit Klopfen, Aufblenden, Deckel ruckelt, rutscht weg,
/// der Ertrunkene richtet sich auf, steigt heraus.
pub const WAKE_FADE: f32 = 2.2;
pub const WAKE_JOLT: f32 = 3.2;
pub const WAKE_SLIDE: f32 = 4.6;
pub const WAKE_RISE: f32 = 5.6;
pub const WAKE_HOP: f32 = 7.0;
pub const WAKE_END: f32 = 8.3;
/// so weit vor dem Sarg (px) landet man nach dem Herausklettern: vor dem Sarghaufen
pub const WAKE_FRONT: f32 = 58.0;

pub struct Options {
    pub dark: bool,
    pub fx_high: bool,
    pub exposure: f32,
    pub volume: f32,
    pub shake: bool,
    pub touch: u8,
    /// FullHD: doppelte interne Auflösung, weiche Schattierung
    pub hd: bool,
    /// Kamera nah: Zoomstufe 1,22 statt 1
    pub near: bool,
}

pub struct Game {
    pub world: World,
    pub view: WorldView,
    pub save: Save,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub edefs: Vec<EnemyDef>,
    pub bosses: Vec<Boss>,
    pub boss: Option<usize>,
    /// während `update_boss` steht im Feld ein Platzhalter: Schlüssel des echten Bosses und ob er kämpft
    pub boss_busy: Option<(&'static str, bool)>,
    pub boss_ghost: f32,
    pub shots: Vec<Shot>,
    pub npcs: Vec<Npc>,
    pub walkers: Vec<Walker>,
    pub items: Vec<GroundItem>,
    pub input: Input,
    pub ui: Ui,
    pub fx: Fx,
    pub lock: Option<Target>,
    pub talk_to: Option<usize>,
    pub slow_t: f32,
    /// feindliche Siedlungen haben sich geändert: Mob anlegen bzw. entfernen
    pub hostile_dirty: bool,
    /// Prolog: Bereich (0 Stillwasser, 1 Galgenweg, 2 Spinnenschlund), schon gezeigte
    /// Vorahnungen, Zeit bis zum nächsten Schritt der lauernden Spinne
    pub prolog_area: u8,
    /// Takt der Seelenfunken über den Prolog-Erinnerungen
    pub echo_t: f32,
    /// Prolog-Ablauf: Wirt Klaas fleht nach der Glocke (Verzögerung s), Sturmblitze, fällige
    /// Gegner (1 Glockenhörige, 2 Gehenkter)
    pub plea_t: Option<f32>,
    pub storm_t: f32,
    pub prolog_spawn: u8,
    /// im Prolog gestorben, aber nicht durch Spinne oder Dorf: am Rastfeuer/Tresen erwachen
    pub prolog_revive: bool,
    /// nach einem Sprung im Schwarz wieder aufblenden (Restdeckkraft)
    pub fade_in: Option<f32>,
    pub prolog_hint: u8,
    pub skitter_t: f32,
    /// Klänge mit eigener Lautstärke (Schritte der Spinne)
    pub sfx_vol: Vec<(&'static str, f32)>,
    /// Klänge an einem Ort (Lautstärke, Stereo-Panorama)
    pub sfx_pan: Vec<(&'static str, f32, f32)>,
    /// Netze der Meeresspinne am Boden (verlangsamen, zerreißen beim Hindurchrollen)
    pub webs: Vec<boss::WebPatch>,
    /// Spieler eingesponnen (Volltreffer eines Netzes): so lange festgehalten (s)
    pub web_t: f32,
    /// Spieler steht in einem Netz (wird jedes Bild neu gesetzt)
    pub web_slow: f32,
    pub sailing: bool,
    pub flash_light: Option<(f32, f32, f32)>,
    /// Testansicht (`&fxzoo`): alle PixelFX-Effekte im Raster um den Spieler, Zeit bis zur nächsten Runde
    pub fx_zoo: Option<f32>,
    pub ship: Ship,
    pub ghosts: Vec<GhostShip>,
    pub sharks: Vec<Shark>,
    /// Seeungeheuer im weiten Ozean
    pub seamons: Vec<SeaMon>,
    /// angesagte Tentakelschläge (x, y, Restzeit, Schaden)
    pub sea_slams: Vec<(f32, f32, f32, f32)>,
    pub kraken: Kraken,
    pub sea_bosses: Vec<SeaBoss>,
    pub sea_boss: Option<usize>,
    pub crew_guns: CrewGuns,
    pub end: EndBoss,
    /// Boden geändert (aufsteigende Insel): Chunks und Maske neu bauen
    pub world_dirty: bool,
    /// Seegebiet unter dem Schiff (Element), für Licht und Teilchen
    pub sea_el: Option<&'static str>,
    pub critters: Vec<Critter>,
    pub cam_f: (f32, f32),
    /// Zwischensequenz hält die Kamera auf diesen Punkt
    pub cam_hold: Option<(f32, f32)>,
    /// Tod im Prolog: die Sarg-Sequenz beginnt zu Beginn des nächsten Bilds (stirbt man durch einen
    /// Hieb der Spinne, ist sie während ihres eigenen Zugs aus der Boss-Liste genommen)
    pub coffin_due: bool,
    /// Sarg und Fackeln am Wasserfall erscheinen (Sekunden seit Beginn; negativ = Wartezeit)
    pub coffin_reveal: Option<f32>,
    /// der Geisterkapitän löst sich auf, nachdem er das Flaschenschiff übergeben hat (1 → 0)
    pub ghost_fade: f32,
    /// Testlauf (`&freeze`): Zwischensequenzen stehen still (Bildschirmfotos)
    pub freeze_cut: bool,
    pub cam: (f32, f32),
    pub shake_k: f32,
    pub flash_c: [f32; 4],
    pub shanty_t: f32,
    pub shanty_name: String,
    shanty_idx: usize,
    pub hp_ghost: f32,
    pub pearl_shown: f32,
    pub pearl_gain: i64,
    pub pearl_gain_t: f32,
    pub zone_key: Zone,
    pub zone_t: f32,
    /// wilde Insel, auf der man gerade ist, und ihr Name (Banner)
    pub wild_cur: Option<usize>,
    pub zone_name: &'static str,
    /// Seekarte: Stand der aufgedeckten Felder (bei Änderung neu zeichnen)
    pub chart_ver: u64,
    /// Schrittzähler für Fußspuren und Staub, letzte Spielerposition
    pub step_t: f32,
    pub last_pos: (f32, f32),
    pub env_cur: Env,
    /// Bildwirkungen, Wetter und Tageszeit
    pub look: look::Look,
    /// Bossauftritt: Kinobalken und Kamera nah heran (Restzeit, s)
    pub boss_intro_t: f32,
    /// Trefferstopp (s): die Welt hält für einen Wimpernschlag an
    pub hitstop: f32,
    /// Zeitlupe: Restzeit (Echtzeit, s) und Tempo
    pub slowmo: f32,
    pub slowmo_k: f32,
    /// gerichteter Kamerastoß (px), klingt federnd ab
    pub cam_kick: (f32, f32),
    /// Nachbilder der Spielfigur beim Ausweichen (Pose, Restzeit)
    pub afterimg: Vec<(Actor, f32)>,
    /// diese Rolle kann noch ein perfektes Ausweichen auslösen
    pub dodge_ok: bool,
    /// Anzeige blendet sich außerhalb von Kämpfen aus (0..1) und Zeit ohne Anlass
    pub hud_a: f32,
    pub hud_idle: f32,
    /// Bildzeit in Echtzeit (Trefferstopp und Zeitlupe verlangsamen nur das Spiel)
    pub real_dt: f32,
    /// Prolog: der tödliche Hieb kam vom Mob der Ertrunkenen (→ Galgen statt Spinne); der gerade
    /// handelnde Gegner gehört zu diesem Mob; die Galgennacht bleibt bis zum Ende des Prologs
    pub folk_kill: bool,
    pub cur_folk: bool,
    pub gallows_night: bool,
    /// Sarg-Sequenz: Aufblenden nach dem Sprung über einen langen Schleifweg (Restzeit, s)
    pub coffin_hop: f32,
    /// Glutwacht: Krakenaugen im Becken, Spinne unter der Brücke
    pub hub: hub::HubLife,
    /// Brandung: Zeit bis zum nächsten Donnern
    pub surf_snd: f32,
    pub focus: Option<Focus>,
    pub hover: Hover,
    pub stain_t: f32,
    pub death_t: Option<f32>,
    /// wartender leiser Gedanke: erscheint, sobald kein Menü und kein Dialog offen ist
    pub voice_q: Option<String>,
    last_safe: (f32, f32),
    pub cutscene: Option<Cut>,
    pub timers: Vec<(f32, Timed)>,
    pub whirlpool_open: bool,
    pub t: f32,
    save_t: f32,
    save_dirty: bool,
    pub lightning: f32,
    boarded_once: bool,
    pub refresh: Option<bool>,
    // Anfragen an die App (Audio, Speichern, Menüs)
    pub sfx_q: Vec<&'static str>,
    pub mood: &'static str,
    pub song_req: Option<(&'static str, f32)>,
    /// Geist der Weberin nach dem Sieg über die Spinne: (Ort x, y, Zeit)
    pub weaver: Option<(f32, f32, f32)>,
    pub persist_req: bool,
    pub to_title: bool,
    /// geöffneter Siedlungsladen (None = Sabeth in der Glutwacht)
    pub shop_id: Option<&'static str>,
    /// Neues Spiel+: Spiel mit dem Spielstand neu aufbauen
    pub restart: bool,
    pub open_options: bool,
    pub opt: Options,
    pub hide_hud: bool,
}

pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
    }
}

impl Game {
    pub fn new(world: World, view: WorldView, mut save: Save, art: &mut Art, frame: &mut Frame, opt: Options) -> Game {
        migrate(&mut save);
        let player = Player::new(&save);
        let dock = world.docks.iter().find(|d| d.key == save.ship_dock).or(world.docks.first()).cloned();
        let ship = match &dock {
            Some(d) => Ship::new(d.x, d.y, d.heading),
            None => Ship::new(0.0, 0.0, 0.0),
        };
        let mut g = Game {
            edefs: enemies(),
            bosses: vec![],
            boss: None,
            boss_busy: None,
            boss_ghost: 0.0,
            enemies: vec![],
            shots: vec![],
            npcs: world.npcs.iter().map(|n| Npc { a: Actor::new(n.x, n.y), def: n.clone() }).collect(),
            walkers: world
                .walkers
                .iter()
                .map(|w| {
                    let mut a = Actor::new(w.pts[0].0, w.pts[0].1);
                    a.at = rnd() * 3.0;
                    Walker { a, preset: w.preset, pts: w.pts.clone(), wp: 1 % w.pts.len(), wait: rnd() * 2.0, speed: 44.0 + rnd() * 16.0 }
                })
                .collect(),
            items: world.items.iter().filter(|i| !save.picked.contains(&i.id)).map(|i| GroundItem { id: i.id.clone(), item: i.item, x: i.x, y: i.y, t: rnd() * 5.0 }).collect(),
            input: Input::new(),
            ui: Ui::default(),
            fx: Fx::default(),
            lock: None,
            talk_to: None,
            slow_t: 0.0,
            hostile_dirty: false,
            prolog_area: 0,
            echo_t: 0.0,
            plea_t: None,
            storm_t: 4.0,
            prolog_spawn: 0,
            prolog_revive: false,
            fade_in: None,
            prolog_hint: 0,
            skitter_t: 0.0,
            sfx_vol: vec![],
            sfx_pan: vec![],
            webs: vec![],
            web_t: 0.0,
            web_slow: 0.0,
            sailing: false,
            flash_light: None,
            fx_zoo: None,
            ship,
            ghosts: vec![],
            sharks: vec![],
            seamons: vec![],
            sea_slams: vec![],
            kraken: Kraken::new(KRAKEN_HOME.0 * TS as f32, KRAKEN_HOME.1 * TS as f32),
            sea_bosses: vec![],
            sea_boss: None,
            crew_guns: CrewGuns::default(),
            end: EndBoss::default(),
            world_dirty: false,
            sea_el: None,
            critters: vec![],
            cam_f: (0.0, 0.0),
            cam_hold: None,
            coffin_due: false,
            coffin_reveal: None,
            ghost_fade: 0.0,
            freeze_cut: false,
            cam: (0.0, 0.0),
            shake_k: 0.0,
            flash_c: [1.0, 1.0, 1.0, 0.0],
            shanty_t: 0.0,
            shanty_name: String::new(),
            shanty_idx: usize::MAX,
            hp_ghost: 0.0,
            pearl_shown: save.pearls as f32,
            pearl_gain: 0,
            pearl_gain_t: 0.0,
            zone_key: Zone::Kueste,
            zone_t: 0.0,
            wild_cur: None,
            zone_name: "Galgenfeste",
            chart_ver: 1,
            step_t: 0.0,
            last_pos: (0.0, 0.0),
            env_cur: env::env("kueste", false),
            look: look::Look::default(),
            boss_intro_t: 0.0,
            hitstop: 0.0,
            slowmo: 0.0,
            slowmo_k: 1.0,
            cam_kick: (0.0, 0.0),
            afterimg: vec![],
            dodge_ok: false,
            hud_a: 1.0,
            hud_idle: 0.0,
            real_dt: 0.016,
            folk_kill: false,
            cur_folk: false,
            gallows_night: false,
            coffin_hop: 0.0,
            hub: Default::default(),
            surf_snd: 0.0,
            focus: None,
            hover: Hover::None,
            stain_t: 0.0,
            death_t: None,
            voice_q: None,
            last_safe: (0.0, 0.0),
            cutscene: None,
            timers: vec![],
            whirlpool_open: false,
            t: 0.0,
            save_t: 0.0,
            save_dirty: false,
            lightning: 0.0,
            boarded_once: false,
            refresh: None,
            sfx_q: vec![],
            mood: "title",
            song_req: None,
            weaver: None,
            persist_req: false,
            to_title: false,
            shop_id: None,
            restart: false,
            open_options: false,
            opt,
            hide_hud: false,
            player,
            world,
            view,
            save,
        };
        // Bosse
        for k in KINGS.iter() {
            let ar = g.world.arenas.get(k.zone).cloned().unwrap_or(crate::world::Arena { x: 0.0, y: 0.0, r: 100.0, ry: 80.0 });
            let mut b = Boss::new(k.key, &ar);
            if g.save.kings.get(k.key).copied().unwrap_or(false) {
                b.state = BS::Dead;
                b.hidden = true;
            }
            g.bosses.push(b);
        }
        // Prolog: die Meeresspinne (vor Malakor; Malakor bleibt der letzte Boss der Liste)
        let ar = g.world.arenas.get("prolog").cloned().unwrap_or(crate::world::Arena { x: 0.0, y: 0.0, r: 100.0, ry: 80.0 });
        let mut sb = Boss::new("spider", &ar);
        if g.save.spider || !g.save.prolog {
            sb.state = BS::Dead;
            sb.hidden = true;
        } else if g.world.prolog_lurk.0 > 0.0 {
            // lauert von Anfang an sichtbar in der Klippenwand beim Wasserfall
            sb.home = g.world.prolog_lurk;
            sb.a.x = sb.home.0;
            sb.a.y = sb.home.1;
            sb.hidden = false;
            sb.climb = 1.0;
        }
        g.bosses.push(sb);
        // Sarg und Fackeln am Wasserfall gibt es erst, wenn der Kampf entschieden ist
        g.prolog_coffin_props(g.save.prolog && !g.save.spider);
        // Galgenfeste: der Skelettkapitän
        let ar = g.world.arenas.get("kueste").cloned().unwrap_or(crate::world::Arena { x: 0.0, y: 0.0, r: 100.0, ry: 80.0 });
        let mut cb = Boss::new("captain", &ar);
        if g.save.kings.get("captain").copied().unwrap_or(false) {
            cb.state = BS::Dead;
            cb.hidden = true;
        }
        g.bosses.push(cb);
        let ar = g.world.arenas.get("ende").cloned().unwrap_or(crate::world::Arena { x: 0.0, y: 0.0, r: 100.0, ry: 80.0 });
        let mut mb = Boss::new("mega", &ar);
        if g.save.end_won {
            mb.state = BS::Dead;
            mb.hidden = true;
        }
        g.bosses.push(mb);
        // Nebeltore
        g.world.dyn_blockers = g.world.gates.iter().map(|gt| (gt.x - 68.0, gt.y - 60.0, gt.x + 68.0, gt.y + 60.0, false)).collect();
        for gi in 0..g.world.gates.len() {
            let k = king_for_zone(g.world.gates[gi].key);
            if g.save.kings.get(k).copied().unwrap_or(false) {
                let p = g.world.gates[gi].prop;
                g.world.props[p].hidden = true;
            }
        }
        g.sync_exit_gate();
        for si in 0..g.world.slots.len() {
            g.apply_slot(si);
        }
        g.whirlpool_open = g.whirl_ready();
        if g.save.end_won {
            // die Letzte Flut ist gekommen: das Meer ist zurück, in der Mitte ragt der Mondfels
            // mit dem Säbelfeuer
            g.world.raise_end_isle();
            g.world.show_end_fire();
            g.view.refresh(&g.world, frame);
        } else if g.save.end_naval {
            // der Holländer ist versenkt: das Meer am Ende der Welt ist leergelaufen
            g.world.drain_end();
            g.world.tide = Some(endboss::TIDE_DRY);
            g.view.refresh(&g.world, frame);
        }
        g.reset_end();
        // Truhen
        for &ci in &g.world.chests.clone() {
            let id = g.world.props[ci].chest_id.clone().unwrap_or_default();
            g.world.props[ci].open = g.save.chests.contains(&id);
        }
        g.move_crew_to_hub();
        // Perlenfleck auf festen Boden (alte Spielstände: die wilden Inseln von damals gibt es nicht mehr)
        if let Some((x, y)) = g.save.stain.as_ref().map(|st| (st.x, st.y)) {
            let (nx, ny) = g.world.near_land(x, y);
            if let Some(st) = g.save.stain.as_mut() {
                st.x = nx;
                st.y = ny;
            }
        }
        g.spawn_all(art);
        let lf = g.save.last_fire.clone();
        g.place_at_fire(&lf, true);
        if !g.save.lit_fires.contains(&lf) {
            g.save.lit_fires.push(lf.clone());
        }
        g.light_fires();
        g.refresh_player(true, art, frame);
        g.hp_ghost = g.player.hp;
        if g.save.prolog {
            // Neues Spiel: am Tresen der Kneipe „Zur Letzten Flut“ in Stillwasser zu sich kommen
            let (x, y) = g.world.prolog_start;
            g.player.a.x = x;
            g.player.a.y = y;
            g.cam_f = (x, y);
            g.last_safe = (x, y);
            if g.save.play_time < 1.0 {
                g.ui.fade = 1.0;
                g.cutscene = Some(Cut::Washed { t: 0.0 });
            }
        } else if !g.save.woke && lf == "kueste" && g.save.play_time < 1.0 {
            // allererster Start: im Sarg erwachen
            let (x, y) = g.world.wake_coffin;
            g.player.a.x = x;
            g.player.a.y = y + 20.0;
            g.player.hidden = true;
            g.ui.fade = 1.0;
            g.cutscene = Some(Cut::Wake { t: 0.0 });
        } else if g.save.play_time < 1.0 {
            let z = g.world.fires.iter().find(|f| f.id == lf).map(|f| f.zone).unwrap_or(Zone::Kueste);
            g.zone_key = z;
            g.timers.push((0.6, Timed::Banner(z.def().name.to_string(), "Die See hat dich zurückgegeben.".into())));
        }
        g.zone_key = g.world.zone_at(g.player.a.x, g.player.a.y);
        g.wild_cur = g.world.wild_at(g.player.a.x, g.player.a.y);
        g.zone_name = g.place_name();
        g.env_cur = env::env(if g.world.zone_at(g.player.a.x, g.player.a.y) == Zone::Ende { g.end.env_key() } else { g.env_key() }, false);
        // alte Spielstände: die Seekarte um die schon erkundeten Inseln aufdecken
        if g.save.chart.is_empty() {
            for k in g.save.explored.clone() {
                if let Some(z) = ZONES.iter().find(|z| z.def().key == k) {
                    let d = z.def();
                    chart_reveal(&mut g.save.chart, d.cx, d.cy, 4);
                }
            }
        }
        g
    }

    /// Eine Zeile Spielzustand für Testläufe (`&state`, einmal je Sekunde in die Konsole, siehe
    /// `main.rs`): Ort, Leben, Zwischensequenz, Boss, Endkampf. Ersetzt in vielen Prüfungen ein
    /// Bildschirmfoto (`tools/dev/shot -q -s`).
    pub fn state_line(&self) -> String {
        let p = &self.player;
        let cut = match self.cutscene {
            None => "-".to_string(),
            Some(c) => {
                let (n, t) = match c {
                    Cut::Travel { t, .. } => ("Travel", t),
                    Cut::Whirl { t, .. } => ("Whirl", t),
                    Cut::Door { t, .. } => ("Door", t),
                    Cut::Wake { t } => ("Wake", t),
                    Cut::Washed { t } => ("Washed", t),
                    Cut::Coffin { t, defeat, .. } => (if defeat { "Coffin-Niederlage" } else { "Coffin" }, t),
                    Cut::Summon { t, .. } => ("Summon", t),
                    Cut::Gallows { t, .. } => ("Gallows", t),
                    Cut::Tide { t } => ("Tide", t),
                    Cut::Ferry { t } => ("Ferry", t),
                    Cut::Finale { t } => ("Finale", t),
                    Cut::Crossing { t, .. } => ("Crossing", t),
                };
                format!("{n}@{t:.1}")
            }
        };
        let near = self.enemies.iter().filter(|e| e.hp > 0.0 && self.near(e.a.x, e.a.y)).count();
        let mut s = format!(
            "STATE t={:.1} ort={} zone={:?} pos={:.0},{:.0} hp={:.0}/{:.0} zustand={:?} cut={cut} licht={} gegner={near}",
            self.t,
            self.place_name(),
            self.zone_key,
            p.a.x,
            p.a.y,
            p.hp,
            p.d.max_hp,
            p.state,
            self.env_key()
        );
        if self.sailing {
            s += &format!(" schiff={:.0}/{:.0} segel={}", self.ship.hp, self.ship.max_hp, self.ship.sail);
        }
        if let Some(b) = self.boss.and_then(|i| self.bosses.get(i)) {
            s += &format!(" boss={}:{:.0}/{:.0} phase={} {:?}", b.name, b.hp, b.max_hp, b.phase, b.state);
        }
        if let Some(b) = self.sea_boss.and_then(|i| self.sea_bosses.get(i)) {
            s += &format!(" seeboss={:.0}/{:.0} {:?}", b.hp, b.max_hp, b.state);
        }
        if self.end.state != EP::Dormant {
            s += &format!(" ende={:?}:{:.0}/{:.0}", self.end.state, self.end.hp, self.end.max_hp);
        }
        if let Some(t) = self.world.tide {
            s += &format!(" flut={t:.2}");
        }
        if self.death_t.is_some() {
            s += " tot";
        }
        s
    }

    /// Name des Ortes, an dem man ist (Gebiet oder wilde Insel)
    pub fn place_name(&self) -> &'static str {
        match (self.zone_key, self.wild_cur) {
            (Zone::Wild, Some(i)) => self.world.wild[i].name,
            (Zone::Prolog, _) => prolog::AREAS[self.prolog_area.min(3) as usize],
            (z, _) => z.def().name,
        }
    }
    /// Schlüssel der Lichtstimmung: wilde Inseln nach ihrem Biom
    pub fn env_key(&self) -> &'static str {
        match (self.zone_key, self.wild_cur) {
            (Zone::Wild, Some(i)) => match self.world.wild[i].r.biome {
                sw_art::terrain::Biome::Fire => "asche",
                sw_art::terrain::Biome::Frost => "frost",
                sw_art::terrain::Biome::Earth => "mangroven",
                sw_art::terrain::Biome::Coast => "kueste",
                _ => "wild",
            },
            (Zone::Wild, None) => "wild",
            (z, _) => z.def().key,
        }
    }
    /// Musik eines Ortes
    fn place_music(&self) -> &'static str {
        match (self.zone_key, self.wild_cur) {
            (Zone::Prolog, _) => self.prolog_music(),
            // nach der Letzten Flut ist das Ende der Welt ein stilles Meer unter dem Mond
            (Zone::Ende, _) if self.save.end_won => "salz",
            (Zone::Wild, Some(i)) => match self.world.wild[i].r.biome {
                sw_art::terrain::Biome::Fire => "glut",
                sw_art::terrain::Biome::Frost => "frost",
                sw_art::terrain::Biome::Earth => "tiefe",
                _ => "salz",
            },
            (z, _) => z.def().music,
        }
    }

    // ---------------------------------------------------------------- Hilfen für die Akteure
    pub fn sfx(&mut self, n: &'static str) {
        if self.sfx_q.len() < 24 {
            self.sfx_q.push(n);
        }
    }
    /// Klang an einem Weltort: leiser mit der Entfernung, links/rechts nach der Lage zur Kamera
    pub fn sfx_at(&mut self, n: &'static str, x: f32, y: f32) {
        let (cx, cy) = self.cam;
        let d = (x - cx).hypot((y - cy) * 1.3);
        let vol = (1.0 - (d - 120.0).max(0.0) / 900.0).clamp(0.15, 1.0);
        let pan = ((x - cx) / 340.0).clamp(-0.85, 0.85);
        if self.sfx_pan.len() < 24 {
            self.sfx_pan.push((n, vol, pan));
        }
    }
    /// Kampfspannung (0..1) für die dunkle Klanglage: Bosse, verfolgende Gegner in der Nähe
    pub fn tension(&self) -> f32 {
        if self.boss.is_some() || self.sea_boss.is_some() {
            return 1.0;
        }
        let (px, py) = (self.player.a.x, self.player.a.y);
        let n = self.enemies.iter().filter(|e| e.valid && matches!(e.state, ES::Chase | ES::Windup | ES::Strike | ES::Recover) && (e.a.x - px).hypot(e.a.y - py) < 500.0).count();
        (n as f32 * 0.35).min(1.0)
    }
    pub fn shake(&mut self, k: f32) {
        if self.opt.shake {
            self.shake_k = self.shake_k.max(k);
        }
    }
    /// Trefferstopp: die Welt hält für `t` Sekunden an (Wucht eines Treffers)
    pub fn hit_stop(&mut self, t: f32) {
        self.hitstop = self.hitstop.max(t);
    }
    /// Zeitlupe für `t` Sekunden Echtzeit mit Tempo `k`
    pub fn slow_mo(&mut self, t: f32, k: f32) {
        if self.slowmo <= 0.0 || k < self.slowmo_k {
            self.slowmo_k = k;
        }
        self.slowmo = self.slowmo.max(t);
    }
    /// gerichteter Kamerastoß (px) in Richtung (dx, dy)
    pub fn kick(&mut self, dx: f32, dy: f32, k: f32) {
        if !self.opt.shake {
            return;
        }
        let m = dx.hypot(dy).max(0.001);
        self.cam_kick.0 += dx / m * k;
        self.cam_kick.1 += dy / m * k;
    }
    pub fn flash(&mut self, c: [f32; 3], a: f32) {
        self.flash_c = [c[0], c[1], c[2], a];
    }
    pub fn hittables(&self) -> Vec<Target> {
        let mut out: Vec<Target> = self.enemies.iter().enumerate().filter(|(_, e)| e.valid && e.state != ES::Dead && e.state != ES::Lurk).map(|(i, _)| Target::Enemy(i)).collect();
        for (i, b) in self.bosses.iter().enumerate() {
            if !b.hidden && !b.dead() && b.state != BS::Dormant {
                out.push(Target::Boss(i));
            }
        }
        if self.sailing {
            for (i, g) in self.ghosts.iter().enumerate() {
                if !g.dead() {
                    out.push(Target::Ghost(i));
                }
            }
            // nur was in Reichweite des Schiffs ist (die Welt ist groß)
            let (sx, sy) = (self.ship.hull.x, self.ship.hull.y);
            for (i, s) in self.sharks.iter().enumerate() {
                if !s.dead() && (s.x - sx).abs() < 1100.0 && (s.y - sy).abs() < 900.0 {
                    out.push(Target::Shark(i));
                }
            }
            for (i, m) in self.seamons.iter().enumerate() {
                if m.hittable() && (m.x - sx).abs() < 1100.0 && (m.y - sy).abs() < 900.0 {
                    out.push(Target::SeaMon(i));
                }
            }
            if !self.kraken.dead() && !self.kraken.hidden() {
                out.push(Target::Kraken);
            }
            for (i, b) in self.sea_bosses.iter().enumerate() {
                if b.hittable() {
                    out.push(Target::SeaBoss(i));
                }
            }
            if self.end.on_sea() {
                out.push(Target::EndShip);
            }
        }
        out
    }
    /// (x, y, Trefferradius, Körperhöhe)
    pub fn target_pos(&self, t: Target) -> Option<(f32, f32, f32, f32)> {
        match t {
            Target::Enemy(i) => self.enemies.get(i).filter(|e| e.valid && e.state != ES::Dead).map(|e| (e.a.x, e.a.y, e.a.hurt_r, e.body_y)),
            Target::Boss(i) => self.bosses.get(i).filter(|b| !b.dead() && !b.hidden).map(|b| (b.a.x, b.a.y, b.a.hurt_r, b.body_y)),
            Target::Ghost(i) => self.ghosts.get(i).filter(|g| !g.dead()).map(|g| (g.hull.x, g.hull.y, 56.0, 56.0)),
            Target::Shark(i) => self.sharks.get(i).filter(|s| !s.dead()).map(|s| (s.x, s.y, 22.0, 8.0)),
            Target::SeaMon(i) => self.seamon_pos(i),
            Target::Kraken => (!self.kraken.dead() && !self.kraken.hidden()).then_some((self.kraken.x, self.kraken.y, 60.0, 50.0)),
            Target::SeaBoss(i) => self.sea_bosses.get(i).filter(|b| b.hittable()).map(|b| {
                let (x, y) = b.pos();
                if b.state == SS::Ship {
                    (x, y, 67.0, 56.0)
                } else {
                    (x, y, 70.0, 50.0)
                }
            }),
            // der Holländer (großer Rumpf) bzw. sein roter Kraken, solange der lebt
            Target::EndShip => match self.end.state {
                EP::Ship => match self.end.kraken.filter(|k| k.dying <= 0.0) {
                    Some(k) => Some((k.x, k.y, 120.0, 120.0)),
                    None => Some((self.end.x, self.end.y, 230.0, 100.0)),
                },
                _ => None,
            },
            Target::Player => Some((self.player.a.x, self.player.a.y, self.player.a.hurt_r, 28.0)),
            Target::Ship => Some((self.ship.hull.x, self.ship.hull.y, 56.0, 28.0)),
            Target::Npc(i) => self.npcs.get(i).map(|n| (n.a.x, n.a.y, 14.0, 24.0)),
            Target::Walker(i) => self.walkers.get(i).map(|w| (w.a.x, w.a.y, 14.0, 24.0)),
        }
    }
    pub fn hurt_target(&mut self, t: Target, dmg: f32, _from: Target, o: HurtOpt) {
        match t {
            Target::Enemy(i) => self.hurt_enemy(i, dmg, &o),
            Target::Boss(i) => self.hurt_boss(i, dmg),
            Target::Ghost(i) => self.hurt_ghost(i, dmg),
            Target::Shark(i) => self.hurt_shark(i, dmg),
            Target::SeaMon(i) => self.hurt_seamon(i, dmg),
            Target::Kraken => self.hurt_kraken(dmg),
            Target::SeaBoss(i) => self.hurt_sea_boss(i, dmg),
            Target::EndShip => self.hurt_end(dmg),
            Target::Player => {
                self.hurt_player(dmg, Target::Player, o);
            }
            Target::Ship => self.ship_damage((dmg * 0.5).round()),
            Target::Npc(_) | Target::Walker(_) => self.provoke(t),
        }
    }
    pub fn stagger_target(&mut self, t: Target) {
        match t {
            Target::Enemy(i) => {
                let e = &mut self.enemies[i];
                if e.state != ES::Dead {
                    e.state = ES::Stagger;
                    e.st_t = 0.0;
                }
            }
            Target::Boss(i) => self.stagger_boss(i),
            _ => {}
        }
    }
    pub fn parryable(&self, t: Target) -> bool {
        match t {
            Target::Enemy(i) => self.enemies.get(i).map(|e| {
                let d = &self.edefs[e.def];
                !d.ranged && d.aoe == 0.0 && !d.charge
            }).unwrap_or(false),
            Target::Boss(i) => self.bosses.get(i).map(|b| b.parryable()).unwrap_or(false),
            _ => false,
        }
    }
    pub fn gain_pearls(&mut self, n: i64, src: Option<(f32, f32)>) {
        self.save.pearls += n;
        self.pearl_gain += n;
        self.pearl_gain_t = 2.0;
        if let Some((x, y)) = src {
            let (px, py) = (self.player.a.x, self.player.a.y);
            // Seelenperlen steigen auf und werden zur Figur gezogen
            let _ = (px, py);
            for _ in 0..12 {
                self.fx.p(P { x: x + rr(-10.0, 10.0), y: y - 8.0, z: 12.0, vz: 70.0 + rnd() * 50.0, vx: rr(-40.0, 40.0), vy: rr(-20.0, 20.0), life: 2.2, max: 2.2, col: c::SOUL, glow: 1.5, seek: true, ..Default::default() });
            }
        }
        self.sfx("pearls");
    }

    // ---------------------------------------------------------------- Spawnen und Feuer
    pub fn spawn_all(&mut self, art: &Art) {
        let spawns = self.world.spawns.clone();
        self.enemies = spawns.iter().map(|s| self.make_enemy(s, art)).collect();
        if let Some(r) = self.save.revenant.clone().filter(|_| !self.save.prolog) {
            let sp = Spawn { kind: "revenant", x: r.x, y: r.y, elite: false, lvl: 0 };
            let e = self.make_enemy(&sp, art);
            self.enemies.push(e);
        }
        // feindliche Siedlungen: der Mob kehrt mit allen Gegnern zurück
        self.sync_hostile(art);
        self.spawn_sea();
        self.prolog_spawns(art, 3);
    }
    fn fire_idx(&self, id: &str) -> usize {
        self.world.fires.iter().position(|f| f.id == id).unwrap_or(0)
    }
    pub fn place_at_fire(&mut self, id: &str, initial: bool) {
        let Some(f) = self.world.fires.get(self.fire_idx(id)).cloned() else { return };
        self.player.a.x = f.x + 28.0;
        self.player.a.y = f.y + 20.0;
        self.player.a.face(0.0, 1.0);
        self.sailing = false;
        self.player.state = PS::Free;
        self.player.hidden = false;
        self.cam_f = (self.player.a.x, self.player.a.y);
        self.last_safe = (self.player.a.x, self.player.a.y);
        if !initial {
            self.fx.clear();
        }
    }
    /// Liegt (x, y) im Nahbereich um die Kamera? Nur dort werden Gegner, Bewohner und Tiere
    /// berechnet (etwa drei Bildschirmbreiten).
    pub fn near(&self, x: f32, y: f32) -> bool {
        let (cx, cy) = self.cam_f;
        (x - cx).abs() < 1500.0 && (y - cy).abs() < 1000.0
    }
    pub fn light_fires(&mut self) {
        for i in 0..self.world.fires.len() {
            let lit = self.save.lit_fires.contains(&self.world.fires[i].id);
            let p = self.world.fires[i].prop;
            self.world.props[p].lit = lit;
        }
    }

    // ---------------------------------------------------------------- Hauptschleife
    pub fn update(&mut self, dt: f32, art: &mut Art, frame: &mut Frame) {
        // Trefferstopp und Zeitlupe: das Spiel hält kurz an bzw. läuft langsamer (Kamera, Licht und
        // Bildwirkungen laufen in Echtzeit weiter)
        self.real_dt = dt;
        let dt = if self.hitstop > 0.0 {
            self.hitstop -= dt;
            dt * 0.05
        } else if self.slowmo > 0.0 {
            self.slowmo -= dt;
            dt * self.slowmo_k
        } else {
            dt
        };
        self.t += dt;
        // Schiffsbilder: eigenes Schiff mit Ausbauten, aktiver Seeboss (beides nur bei Änderung)
        let s = &self.save;
        let u = sw_art::ships::Upg { speed: s.ship_speed.clamp(0, SHIP_MAX) as u8, def: s.ship_def.clamp(0, SHIP_MAX) as u8, atk: s.ship_atk.clamp(0, SHIP_MAX) as u8 };
        crate::art::build_ship(art, frame, u);
        if let Some(i) = self.sea_boss {
            let d = self.sea_bosses[i].def();
            crate::art::build_sea_boss(art, frame, d.el, Some(d.beast));
        } else if self.save.prolog || self.hub_spider_on() {
            // im Prolog der Gegner, in der Glutwacht die verschonte Spinne unter der Brücke
            crate::art::build_prolog_boss(art, frame);
        } else if self.end.state == EP::Seabed || matches!(self.cutscene, Some(Cut::Tide { .. })) || (self.world.drained && self.world.in_end(self.player.a.x, self.player.a.y) && !self.sailing) {
            // Meeresgrund und Letzte Flut: Mond, Ketten, Knochenarme und die Meeresspinne
            crate::art::build_seabed(art, frame);
        } else if !matches!(self.end.state, EP::Dormant | EP::Done) || self.world.in_end(self.player.a.x, self.player.a.y) && !self.sailing {
            crate::art::build_malakor(art, frame);
        }
        if self.world_dirty {
            self.world_dirty = false;
            self.view.refresh(&self.world, frame);
        }
        self.save.play_time += dt as f64;
        let (cmd, modal) = self.ui.update(dt, &self.input);
        if let Some(c) = cmd {
            self.sfx("click");
            self.run(c, art);
        }
        for s in self.ui.sfx.drain(..) {
            if self.sfx_q.len() < 24 {
                self.sfx_q.push(s);
            }
        }
        self.shake_k = (self.shake_k - dt * 28.0).max(0.0);
        self.flash_c[3] = (self.flash_c[3] - dt * 2.5).max(0.0);
        self.slow_t = (self.slow_t - dt).max(0.0);
        self.boss_intro_t = (self.boss_intro_t - dt).max(0.0);
        self.coffin_hop = (self.coffin_hop - dt).max(0.0);
        self.update_webs(dt);
        self.shanty_t = (self.shanty_t - dt).max(0.0);
        self.lightning = (self.lightning - dt).max(0.0);
        self.pearl_gain_t -= dt;
        if self.pearl_gain_t <= 0.0 {
            self.pearl_gain = 0;
        }
        if self.save.inf_pearls.is_some() {
            self.save.pearls = INF_PEARLS;
            self.pearl_shown = INF_PEARLS as f32;
        }
        self.pearl_shown += (self.save.pearls as f32 - self.pearl_shown) * (dt * 6.0).min(1.0);
        if (self.pearl_shown - self.save.pearls as f32).abs() < 1.0 {
            self.pearl_shown = self.save.pearls as f32;
        }
        let (hp, max_hp) = (self.player.hp, self.player.d.max_hp);
        self.hp_ghost = if self.hp_ghost > hp { (self.hp_ghost - max_hp * dt * 0.5).max(hp) } else { hp };
        if let Some(si) = self.sea_boss {
            let b = &self.sea_bosses[si];
            self.boss_ghost = if self.boss_ghost > b.hp { (self.boss_ghost - b.max_hp * dt * 0.3).max(b.hp) } else { b.hp };
        } else if let Some(bi) = self.boss {
            let b = &self.bosses[bi];
            self.boss_ghost = if self.boss_ghost > b.hp { (self.boss_ghost - b.max_hp * dt * 0.3).max(b.hp) } else { b.hp };
        }
        // Timer
        let mut fired = vec![];
        for t in self.timers.iter_mut() {
            t.0 -= dt;
        }
        let mut i = 0;
        while i < self.timers.len() {
            if self.timers[i].0 <= 0.0 {
                fired.push(self.timers.remove(i).1);
            } else {
                i += 1;
            }
        }
        if self.voice_q.is_some() && self.ui.list.is_none() && self.ui.dialog.is_none() {
            let v = self.voice_q.take().unwrap_or_default();
            self.ui.whisper(&v);
        }
        for t in fired {
            match t {
                Timed::Banner(a, b) => self.ui.banner(&a, &b, "big", 3.5),
                Timed::Whisper(s) => self.ui.whisper(&s),
                Timed::Whirl => {
                    self.ui.banner("DER STRUDEL ÖFFNET SICH", "Fahr mit dem Schiff in den Krakenstrudel der Glutwacht", "boss", 4.0);
                    self.sfx("rise");
                    self.shake(10.0);
                }
            }
        }
        if let Some(t) = self.death_t.as_mut() {
            *t += dt;
            let tt = *t;
            self.ui.fade = ((tt - 2.6) * 1.5).clamp(0.0, 1.0);
            if tt > 3.6 {
                self.respawn(art);
            }
        }
        if std::mem::take(&mut self.coffin_due) {
            // von den Ertrunkenen erschlagen: sie hängen einen am Galgenweg auf
            if self.folk_kill && self.save.hostile.iter().any(|h| h == gallows::TOWN) {
                self.start_gallows();
            } else {
                self.start_coffin(true);
            }
        }
        if let Some(k) = self.fade_in {
            let k = k - dt * 0.9;
            self.ui.fade = self.ui.fade.min(k.max(0.0));
            self.fade_in = (k > 0.0).then_some(k);
        }
        if self.prolog_spawn != 0 {
            let w = std::mem::take(&mut self.prolog_spawn);
            self.prolog_spawns(art, w);
        }
        self.update_coffin_reveal(dt);
        self.update_weaver(dt);
        self.update_ghost(dt);
        if self.cutscene.is_some() {
            // der Treffer-Blitz läuft auch in Zwischensequenzen aus (sonst bliebe die Figur weiß)
            self.player.a.flash = (self.player.a.flash - dt).max(0.0);
        }
        self.update_cutscene(dt, art);
        if !modal && self.cutscene.is_none() {
            if self.input.pressed(Act::Menu) {
                self.pause_menu();
                self.input.enabled = false;
            }
            if self.input.pressed(Act::Map) {
                self.ui.map_open = true;
                self.sfx("click");
            }
            if self.input.pressed(Act::Status) {
                self.progress_view();
            }
            if self.input.pressed(Act::Legend) {
                self.ui.legend_open = true;
            }
            if self.input.pressed(Act::Lock) {
                self.toggle_lock();
            }
            if self.sailing {
                if self.input.pressed(Act::Interact) {
                    let (sx, sy) = (self.ship.hull.x, self.ship.hull.y);
                    if let Some(di) = self.world.docks.iter().position(|d| (d.x - sx).hypot(d.y - sy) < 120.0) {
                        self.disembark(di);
                    } else {
                        self.ui.toast("Hier gibt es keinen Steg zum Anlegen.");
                    }
                }
                if self.input.pressed(Act::Shanty) {
                    self.sing_shanty();
                }
            } else {
                self.update_player(dt);
                self.update_feel(dt);
                self.fx.seek_to = (self.player.a.x, self.player.a.y);
                self.update_fires_alive(dt);
                if self.input.pressed(Act::Interact) {
                    self.interact(art);
                }
                let p = &self.player;
                if p.state == PS::Free && !self.world.blocked(p.a.x, p.a.y, 4.0, false, None) && self.world.g((p.a.x / TS as f32) as i32, (p.a.y / TS as f32) as i32) != Mat::Abyss {
                    self.last_safe = (p.a.x, p.a.y);
                }
            }
        } else if !self.sailing {
            self.player.a.at += dt;
        }
        self.input.enabled = true;
        let frozen = modal && self.ui.dialog.is_none();
        if !frozen {
            // nur die Inseln in der Nähe leben: ferne Gegner ruhen, bis man zurückkommt
            for i in 0..self.enemies.len() {
                let (ex, ey) = (self.enemies[i].a.x, self.enemies[i].a.y);
                if self.near(ex, ey) {
                    self.update_enemy(i, dt);
                }
            }
            for i in 0..self.bosses.len() {
                self.update_boss(i, dt);
            }
            self.update_npcs(dt);
            self.update_critters(dt, frame);
            self.update_life(dt, art);
            self.update_shots(dt);
            // während der Holländer aufsteigt bzw. das Meer leerläuft, führt die Sequenz das Schiff
            let steer = self.sailing && !modal && self.cutscene.is_none() && !matches!(self.end.state, EP::Rise | EP::Drain);
            self.update_ship(dt, steer);
            self.update_sea(dt);
            self.update_sea_monsters(dt);
            self.update_sea_bosses(dt);
            self.update_crew(dt);
            self.update_end(dt, art);
            self.fx.update(dt);
            if let Some(t) = self.fx_zoo.as_mut() {
                *t -= dt;
                if *t <= 0.0 {
                    *t = 3.0;
                    let (px, py) = (self.player.a.x, self.player.a.y);
                    for (i, k) in crate::pfx::all().enumerate() {
                        let cell = if i >= 14 { i + 1 } else { i };
                        let (cx, cy) = ((cell % 7) as f32 - 3.0, (cell / 7) as f32 - 2.0);
                        self.fx.px.play(k, px + cx * 120.0, py + cy * 110.0 + 40.0).life(3.0);
                    }
                }
            }
            // in den Abgrund gestürzt?
            if !self.sailing && self.player.state != PS::Dead && self.player.state != PS::Roll {
                let (x, y) = (self.player.a.x, self.player.a.y);
                if self.world.g((x / TS as f32) as i32, (y / TS as f32) as i32) == Mat::Abyss {
                    self.player.hp = 0.0;
                    self.sfx("hurt");
                    self.player_died();
                }
            }
        }
        if self.save.stain.is_some() {
            self.stain_t += dt;
        }
        self.update_focus();
        self.update_zone(dt);
        self.update_hub_wrecks(dt);
        self.update_hub_life(dt);
        self.update_surf(dt);
        self.update_boss_arena();
        self.update_prolog(dt);
        self.update_camera(dt, frame);
        if self.whirlpool_open && self.sailing && self.cutscene.is_none() && (self.ship.hull.x - self.world.whirlpool.0).hypot(self.ship.hull.y - self.world.whirlpool.1) < 250.0 {
            self.enter_whirlpool();
        }
        let biome = if self.sailing {
            match self.sea_el {
                Some("fire") => 5,
                Some("ice") => 3,
                Some("wind") => 2,
                Some("earth") => 4,
                _ => 0,
            }
        } else {
            match self.wild_cur {
                Some(i) if self.zone_key == Zone::Wild => self.world.wild[i].r.biome as u8,
                _ => self.zone_key.def().biome as u8,
            }
        };
        if self.sailing || self.world.interior_at(self.player.a.x, self.player.a.y).is_none() {
            self.fx.ambient(dt, frame.view(), biome, self.sailing);
            if self.opt.fx_high || rnd() < 0.5 {
                let l = &self.look;
                self.fx.weather(dt, frame.view(), l.rain, l.snow, l.ash, l.wind_dir, l.wind);
            }
        }
        self.save_t -= dt;
        if self.save_dirty && self.save_t <= 0.0 {
            self.save_dirty = false;
            self.persist(true);
        }
        if let Some(full) = self.refresh.take() {
            self.refresh_player(full, art, frame);
        }
        if self.hostile_dirty {
            self.sync_hostile(art);
        }
    }

    fn update_cutscene(&mut self, dt: f32, art: &Art) {
        let Some(c) = self.cutscene else { return };
        match c {
            Cut::Travel { t, fire, moved } => {
                let t = t + dt;
                if t < 0.6 {
                    self.ui.fade = (t * 2.0).min(1.0);
                    self.cutscene = Some(Cut::Travel { t, fire, moved });
                } else if !moved {
                    let id = self.world.fires[fire].id.clone();
                    self.save.last_fire = id.clone();
                    self.place_at_fire(&id, false);
                    self.player.state = PS::Sit;
                    self.spawn_all(art);
                    self.persist(true);
                    self.cutscene = Some(Cut::Travel { t, fire, moved: true });
                } else {
                    self.ui.fade = (self.ui.fade - dt * 1.8).max(0.0);
                    if self.ui.fade <= 0.0 {
                        self.cutscene = None;
                        self.rest_menu(fire);
                    } else {
                        self.cutscene = Some(Cut::Travel { t, fire, moved });
                    }
                }
            }
            Cut::Whirl { t, moved } => {
                let t = t + dt;
                if t < 1.0 {
                    // die Arme packen das Schiff: es kommt zum Stehen und ruckt
                    self.ship.hull.v *= 0.85;
                    self.ship.sail = 0;
                    if t > 0.6 {
                        self.shake(3.0);
                    }
                    self.cutscene = Some(Cut::Whirl { t, moved });
                } else if t < 3.4 {
                    // ... und ziehen es kreisend hinab
                    let t0 = t;
                    let t = t - 1.0;
                    let (wx, wy) = self.world.whirlpool;
                    let h = &mut self.ship.hull;
                    let (dx, dy) = (h.x - wx, h.y - wy);
                    let (r, a) = ((dx.hypot(dy) * (1.0 - dt * 1.3)).max(2.0), dy.atan2(dx) + dt * (1.2 + t * 2.2));
                    h.x = wx + a.cos() * r;
                    h.y = wy + a.sin() * r;
                    h.h += dt * (2.5 + t * 2.0);
                    h.v = 0.0;
                    h.alpha = (1.0 - (t - 1.4).max(0.0)).max(0.0);
                    if rnd() < 0.5 {
                        self.fx.burst("splash", wx + rr(-40.0, 40.0), wy + rr(-20.0, 20.0), 2, BurstOpt { speed: Some(80.0), up: Some(120.0), ..Default::default() });
                    }
                    self.ui.fade = ((t - 1.2) * 1.2).clamp(0.0, 1.0);
                    self.cutscene = Some(Cut::Whirl { t: t0, moved });
                } else if !moved {
                    self.arrive_end();
                    self.cutscene = Some(Cut::Whirl { t, moved: true });
                } else {
                    self.ui.fade = (self.ui.fade - dt * 1.2).max(0.0);
                    self.cutscene = if self.ui.fade <= 0.0 { None } else { Some(Cut::Whirl { t, moved }) };
                }
            }
            Cut::Door { t, door, enter, moved } => {
                let t = t + dt;
                if t < 0.35 {
                    self.ui.fade = t / 0.35;
                    self.cutscene = Some(Cut::Door { t, door, enter, moved });
                } else if !moved {
                    let d = self.world.doors[door].clone();
                    let (x, y) = if enter { d.inn } else { d.out };
                    self.player.a.x = x;
                    self.player.a.y = y;
                    self.player.a.face(0.0, if enter { -1.0 } else { 1.0 });
                    self.cam_f = (x, y);
                    self.lock = None;
                    self.sfx("board");
                    self.cutscene = Some(Cut::Door { t, door, enter, moved: true });
                } else if self.view.missing > 0 && t < 1.3 {
                    // erst aufblenden, wenn der Boden am neuen Ort gebacken ist (keine Löcher)
                    self.ui.fade = 1.0;
                    self.cutscene = Some(Cut::Door { t, door, enter, moved });
                } else {
                    self.ui.fade = (self.ui.fade - dt * 3.0).max(0.0);
                    self.cutscene = if self.ui.fade <= 0.0 { None } else { Some(Cut::Door { t, door, enter, moved }) };
                }
            }
            Cut::Washed { t } => {
                let t0 = t;
                let t = t + dt;
                let crossed = |m: f32| t0 < m && t >= m;
                // am Tresen zu sich kommen: Gläserklirren im Dunkeln, dann blendet die Kneipe auf;
                // man sitzt zusammengesunken vor der Theke und rappelt sich auf
                self.ui.fade = if t < 1.0 { 1.0 } else { (1.0 - (t - 1.0) / 1.6).max(0.0) };
                self.player.hidden = false;
                self.player.a.face(0.0, -1.0);
                self.player.a.anim = if t < 3.0 { "sit" } else { "idle" };
                self.player.a.frame = 0.0;
                if crossed(0.3) || crossed(1.5) {
                    self.sfx("clink");
                }
                if crossed(3.0) {
                    let (x, y) = (self.player.a.x, self.player.a.y);
                    self.fx.burst("dust", x, y + 4.0, 6, BurstOpt { speed: Some(30.0), up: Some(16.0), ..Default::default() });
                }
                if crossed(3.3) {
                    self.ui.toast("Wirt Klaas: „Na, endlich wach, Ertrunkener?“");
                }
                if t >= 4.0 {
                    self.cutscene = None;
                    self.player.a.anim = "idle";
                    self.ui.banner("Stillwasser", "Kneipe »Zur Letzten Flut«", "big", 3.8);
                    self.persist(true);
                } else {
                    self.cutscene = Some(Cut::Washed { t });
                }
            }
            Cut::Summon { t, di, first } => {
                // Testlauf &freeze: die Zeit steht, Blasen und Tropfen laufen weiter
                let (t, nt) = if self.freeze_cut { (t - dt, t) } else { (t, t + dt) };
                if self.update_summon(t, nt, di, first) {
                    self.cutscene = None;
                } else if matches!(self.cutscene, Some(Cut::Summon { .. })) {
                    self.cutscene = Some(Cut::Summon { t: nt, di, first });
                }
            }
            Cut::Coffin { t, defeat, x0, y0, sx, sy, a, c } => {
                let nt = t + dt;
                if self.update_coffin(t, nt, defeat, (x0, y0), (sx, sy), a, c) {
                    self.cutscene = None;
                    self.end_prolog();
                } else if matches!(self.cutscene, Some(Cut::Coffin { .. })) {
                    // langer Schleifweg (vom Galgenweg bis zum Sarg): im Schwarz ein Sprung nah an den Sarg
                    if let Some((jt, jx, jy, jc)) = self.coffin_hop_at(t, nt, defeat, (x0, y0), a, c) {
                        self.cutscene = Some(Cut::Coffin { t: jt, defeat, x0: jx, y0: jy, sx, sy, a, c: jc });
                    } else {
                        self.cutscene = Some(Cut::Coffin { t: nt, defeat, x0, y0, sx, sy, a, c });
                    }
                }
            }
            Cut::Tide { t } => {
                let nt = t + dt;
                if self.update_tide(t, nt) {
                    self.cutscene = None;
                    self.cam_hold = None;
                } else if matches!(self.cutscene, Some(Cut::Tide { .. })) {
                    self.cutscene = Some(Cut::Tide { t: nt });
                }
            }
            Cut::Gallows { t, pi, x0, y0 } => {
                let nt = t + dt;
                match self.update_gallows(t, nt, pi, (x0, y0)) {
                    gallows::Step::Go => {
                        if matches!(self.cutscene, Some(Cut::Gallows { .. })) {
                            self.cutscene = Some(Cut::Gallows { t: nt, pi, x0, y0 });
                        }
                    }
                    gallows::Step::Coffin => {
                        // der Fährmann hat den Leichnam hinübergerudert: auf der Spinneninsel übernimmt
                        // die Spinne – einspinnen, zum Sarg auf dem Abgrund-Steg schleifen, hinein, Arme
                        self.gallows_night = true;
                        self.cutscene = None;
                        // der Fährmann legt den Leichnam vor dem Laufsteg ab (sonst im Revier der Spinne)
                        let at = self.world.prolog_walkway.first().map(|h| (h.0 - 40.0, h.1 - 50.0)).or_else(|| self.world.arenas.get("prolog").map(|a| (a.x, a.y - a.ry * 0.4)));
                        if let Some((x, y)) = at {
                            self.player.a.x = x;
                            self.player.a.y = y;
                            self.cam_f = (x, y);
                            self.save.prolog_quest |= prolog::Q_ACROSS;
                        }
                        self.ui.fade = 1.0;
                        self.fade_in = Some(1.0);
                        self.start_coffin(true);
                    }
                    gallows::Step::End => {
                        self.cutscene = None;
                        self.end_prolog();
                    }
                }
            }
            Cut::Crossing { t, to_si } => {
                let t1 = t + dt;
                self.cutscene = if self.update_crossing(t, t1, to_si) { None } else { Some(Cut::Crossing { t: t1, to_si }) };
            }
            Cut::Finale { t } => {
                let t1 = t + dt;
                self.cutscene = if self.update_finale(t, t1, art) { None } else { Some(Cut::Finale { t: t1 }) };
            }
            Cut::Ferry { t } => {
                let t1 = t + dt;
                self.cutscene = Some(if self.update_ferry(t, t1) { Cut::Wake { t: WAKE_FADE + 0.9 } } else { Cut::Ferry { t: t1 } });
            }
            Cut::Wake { t } => {
                let t0 = t;
                let t = t + dt;
                let (x, y) = self.world.wake_coffin;
                let crossed = |m: f32| t0 < m && t >= m;
                // Klopfen von innen, erst im Dunkeln, dann sichtbar am Deckel
                for k in [0.5, 1.1, 1.5, 2.6, 3.4, 3.9, 4.3] {
                    if crossed(k) {
                        self.sfx("thud");
                        self.shake(if k > 2.0 { 4.0 } else { 2.0 });
                        if k > 2.0 {
                            self.fx.burst("dust", x + rr(-10.0, 10.0), y - 30.0, 6, BurstOpt { speed: Some(40.0), up: Some(30.0), ..Default::default() });
                        }
                    }
                }
                if t < WAKE_FADE {
                    self.ui.fade = 1.0;
                } else {
                    self.ui.fade = (1.0 - (t - WAKE_FADE) / 0.9).max(0.0);
                }
                if crossed(WAKE_SLIDE) {
                    self.sfx("chain");
                }
                if crossed(WAKE_RISE) {
                    self.sfx("crash");
                    self.shake(6.0);
                    self.fx.burst("dust", x + 30.0, y + 6.0, 8, BurstOpt { speed: Some(70.0), up: Some(40.0), ..Default::default() });
                    self.fx.px.play(Px::Land, x + 30.0, y + 6.0).scale(1.1);
                }
                if crossed(WAKE_END - 0.1) {
                    self.fx.burst("dust", x, y + WAKE_FRONT, 10, BurstOpt { speed: Some(50.0), up: Some(30.0), ..Default::default() });
                }
                if t >= WAKE_END {
                    self.cutscene = None;
                    self.player.hidden = false;
                    self.player.a.x = x;
                    self.player.a.y = y + WAKE_FRONT;
                    self.save.woke = true;
                    if self.save.prolog_quest & prolog::Q_FINALE != 0 {
                        // nach dem Prolog: hinauf zu Kielholer, dann zum Säbelfeuer durchschlagen
                        self.cutscene = Some(Cut::Finale { t: 0.0 });
                    } else {
                        self.ui.banner(Zone::Kueste.def().name, "Die See hat dich zurückgegeben.", "big", 3.5);
                    }
                    self.persist(true);
                } else {
                    self.cutscene = Some(Cut::Wake { t });
                }
            }
        }
    }

    // ---------------------------------------------------------------- Kamera, Zonen
    fn update_camera(&mut self, _dt: f32, frame: &mut Frame) {
        let dt = self.real_dt;
        let (mut tx, mut ty) = if let Some(h) = self.cam_hold {
            h
        } else if self.sailing {
            (self.ship.hull.x, self.ship.hull.y - 20.0)
        } else {
            // Blick voraus: in Laufrichtung (Schwung), sonst in Blickrichtung
            let (mx, my) = self.player.mv;
            let sp = mx.hypot(my);
            let (lx, ly) = if sp > 8.0 { (mx / sp * 40.0, my / sp * 26.0) } else { (self.player.a.fx * 28.0, self.player.a.fy * 18.0) };
            (self.player.a.x + lx, self.player.a.y - 24.0 + ly)
        };
        // anvisiertes Ziel mit ins Bild nehmen
        let lock_pos = self.lock.and_then(|t| self.target_pos(t));
        if self.cam_hold.is_none() && !self.sailing {
            if let Some((lx, ly, _, _)) = lock_pos {
                tx += (lx - tx) * 0.32;
                ty += (ly - 24.0 - ty) * 0.32;
            }
        }
        if self.sailing && matches!(self.end.state, EP::Rise | EP::Ship | EP::Drain) {
            // der Holländer ist riesig: Blick zwischen eigenes Schiff und seinen Rumpf
            let (ex, ey) = (self.end.x, self.end.y - 200.0);
            tx += (ex - tx) * 0.4;
            ty += (ey - ty) * 0.45;
        }
        if let Some(bi) = self.boss.filter(|_| self.cam_hold.is_none()) {
            let b = &self.bosses[bi];
            if !b.dead() && !b.hidden {
                tx += (b.a.x - tx) * 0.3;
                ty += (b.a.y - ty) * 0.3;
            }
        }
        let k = (dt * if self.cam_hold.is_some() { 2.4 } else if self.sailing { 3.0 } else { 5.0 }).min(1.0);
        self.cam_f.0 += (tx - self.cam_f.0) * k;
        self.cam_f.1 += (ty - self.cam_f.1) * k;
        let (sx, sy) = if self.shake_k > 0.0 { (rr(-1.0, 1.0) * self.shake_k, rr(-1.0, 1.0) * self.shake_k) } else { (0.0, 0.0) };
        // gerichteter Kamerastoß: federt zurück
        let kd = (-dt * 13.0).exp();
        self.cam_kick = (self.cam_kick.0 * kd, self.cam_kick.1 * kd);
        self.cam = (self.cam_f.0 + sx + self.cam_kick.0, self.cam_f.1 + sy + self.cam_kick.1);
        frame.set_camera(self.cam.0, self.cam.1);
        // Schärfe folgt dem Blick: beim Anvisieren zwischen Spieler und Ziel
        let fy = if self.sailing {
            self.ship.hull.y
        } else if let Some((_, ly, _, _)) = lock_pos {
            self.player.a.y + (ly - self.player.a.y) * 0.4
        } else {
            self.player.a.y
        };
        frame.focus_y = Some(fy);
    }

    fn update_zone(&mut self, dt: f32) {
        let (x, y) = if self.sailing { (self.ship.hull.x, self.ship.hull.y) } else { (self.player.a.x, self.player.a.y) };
        let z = self.world.zone_at(x, y);
        let wild = if z == Zone::Wild { self.world.wild_at(x, y) } else { None };
        let tx = ((x / TS as f32) as i32).clamp(0, crate::world::MW - 1);
        let ty = ((y / TS as f32) as i32).clamp(0, crate::world::MH - 1);
        let ti = crate::world::idx(tx, ty);
        let on_island = !self.sailing || (self.world.zone[ti].is_some() && self.world.shore[ti] < 12);
        if z != self.zone_key || wild != self.wild_cur {
            self.zone_key = z;
            self.wild_cur = wild;
            self.zone_name = self.place_name();
            if !self.sailing || on_island {
                self.zone_t = 4.0;
                // zum ersten Mal hier: leise Glocken der Entdeckung
                let k = match wild {
                    Some(i) => self.world.wild[i].key.clone(),
                    None => z.def().key.to_string(),
                };
                if !self.save.explored.contains(&k) {
                    self.sfx("discover");
                }
            }
        }
        // Prolog: Dorf, Galgenweg und Spinnenschlund haben eigene Namen
        if z == Zone::Prolog && !self.sailing {
            let a = self.prolog_area_now();
            if a != self.prolog_area {
                self.prolog_area = a;
                self.zone_name = self.place_name();
                // in den Zwischensequenzen am Galgen und am Sarg kein Ortsname
                if !matches!(self.cutscene, Some(Cut::Gallows { .. }) | Some(Cut::Coffin { .. })) {
                    self.zone_t = 4.0;
                }
            }
        }
        // erkundet ist eine Insel erst, wenn man an ihr ist (nicht schon beim Vorbeisegeln weit draußen)
        if on_island {
            let k = match wild {
                Some(i) => self.world.wild[i].key.clone(),
                None => z.def().key.to_string(),
            };
            if !self.save.explored.contains(&k) {
                self.save.explored.push(k);
            }
        }
        // Seekarte: was man sieht, wird aufgedeckt
        if z != Zone::Prolog && chart_reveal(&mut self.save.chart, tx, ty, if self.sailing { 3 } else { 2 }) {
            self.chart_ver += 1;
        }
        self.zone_t = (self.zone_t - dt).max(0.0);
        let inside = !self.sailing && self.world.interior_at(x, y).is_some();
        let mut target = if inside {
            // die Kneipe des Prologs ist hell und warm, die Läden kerzenbeleuchtet
            env::env(if z == Zone::Prolog { "kneipe" } else { "innen" }, false)
        } else if let Some(Cut::Ferry { .. }) = self.cutscene {
            // Überfahrt der Särge: Regennacht auf See vor der Galgenfeste
            env::night(&env::env("kueste", true), 1.0)
        } else if let Some(Cut::Tide { t }) = self.cutscene {
            // die Letzte Flut: Zwielicht am Grund, Silber des befreiten Mondes, Morgengrauen
            tide::tide_env(t)
        } else if z == Zone::Ende {
            env::env(self.end.env_key(), false)
        } else if z == Zone::Prolog {
            // vom hellen Dorf durch die Dämmerung des Galgenwegs ins Dunkel des Spinnenschlunds;
            // nach dem Urteil der Ertrunkenen sinkt die Galgennacht über alles
            let mut e = env::mix(&env::env("prolog_dorf", false), &env::env("prolog", false), self.prolog_dark());
            // nach der Totenglocke zieht ein Sturm über den Galgenweg
            e.rain = e.rain.max(self.prolog_storm());
            let nk = match self.cutscene {
                Some(Cut::Gallows { t, .. }) => gallows::night_k(t),
                // die Galgennacht liegt über dem Galgenweg; im Spinnenschlund (am Sarg mit seinen
                // hellen Fackeln) gilt wieder dessen eigene Stimmung – der Wechsel fällt in den
                // schwarzen Sprung an den Sarg
                _ if self.gallows_night => {
                    let k = ((self.prolog_dark() - 0.8) / 0.2).clamp(0.0, 1.0);
                    1.0 - k * k * (3.0 - 2.0 * k)
                }
                _ => 0.0,
            };
            if nk > 0.0 {
                env::mix(&e, &env::env("galgen", false), nk)
            } else {
                e
            }
        } else {
            let key = self.env_key();
            let mut e = env::env(key, self.sailing && !on_island);
            // Welt nach jedem König: ist der König der Insel besiegt, klart ihr Himmel auf
            if let Some(k) = KINGS.iter().find(|k| k.zone == key).filter(|_| !(self.sailing && !on_island)) {
                if self.save.kings.get(k.key).copied().unwrap_or(false) {
                    e.rain *= 0.35;
                    e.snow *= 0.6;
                    e.ash *= 0.5;
                    e.fog_k *= 0.7;
                    e.rays *= 1.3;
                    e.sat *= 1.05;
                    e.ambient = e.ambient.map(|v| v * 1.08);
                }
            }
            e
        };
        // elementare Seegebiete: Stimmung zum Rand hin weich einblenden
        let mut sea = (0.0f32, "");
        if self.sailing && !on_island {
            for sr in crate::world::SEAS.iter() {
                let (cx, cy) = sr.center();
                let r = (sr.r * TS) as f32;
                let w = ((r * 1.2 - (x - cx).hypot(y - cy)) / (r * 0.5)).clamp(0.0, 1.0);
                if w > sea.0 {
                    sea = (w, sr.el);
                }
            }
        }
        if sea.0 > 0.0 {
            target = env::mix(&target, &env::sea_env(sea.1), sea.0);
        }
        // Tageszeit: draußen sinkt in der zweiten Tageshälfte die tiefe Nacht über die Stimmung
        if !inside {
            target = env::night(&target, self.look.night());
        }
        // Bosskampf: die Arena rückt zusammen
        let fighting = self.sea_boss.is_some() || self.boss.is_some_and(|bi| !self.bosses[bi].dead() && self.bosses[bi].state != BS::Dormant);
        if fighting {
            target = env::arena(&target, 1.0);
            // zweite Phase: die Arena verändert sich mit dem Element des Bosses
            if let Some(b) = self.boss.map(|bi| &self.bosses[bi]).filter(|b| b.phase >= 2 && !b.dead()) {
                match b.el {
                    "fire" => {
                        target.heat = target.heat.max(0.45);
                        target.ash = target.ash.max(0.8);
                    }
                    "ice" => target.snow = 1.0,
                    "wind" => {
                        target.rain = 1.0;
                        target.wind = 1.0;
                        if rnd() < dt * 0.25 {
                            self.lightning = 0.35;
                            self.sfx("crash");
                        }
                    }
                    "earth" => target.rain = target.rain.max(0.6),
                    _ => target.ash = target.ash.max(0.5),
                }
            }
        }
        self.sea_el = (sea.0 > 0.5).then_some(sea.1);
        if self.sea_el == Some("wind") && rnd() < dt * 0.12 {
            self.lightning = 0.3;
            self.sfx("crash");
        }
        self.env_cur = env::mix(&self.env_cur, &target, (dt * 1.5).min(1.0));
        // Kinobalken in erzählten Zwischensequenzen (nicht beim Reisen und an Türen)
        let story = matches!(self.cutscene, Some(Cut::Wake { .. } | Cut::Washed { .. } | Cut::Coffin { .. } | Cut::Summon { .. } | Cut::Whirl { .. } | Cut::Gallows { .. } | Cut::Tide { .. } | Cut::Ferry { .. } | Cut::Finale { .. } | Cut::Crossing { .. }));
        let intro = self.boss_intro_t > 0.0;
        self.look.base_zoom = if self.opt.near && !self.sailing && self.cutscene.is_none() { 1.22 } else { 1.0 };
        self.look.update(self.real_dt, &self.env_cur, inside, story, intro);
        let mut mood = if self.sailing { "sea" } else { self.place_music() };
        if self.sea_boss.is_some() {
            mood = "boss";
        }
        if let Some(bi) = self.boss {
            if !self.bosses[bi].dead() && self.bosses[bi].state != BS::Dormant {
                // bewusste Stille: beim Auftritt schweigt die Musik einen Atemzug lang
                mood = if self.boss_intro_t > 1.3 && self.bosses[bi].state == BS::Intro { "silence" } else { "boss" };
            }
        }
        if self.player.state == PS::Sit {
            mood = "fire";
        }
        if self.death_t.is_some() {
            mood = "death";
        }
        if let Some(Cut::Coffin { t, defeat, a, c, .. }) = self.cutscene {
            // erst Stille, dann der tiefe Gesang, wenn die Arme kommen
            mood = if t < coffin::plan(defeat, a, c).quiet { "silence" } else { "tiefe" };
        }
        if matches!(self.cutscene, Some(Cut::Gallows { .. })) {
            // am Galgen schweigt die Musik; man hört nur die Glocke, die Menge und die Spinne
            mood = "silence";
        }
        if let Some(Cut::Tide { t }) = self.cutscene {
            mood = tide::tide_music(t);
        }
        self.mood = mood;
    }

    fn update_boss_arena(&mut self) {
        // Prolog: betritt man das Revier der Spinne (vor ihrem Versteck in der Wand des Schlunds),
        // klettert sie herauf und greift an – unabhängig davon, wo der Sarg steht
        if self.save.prolog && !self.save.spider && !self.sailing && self.cutscene.is_none() {
            if let Some(si) = self.bosses.iter().position(|b| b.key == "spider") {
                let near = self.world.arenas.get("prolog").is_some_and(|a| ((self.player.a.x - a.x) / a.r).hypot((self.player.a.y - a.y) / a.ry) < 1.0);
                if self.bosses[si].state == BS::Dormant && near && self.player.state != PS::Dead {
                    self.boss_activate(si);
                    self.shake(8.0);
                }
            }
        }
        let mi = self.bosses.len() - 1;
        if self.bosses[mi].state == BS::Dormant && !self.save.end_won && self.end.state == EP::Seabed && !self.sailing {
            if let Some(a) = self.world.arenas.get("ende") {
                if ((self.player.a.x - a.x) / a.r).hypot((self.player.a.y - a.y) / a.ry) < 0.55 {
                    self.boss_activate(mi);
                }
            }
        }
    }

    // ---------------------------------------------------------------- Fokus und Interaktion
    fn interactables(&self) -> Vec<Focus> {
        let mut out = vec![];
        let s = &self.save;
        // nur was in Reichweite des Spielers liegt (spart jedes Bild Listen und Texte für die ganze Welt)
        let (px, py) = (self.player.a.x, self.player.a.y);
        let f = |x: f32, y: f32, h: f32, label: &str, act: Use, prop: Option<usize>| ((x - px).abs() < 90.0 && (y - py).abs() < 90.0).then(|| Focus { x, y, h, label: label.into(), act, prop });
        for (i, fi) in self.world.fires.iter().enumerate() {
            // das Säbelfeuer am Grund erscheint erst nach dem Sieg über Malakor
            if self.world.props[fi.prop].hidden {
                continue;
            }
            out.extend(f(fi.x, fi.y, 72.0, if s.lit_fires.contains(&fi.id) { "Rasten" } else { "Feuer entzünden" }, Use::Fire(i), Some(fi.prop)));
        }
        for (i, n) in self.npcs.iter().enumerate() {
            if self.npc_gone(i) || self.npc_mobbed(i) {
                continue;
            }
            // den Wirt erreicht man über den Tresen hinweg (Fokus vor der Theke)
            let fy = if n.def.id == "prologKeeper" { n.a.y + 40.0 } else { n.a.y };
            out.extend(f(n.a.x, fy, 72.0, "Sprechen", Use::Npc(i), None));
        }
        if let Some(si) = self.world.sin_statue {
            let p = &self.world.props[si];
            // an der Vorderkante des breiten Sockels (sonst reicht der Fokus von vorn nicht hin)
            out.extend(f(p.x, p.y + 26.0, 120.0, "Sündenstatue", Use::Sin, Some(si)));
        }
        for (i, it) in self.items.iter().enumerate() {
            out.extend(f(it.x, it.y, 40.0, "Aufheben", Use::Item(i), None));
        }
        for &ci in &self.world.chests {
            let p = &self.world.props[ci];
            if !p.open && !p.hidden {
                out.extend(f(p.x, p.y, 44.0, "Öffnen", Use::Chest(ci), Some(ci)));
            }
        }
        for (gi, g) in self.world.gates.iter().enumerate() {
            let k = king_for_zone(g.key);
            let bi = KINGS.iter().position(|x| x.key == k).unwrap_or(0);
            if !self.world.props[g.prop].hidden && !s.kings.get(k).copied().unwrap_or(false) && self.bosses[bi].state == BS::Dormant {
                out.extend(f(g.x, g.y + 16.0, 80.0, "Durch den Nebel schreiten", Use::Gate(gi), Some(g.prop)));
            }
        }
        for (si, sl) in self.world.slots.iter().enumerate() {
            if !s.mounted.get(sl.el).copied().unwrap_or(false) {
                out.extend(f(sl.x, sl.y, 60.0, if s.figureheads.get(sl.el).copied().unwrap_or(false) { "Galionsfigur anbringen" } else { "Ein leerer Bug" }, Use::Slot(si), Some(sl.prop)));
            }
        }
        for (i, d) in self.world.doors.iter().enumerate() {
            let label = if d.tavern { format!("Kneipe »{}« betreten", d.name) } else { format!("Laden in {} betreten", d.name) };
            out.extend(f(d.x, d.y, 40.0, &label, Use::Enter(i), None));
            out.extend(f(d.exit.0, d.exit.1, 40.0, "Hinausgehen", Use::Leave(i), None));
        }
        let ship_busy = self.ship.sinking.is_some() || matches!(self.cutscene, Some(Cut::Summon { .. }));
        for (di, d) in self.world.docks.iter().enumerate() {
            if ship_busy {
                continue;
            }
            // das Schiff ruht in der Tiefe: beim ersten Mal das Flaschenschiff ins Meer werfen,
            // danach an jedem Steg rufen
            let here = !self.ship.sunk && self.ship.depth <= 0.0 && (self.ship.hull.x - d.x).hypot(self.ship.hull.y - d.y) < 48.0;
            let (label, act) = if !s.ship_raised {
                if s.bottle {
                    ("Flaschenschiff ins Meer werfen", Use::Bottle(di))
                } else {
                    ("Ein verlassener Steg", Use::NoShip)
                }
            } else if here {
                ("An Bord gehen", Use::Board(di))
            } else {
                ("Rufe dein Schiff", Use::Call(di))
            };
            out.extend(f(d.px, d.py, 60.0, label, act, None));
        }
        if let Some(st) = &s.stain {
            out.extend(f(st.x, st.y, 36.0, "Perlen zurückholen", Use::Stain, None));
        }
        if s.prolog {
            // Fundstellen: Wasserfass (beliebig oft), Erinnerungen und Kokon (je einmal)
            for (k, &(x, y)) in self.world.prolog_lore.iter().enumerate() {
                if x <= 0.0 || (k > 0 && s.prolog_lore & (1 << k) != 0) {
                    continue;
                }
                let label = match k {
                    0 => "Ins Wasserfass sehen",
                    4 => "Den Kokon aufschneiden",
                    _ => "Sich erinnern",
                };
                out.extend(f(x, y - 8.0, 50.0, label, Use::Lore(k), None));
            }
            // Lenes Tuch (nach der Glocke) und das Rastfeuer am Galgenweg
            let (cx, cy) = self.world.prolog_cloth;
            if cx > 0.0 && s.prolog_lore & prolog::BELL != 0 && !s.items.contains_key("lenesCloth") {
                out.extend(f(cx, cy - 6.0, 40.0, "Ein nasses Tuch aufheben", Use::Quest(0), None));
            }
            if let Some((fi, fx, fy)) = self.world.prolog_rest {
                out.extend(f(fx, fy, 60.0, "Am Feuer rasten", Use::Quest(1), Some(fi)));
            }
            // der Sarg am Wasserfall: erst nach dem Sieg über die Spinne steigt man hinein
            if let Some(ci) = self.world.prolog_coffin_prop {
                let (x, y) = self.world.prolog_coffin;
                if self.world.props[ci].hidden {
                    return out;
                }
                let (label, act) = if s.spider { ("Sich in den Sarg legen", Use::Coffin) } else { ("Ein leerer Sarg", Use::CoffinEmpty) };
                // Fokus in der Sargmitte: von vorn, von der Seite und vom Kopfende erreichbar
                out.extend(f(x, y - 18.0, 58.0, label, act, Some(ci)));
            }
        }
        out
    }

    fn update_focus(&mut self) {
        let p = &self.player;
        let mut best: Option<Focus> = None;
        if !self.sailing && p.state != PS::Dead && self.cutscene.is_none() {
            let mut bd = 60.0;
            for it in self.interactables() {
                let d = (it.x - p.a.x).hypot((it.y - p.a.y) * 1.2);
                if d < bd {
                    bd = d;
                    best = Some(it);
                }
            }
        }
        // Maus-Hover: Umriss um Gegner, Gegenstände, NPCs
        let mut hover = Hover::None;
        let m = self.input.mouse_world;
        if self.input.mouse_moved && !self.input.using_touch {
            for t in self.hittables() {
                if let Some((x, y, r, by)) = self.target_pos(t) {
                    let h = (by * 2.2).max(40.0);
                    if m.x > x - r && m.x < x + r && m.y > y - h && m.y < y + 6.0 {
                        hover = Hover::T(t);
                        break;
                    }
                }
            }
            if hover == Hover::None {
                for (i, n) in self.npcs.iter().enumerate() {
                    if self.npc_gone(i) {
                        continue;
                    }
                    if (m.x - n.a.x).abs() < 18.0 && m.y > n.a.y - 64.0 && m.y < n.a.y + 4.0 {
                        hover = Hover::Npc(i);
                    }
                }
                for (i, it) in self.items.iter().enumerate() {
                    if (m.x - it.x).abs() < 16.0 && (m.y - it.y + 10.0).abs() < 16.0 {
                        hover = Hover::Item(i);
                    }
                }
                if self.sailing && (m.x - self.ship.hull.x).abs() < 60.0 && m.y > self.ship.hull.y - 110.0 && m.y < self.ship.hull.y + 10.0 {
                    hover = Hover::Ship;
                }
            }
        }
        if hover == Hover::None {
            if let Some(b) = &best {
                hover = match b.act {
                    Use::Npc(i) => Hover::Npc(i),
                    Use::Item(i) => Hover::Item(i),
                    _ => Hover::None,
                };
            }
        }
        self.hover = hover;
        self.focus = best;
    }

    pub fn interact(&mut self, art: &Art) {
        if let Some(f) = self.focus.clone() {
            match f.act {
                Use::Fire(i) => self.use_fire(i, art),
                Use::Npc(i) => self.talk(i),
                Use::Sin => self.sin_menu(),
                Use::Item(i) => self.pick_up(i),
                Use::Chest(ci) => self.open_chest(ci, art),
                Use::Gate(gi) => self.enter_gate(gi),
                Use::Slot(si) => self.use_slot(si),
                Use::Board(di) => self.board(di),
                Use::Call(di) => self.summon_ship(di, false),
                Use::Bottle(di) => self.summon_ship(di, true),
                Use::NoShip => self.ui.toast("Kein Schiff weit und breit. Nur das schwarze Wasser unter den Planken."),
                Use::Stain => self.take_stain(),
                Use::Enter(i) => self.cutscene = Some(Cut::Door { t: 0.0, door: i, enter: true, moved: false }),
                Use::Leave(i) => self.cutscene = Some(Cut::Door { t: 0.0, door: i, enter: false, moved: false }),
                Use::Coffin => self.start_coffin(false),
                Use::Lore(k) => self.prolog_lore(k),
                Use::Quest(0) => self.take_cloth(),
                Use::Quest(_) => self.prolog_rest_at(art),
                Use::CoffinEmpty => self.ui.toast("Ein leerer Sarg am Abgrund, der Deckel lehnt daneben. Noch lauert die Wächterin des Wrackzwingers."),
            }
        }
    }

    fn toggle_lock(&mut self) {
        if self.lock.is_some() {
            self.lock = None;
            return;
        }
        let (px, py) = (self.player.a.x, self.player.a.y);
        let mut best = None;
        let mut bd = 320.0;
        for t in self.hittables() {
            if let Some((x, y, _, _)) = self.target_pos(t) {
                let d = (x - px).hypot(y - py);
                if d < bd {
                    bd = d;
                    best = Some(t);
                }
            }
        }
        self.lock = best;
        if best.is_some() {
            self.sfx("lock");
        }
    }

    // ---------------------------------------------------------------- Tod
    pub fn player_died(&mut self) {
        if self.death_t.is_some() || matches!(self.cutscene, Some(Cut::Coffin { .. } | Cut::Gallows { .. } | Cut::Tide { .. })) {
            return;
        }
        self.player.state = PS::Dead;
        self.player.a.anim = "dead";
        self.player.a.frame = 0.0;
        self.sfx("death");
        self.save.deaths += 1;
        if self.save.prolog {
            // Tod durch Glockenhörige, den Gehenkten oder einen Sturz (29.11.): am Rastfeuer bzw.
            // am Tresen wieder zu sich kommen; nur im Kampf mit der Spinne und durch die Ertrunkenen
            // von Stillwasser endet der Prolog im Sarg
            let spider = self.spider_fighting();
            bevy::log::info!("Prolog: Tod (Spinne im Kampf {spider}, Dorf {}, Spinne erschlagen {})", self.folk_kill, self.save.spider);
            if !self.folk_kill && !spider && !self.save.spider {
                let sub = if self.save.prolog_quest & prolog::Q_REST != 0 { "Das Rastfeuer ruft dich zurück" } else { "… und erwachst wieder am Tresen" };
                self.ui.banner("DU BIST ERTRUNKEN", sub, "death", 3.0);
                self.lock = None;
                self.prolog_revive = true;
                self.death_t = Some(0.0);
                return;
            }
            // im Wrackzwinger holt sich die Spinne den Leichnam (kein Perlenfleck); der
            // Schriftzug steht nur kurz, damit man sieht, was sie tut
            if self.folk_kill {
                self.ui.banner("GERICHTET", "Die Ertrunkenen von Stillwasser", "death", 2.0);
            } else {
                self.ui.banner("DU BIST ERTRUNKEN", "", "death", 2.0);
            }
            self.lock = None;
            self.coffin_due = true;
            return;
        }
        // Versalzung: jeder Tod lagert Salz in den Adern ein
        self.save.salt = (self.save.salt + 1).min(5);
        let sub = format!("Salz in den Adern · −{} % Leben", self.save.salt * 5);
        self.ui.banner("DU BIST ERTRUNKEN", &sub, "death", 3.4);
        let (x, y) = (self.player.a.x, self.player.a.y);
        let safe = if !self.world.blocked(x, y, 4.0, false, None) && self.world.g((x / TS as f32) as i32, (y / TS as f32) as i32) != Mat::Abyss { (x, y) } else { self.last_safe };
        if self.save.inf_pearls.is_none() && !self.save.prolog {
            // der alte Fleck war noch nicht geholt: der alte Leichnam steht als Wiedergänger auf
            if let Some(old) = self.save.stain.take().filter(|o| o.pearls > 0) {
                self.save.revenant = Some(old);
            }
            self.save.stain = if self.save.pearls > 0 { Some(Stain { x: safe.0, y: safe.1, pearls: self.save.pearls }) } else { None };
            self.save.pearls = 0;
            self.pearl_shown = 0.0;
        }
        self.stain_t = 0.0;
        self.death_t = Some(0.0);
        self.lock = None;
    }
    /// Prolog vorbei (der Sarg wurde in die Tiefe gezogen): im Sarg am Galgenstrand erwachen, das
    /// Spiel beginnt.
    pub fn end_prolog(&mut self) {
        self.save.prolog = false;
        self.save.prolog_quest |= prolog::Q_FINALE;
        self.weaver = None;
        // Stillwasser liegt hinter einem: Feindschaft, Galgen und Galgennacht vergessen
        self.save.hostile.retain(|h| h != gallows::TOWN);
        self.world.hang_free = None;
        self.gallows_night = false;
        self.folk_kill = false;
        self.coffin_hop = 0.0;
        self.save.woke = false;
        self.save.last_fire = "kueste".into();
        if !self.save.lit_fires.iter().any(|f| f == "kueste") {
            self.save.lit_fires.push("kueste".into());
        }
        for b in self.bosses.iter_mut().filter(|b| b.key == "spider") {
            b.state = BS::Dead;
            b.hidden = true;
            b.cine = false;
            b.climb = 0.0;
        }
        self.boss = None;
        self.cam_hold = None;
        let d = derived(&self.save);
        self.player.hp = d.max_hp;
        self.player.st = d.max_st;
        self.player.mp = d.max_mp;
        self.player.flasks = self.save.flasks_max;
        self.player.phials = self.save.phials_max;
        self.player.state = PS::Free;
        self.player.a.anim = "idle";
        self.player.a.frame = 0.0;
        self.death_t = None;
        let (x, y) = self.world.wake_coffin;
        self.player.a.x = x;
        self.player.a.y = y + 20.0;
        self.player.hidden = true;
        self.cam_f = (x, y);
        self.last_safe = (x, y + 40.0);
        self.ui.fade = 1.0;
        self.zone_key = Zone::Kueste;
        self.wild_cur = None;
        self.zone_name = self.place_name();
        self.env_cur = env::env("kueste", false);
        self.fx.clear();
        self.start_ferry();
        self.persist(true);
    }
    pub fn ship_sunk(&mut self) {
        self.sailing = false;
        self.player.a.x = self.ship.hull.x;
        self.player.a.y = self.ship.hull.y;
        self.player.hp = 0.0;
        self.player_died();
        self.player.hidden = true;
    }
    fn respawn(&mut self, art: &Art) {
        self.reset_end();
        self.webs.clear();
        self.web_t = 0.0;
        self.death_t = None;
        self.ui.fade = 0.0;
        self.player.hidden = false;
        self.player.state = PS::Free;
        self.refresh = Some(true);
        let d = derived(&self.save);
        self.player.hp = d.max_hp;
        self.player.st = d.max_st;
        self.player.mp = d.max_mp;
        self.player.flasks = self.save.flasks_max;
        self.player.phials = self.save.phials_max;
        for b in self.bosses.iter_mut() {
            if !b.dead() {
                b.reset();
            }
        }
        self.boss = None;
        for b in self.world.dyn_blockers.iter_mut() {
            b.4 = false;
        }
        self.sync_exit_gate();
        self.spawn_all(art);
        self.ship.hp = self.ship.max_hp;
        if let Some(d) = self.world.docks.iter().find(|d| d.key == self.save.ship_dock).or(self.world.docks.first()).cloned() {
            self.ship.hull.x = d.x;
            self.ship.hull.y = d.y;
            self.ship.hull.h = d.heading;
            self.ship.hull.v = 0.0;
        }
        // das Schiff ruht wieder in der Tiefe, bis man es ruft
        self.ship.sunk = true;
        self.ship.sinking = None;
        self.ship.depth = 1.0;
        self.ship.wet = 0.0;
        self.sailing = false;
        let lf = self.save.last_fire.clone();
        self.place_at_fire(&lf, false);
        self.fx.clear();
        self.fx.px.play(Px::Respawn, self.player.a.x, self.player.a.y + 1.0).gain(1.1);
        if self.save.prolog {
            if std::mem::take(&mut self.prolog_revive) {
                // man erwacht auf der Dorfseite (Rastfeuer der Galgeninsel bzw. Tresen)
                self.save.prolog_quest &= !prolog::Q_ACROSS;
                let (x, y) = self.prolog_revive_at();
                self.player.a.x = x;
                self.player.a.y = y;
                self.player.a.face(0.0, 1.0);
                self.cam_f = (x, y);
                self.last_safe = (x, y);
                self.persist(true);
                return;
            }
            // Tod im Wrackzwinger: man erwacht im Sarg am Galgenstrand, das Spiel beginnt
            self.end_prolog();
            return;
        }
        self.persist(true);
    }
    fn take_stain(&mut self) {
        if let Some(st) = self.save.stain.take() {
            self.gain_pearls(st.pearls, Some((st.x, st.y)));
            self.ui.banner("Perlen zurückgeholt", "", "small", 2.0);
            self.persist(true);
        }
    }

    // ---------------------------------------------------------------- Feuer
    fn use_fire(&mut self, i: usize, art: &Art) {
        if let Some(bi) = self.boss {
            if !self.bosses[bi].dead() && self.bosses[bi].state != BS::Dormant {
                self.ui.toast("Nicht, während ein König wacht.");
                return;
            }
        }
        let f = self.world.fires[i].clone();
        if !self.save.lit_fires.contains(&f.id) {
            self.save.lit_fires.push(f.id.clone());
            self.world.props[f.prop].lit = true;
            self.sfx("kindle");
            self.ui.banner("SÄBELFEUER ENTZÜNDET", f.name, "big", 3.0);
            self.fx.rise("soul", f.x, f.y, 16, 28.0, None);
            self.fx.px.play(Px::Respawn, f.x, f.y + 2.0).scale(1.2).gain(1.2);
        }
        self.save.last_fire = f.id.clone();
        if self.save.prolog_quest & prolog::Q_FINALE != 0 {
            // das erste Feuer nach dem Prolog: die eigentliche Fahrt beginnt
            self.save.prolog_quest &= !prolog::Q_FINALE;
            self.timers.push((0.8, Timed::Banner(Zone::Kueste.def().name.to_uppercase(), "Ende des Prologs – deine Fahrt beginnt".into())));
        }
        self.player.state = PS::Sit;
        let (px, py) = (self.player.a.x, self.player.a.y);
        self.player.a.face(f.x - px, f.y - py);
        self.refresh = Some(true);
        let d = derived(&self.save);
        self.player.hp = d.max_hp;
        self.player.st = d.max_st;
        self.player.mp = d.max_mp;
        self.player.flasks = self.save.flasks_max;
        self.player.phials = self.save.phials_max;
        self.spawn_all(art);
        self.ship.hp = self.ship.max_hp;
        self.persist(true);
        self.rest_menu(i);
        // die Stimme im Wasser: das eigene Spiegelbild spricht am Feuer (sobald das Rastmenü zu ist)
        self.voice_q = Some(self.fire_voice());
    }

    /// Was das Spiegelbild am Feuer flüstert: es kennt Tode, Taten und Verschonte (wechselt je Rast)
    fn fire_voice(&self) -> String {
        let s = &self.save;
        let kings = s.figureheads.values().filter(|v| **v).count();
        let mut v: Vec<String> = Vec::new();
        if s.end_won {
            v.push("… der Mond liegt wieder im Wasser. Hörst du die Gezeiten …?".into());
        } else if kings >= 4 {
            v.push("… die Throne sind besetzt. Der Strudel wartet auf dich …".into());
        } else if kings > 0 {
            v.push(format!("… noch {} Könige. Ihre Eide wiegen schwerer als ihre Kronen …", 4 - kings));
        } else {
            v.push("… vier Könige halten fest, was nicht ihnen gehört …".into());
        }
        if s.deaths >= 10 {
            v.push("… so oft schon zurückgekehrt. Die See wird müde, dich herzugeben …".into());
        } else if s.deaths > 0 {
            v.push("… das Wasser in deiner Lunge erinnert sich an jeden Tod …".into());
        }
        if s.salt > 0 {
            v.push("… Salz in deinen Adern. Erst das Blut eines Königs wäscht es fort …".into());
        }
        if s.spider {
            v.push("… die Weberin ist tot. Wer trägt die Ertrunkenen jetzt heim …?".into());
        } else {
            v.push("… irgendwo spinnt die Weberin. Sie hat dich nicht vergessen …".into());
        }
        if !s.hostile.is_empty() {
            v.push("… Blut an der Klinge. Auch die Lebenden zählen, die dich nicht kennen …".into());
        }
        if s.ng > 0 {
            v.push("… schon wieder hier. Die Flut kennt deinen Namen …".into());
        }
        let k = (s.lit_fires.len() + s.deaths as usize + (self.t * 0.37) as usize) % v.len();
        v.swap_remove(k)
    }
    fn rest_menu(&mut self, i: usize) {
        let name = self.world.fires[i].name;
        self.ui.open_list(
            name,
            vec![entry("Reisen", "", "Zu einem anderen entzündeten Säbelfeuer.", false, Cmd::TravelMenu(i)), entry("Steuerung", "", "Alle Tasten auf einen Blick.", false, Cmd::Legend), entry("Aufstehen", "", "Weiter.", false, Cmd::Stand)],
            Cmd::Stand,
            true,
            false,
        );
    }
    fn travel_menu(&mut self, from: usize) {
        let items = self
            .world
            .fires
            .iter()
            .enumerate()
            .filter(|(_, f)| self.save.lit_fires.contains(&f.id))
            .map(|(i, f)| entry(f.name, if i == from { "hier" } else { f.isle.split(' ').next().unwrap_or("") }, f.isle, i == from, Cmd::TravelTo(i)))
            .collect();
        self.ui.open_list("Reisen", items, Cmd::RestMenu(from), true, false);
    }

    // ---------------------------------------------------------------- Befehle aus Menüs und Dialogen
    pub fn run(&mut self, c: Cmd, art: &Art) {
        match c {
            Cmd::None => {}
            Cmd::EndTalk => self.end_talk(),
            Cmd::Talk(i) => self.talk(i),
            Cmd::TalkPages(p) => {
                let name = self.talk_to.map(|i| self.npcs[i].def.name).unwrap_or("");
                let back = self.talk_to.map(Cmd::Talk).unwrap_or(Cmd::EndTalk);
                self.ui.open_dialog(name, p, vec![ch("Weiter", back), ch("Lebewohl", Cmd::EndTalk)]);
            }
            Cmd::Recruit(el) => self.recruit(el),
            Cmd::LevelMenu => self.level_menu(),
            Cmd::LevelStat(i) => self.level_stat(i),
            Cmd::UpgradeWeapon => self.upgrade_weapon(),
            Cmd::WeaponShop => self.weapon_shop(),
            Cmd::BuyWeapon(i) => self.buy_weapon(i),
            Cmd::Shop => {
                self.shop_id = None;
                self.shop();
            }
            Cmd::ShopAt(id) => self.shop_at(id),
            Cmd::TakeBottle => self.take_bottle(),
            Cmd::Ferry => self.start_crossing(),
            Cmd::Gift(k) => {
                self.end_talk();
                self.weaver_gift(k);
            }
            Cmd::Atone(k) => self.atone(k),
            Cmd::Buy(w, p) => self.buy(w, p),
            Cmd::RestMenu(i) => self.rest_menu(i),
            Cmd::TravelMenu(i) => self.travel_menu(i),
            Cmd::TravelTo(i) => {
                self.ui.list = None;
                self.cutscene = Some(Cut::Travel { t: 0.0, fire: i, moved: false });
                let _ = art;
            }
            Cmd::Stand => {
                self.ui.list = None;
                self.player.state = PS::Free;
            }
            Cmd::Legend => {
                self.ui.list = None;
                self.ui.legend_open = true;
                if self.player.state == PS::Sit {
                    self.player.state = PS::Free;
                }
            }
            Cmd::Map => {
                self.ui.list = None;
                self.ui.map_open = true;
            }
            Cmd::Close => self.ui.list = None,
            Cmd::Pause => self.pause_menu(),
            Cmd::Stats => self.stats_view(),
            Cmd::Progress => self.progress_view(),
            Cmd::Debug => self.debug_menu(),
            Cmd::DebugGive(kind, el) => self.debug_give(kind, el),
            Cmd::ShipMenu => {
                let items = ship_entries(&self.save);
                self.ui.open_list("Schiffsmeister", items, Cmd::EndTalk, true, false);
            }
            Cmd::ShipUp(i) => {
                let lvl = ship_level(&self.save, i);
                let cost = ship_up_cost(lvl);
                if lvl < SHIP_MAX && self.save.pearls >= cost {
                    self.save.pearls -= cost;
                    match i {
                        0 => self.save.ship_speed += 1,
                        1 => {
                            self.save.ship_def += 1;
                            self.ship.max_hp = ship_hull(self.save.ship_def);
                            self.ship.hp = self.ship.max_hp;
                        }
                        _ => self.save.ship_atk += 1,
                    }
                    self.sfx("level");
                    self.ui.toast(&format!("{} +{}", SHIP_UPS[i].0, lvl + 1));
                    self.persist(true);
                }
                let items = ship_entries(&self.save);
                self.ui.open_list("Schiffsmeister", items, Cmd::EndTalk, true, false);
            }
            Cmd::NewGamePlus => {
                self.new_game_plus();
            }
            Cmd::Cheat => {
                if let Some(old) = self.save.inf_pearls.take() {
                    self.save.pearls = old;
                    self.pearl_shown = old as f32;
                    self.ui.toast("Unendlich Perlen: aus");
                } else {
                    self.save.inf_pearls = Some(self.save.pearls);
                    self.save.pearls = INF_PEARLS;
                    self.ui.toast("Unendlich Perlen: an");
                }
                self.persist(true);
                self.pause_menu();
            }
            Cmd::Options => {
                self.ui.list = None;
                self.open_options = true;
            }
            Cmd::ToTitle => {
                self.ui.list = None;
                self.persist(true);
                self.to_title = true;
            }
        }
    }

    pub fn talk(&mut self, i: usize) {
        self.talk_to = Some(i);
        self.player.state = PS::Talk;
        let (nx, ny) = (self.npcs[i].a.x, self.npcs[i].a.y);
        let (px, py) = (self.player.a.x, self.player.a.y);
        self.player.a.face(nx - px, ny - py);
        let sc = dialog_for(self, i);
        let name = self.npcs[i].def.name;
        self.ui.open_dialog(name, sc.pages, sc.choices);
        self.sfx("click");
    }
    pub fn end_talk(&mut self) {
        self.talk_to = None;
        self.ui.dialog = None;
        self.ui.list = None;
        if self.player.state == PS::Talk {
            self.player.state = PS::Free;
        }
    }
    fn recruit(&mut self, el: &'static str) {
        if !self.save.crew.iter().any(|c| c == el) {
            self.save.crew.push(el.into());
        }
        let c = crew(el);
        self.ui.banner("Neue Crew", &format!("{} · Shanty „{}“", c.name, c.song_name), "big", 3.0);
        self.sfx("level");
        self.move_crew_to_hub();
        self.end_talk();
        self.persist(true);
    }
    fn move_crew_to_hub(&mut self) {
        let spots = self.world.crew_spots.clone();
        for (i, el) in self.save.crew.clone().iter().enumerate() {
            let ce = crew(el).el;
            if let Some(n) = self.npcs.iter_mut().find(|n| n.def.crew == Some(ce)) {
                if let Some(&(x, y)) = spots.get(i) {
                    n.a.x = x;
                    n.a.y = y;
                    n.def.sit = true;
                }
            }
        }
    }
    fn level_menu(&mut self) {
        let s = &self.save;
        let title = format!("Stufe {} · nächste {} Perlen · du hast {}", s.level, level_cost(s.level), pearl_str(s));
        self.ui.open_list(&title, level_entries(s), Cmd::EndTalk, true, true);
    }
    fn level_stat(&mut self, i: usize) {
        let cost = level_cost(self.save.level);
        if self.save.pearls < cost {
            return;
        }
        self.save.pearls -= cost;
        self.save.level += 1;
        self.save.stats.inc(STAT_KEYS[i]);
        self.player.d = derived(&self.save);
        self.player.hp = self.player.d.max_hp;
        self.refresh = Some(false);
        self.sfx("level");
        let (x, y) = (self.player.a.x, self.player.a.y);
        self.fx.rise("soul", x, y, 10, 28.0, None);
        self.fx.px.play(Px::Heal, x, y + 1.0).tint([170, 255, 230, 255]).front(4.0);
        let sel = self.ui.list.as_ref().map(|l| l.sel).unwrap_or(0);
        self.level_menu();
        if let Some(l) = self.ui.list.as_mut() {
            l.sel = sel;
        }
        self.persist(true);
    }
    fn upgrade_weapon(&mut self) {
        let lvl = self.save.weapon_level;
        if lvl >= 5 {
            return;
        }
        let (p, sh) = upgrade_cost(lvl);
        if self.save.pearls < p || self.save.shards < sh {
            self.ui.toast(&format!("Du brauchst {p} Perlen und {sh} Gezeitensplitter."));
            self.end_talk();
            return;
        }
        self.save.pearls -= p;
        self.save.shards -= sh;
        self.save.weapon_level = lvl + 1;
        self.refresh = Some(false);
        self.sfx("chest");
        self.shake(4.0);
        let n = format!("{} +{}", weapon(&self.save.weapon).name, self.save.weapon_level);
        self.ui.banner(&n, "Gehärtet im Feuer des Ambosses", "big", 2.5);
        self.end_talk();
        self.persist(true);
    }
    fn weapon_shop(&mut self) {
        let t = format!("Waffen · {} Perlen", pearl_str(&self.save));
        let sel = self.ui.list.as_ref().map(|l| l.sel);
        self.ui.open_list(&t, weapon_entries(&self.save), Cmd::EndTalk, true, true);
        if let (Some(s), Some(l)) = (sel, self.ui.list.as_mut()) {
            l.sel = s.min(l.items.len() - 1);
        }
    }
    fn buy_weapon(&mut self, i: usize) {
        let w = &WEAPONS[i];
        if !self.save.owned.iter().any(|o| o == w.key) {
            if self.save.pearls < w.price as i64 {
                return;
            }
            self.save.pearls -= w.price as i64;
            self.save.owned.push(w.key.into());
            self.sfx("pearls");
        }
        self.save.weapon = w.key.into();
        self.refresh = Some(false);
        self.weapon_shop();
        self.persist(true);
    }
    fn shop(&mut self) {
        let t = format!("Handeln · {} Perlen", pearl_str(&self.save));
        let sel = self.ui.list.as_ref().map(|l| l.sel);
        self.ui.open_list(&t, shop_entries(&self.save), Cmd::EndTalk, true, true);
        if let (Some(s), Some(l)) = (sel, self.ui.list.as_mut()) {
            l.sel = s.min(l.items.len() - 1);
        }
    }
    fn buy(&mut self, what: &str, price: i64) {
        if self.save.pearls < price {
            return;
        }
        self.save.pearls -= price;
        match what {
            "bullets" => self.save.bullets += 6,
            "bombs" => self.save.bombs += 3,
            "phial" => {
                self.save.phials_max += 1;
                self.player.phials += 1;
            }
            _ => {
                let k: &'static str = ITEMS.iter().find(|i| i.key == what).map(|i| i.key).unwrap_or("pearls");
                self.give_item(k);
            }
        }
        self.sfx("pearls");
        match self.shop_id {
            Some(id) => self.shop_at(id),
            None => self.shop(),
        }
        self.persist(true);
    }
    /// Laden eines Siedlungshändlers: Inselwaren, die es nirgends sonst gibt.
    fn shop_at(&mut self, id: &'static str) {
        self.shop_id = Some(id);
        let d = shop_def(id);
        let s = &self.save;
        let owned = |k: &str| s.items.contains_key(k) || (k == "fireball" && s.spells.iter().any(|x| x == "fireball"));
        let items = d
            .goods
            .iter()
            .map(|&(k, p, once)| {
                let it = item(k);
                let label = match k {
                    "bullets" => "Bleikugeln ×6".to_string(),
                    "bombs" => "Pulverbomben ×3".to_string(),
                    _ => it.name.to_string(),
                };
                let sold = once && owned(k) || (k == "phial" && s.phials_max >= 4);
                entry(&label, &if sold { "ausverkauft".to_string() } else { p.to_string() }, &format!("{} {}", it.desc, it.lore), sold || s.pearls < p, Cmd::Buy(k, p))
            })
            .collect();
        let t = format!("{} · {} · {} Perlen", d.name, d.town, pearl_str(s));
        let sel = self.ui.list.as_ref().map(|l| l.sel);
        self.ui.open_list(&t, items, Cmd::EndTalk, true, true);
        if let (Some(s), Some(l)) = (sel, self.ui.list.as_mut()) {
            l.sel = s.min(l.items.len() - 1);
        }
    }

    // ---------------------------------------------------------------- Gegenstände, Truhen, Buge
    fn pick_up(&mut self, i: usize) {
        let it = self.items.remove(i);
        self.fx.px.play(Px::Collect, it.x, it.y).z(12.0).front(2.0);
        self.save.picked.push(it.id.clone());
        self.give_item(it.item);
        self.persist(true);
    }
    pub fn give_item(&mut self, id: &str) {
        let s = &mut self.save;
        let it = item(id);
        self.sfx_q.push("chest");
        match id {
            "pearls" => {
                let n = 300 + (rnd() * 400.0) as i64;
                self.gain_pearls(n, None);
                self.ui.banner(it.name, &format!("{n} Perlen"), "small", 2.2);
                return;
            }
            "rum" => {
                s.flasks_max += 1;
                self.player.flasks += 1;
            }
            "phial" => {
                s.phials_max += 1;
                self.player.phials += 1;
            }
            "bullets" => s.bullets += 6,
            "bombs" => s.bombs += 3,
            "soulflower" | "shard" => s.shards += 1,
            "glowRum" | "weaverThread" => {
                s.flasks_max += 1;
                s.items.insert(id.into(), true);
                self.player.flasks += 1;
            }
            "stormCompass" => {
                s.ship_speed = (s.ship_speed + 1).min(SHIP_MAX);
                s.items.insert(id.into(), true);
            }
            "fireball" => {
                if !s.spells.iter().any(|x| x == "fireball") {
                    s.spells.push("fireball".into());
                }
                s.spell = s.spells.iter().position(|x| x == "fireball").unwrap_or(0);
            }
            _ => {
                s.items.insert(id.into(), true);
            }
        }
        self.refresh = Some(false);
        self.ui.banner(it.name, it.desc, "big", 3.0);
        // danach die Überlieferung als leiser Gedanke
        self.timers.push((2.6, Timed::Whisper(it.lore.to_string())));
    }
    fn open_chest(&mut self, ci: usize, art: &Art) {
        let (x, y, id, loot, mimic) = {
            let p = &mut self.world.props[ci];
            p.open = true;
            (p.x, p.y, p.chest_id.clone().unwrap_or_default(), p.loot.clone().unwrap_or_else(|| "pearls".into()), p.mimic.clone())
        };
        self.save.chests.push(id);
        if let Some(m) = mimic {
            // die Truhe beißt zurück
            let kind: &'static str = self.edefs.iter().find(|d| d.key == m).map(|d| d.key).unwrap_or("mimicChest");
            let sp = Spawn { kind, x, y: y + 4.0, elite: false, lvl: 0 };
            let mut e = self.make_enemy(&sp, art);
            e.state = ES::Chase;
            self.enemies.push(e);
            self.world.props[ci].hidden = true;
            self.sfx("roar");
            self.ui.toast("Die Truhe lebt!");
            self.shake(6.0);
        } else {
            self.fx.px.play(Px::Collect, x, y).z(16.0).tint([255, 220, 150, 255]).front(2.0);
            let l: &'static str = ITEMS.iter().find(|i| i.key == loot).map(|i| i.key).unwrap_or("pearls");
            self.give_item(l);
        }
        self.persist(true);
    }
    fn apply_slot(&mut self, si: usize) {
        let sl = self.world.slots[si].clone();
        if self.save.mounted.get(sl.el).copied().unwrap_or(false) {
            self.world.props[sl.prop].kind = format!("figurehead_{}", sl.el);
        }
    }
    /// Ein besiegter König oder Seeboss spült das Salz aus den Adern (Versalzung, siehe `Save::salt`)
    pub fn cleanse_salt(&mut self) {
        if self.save.salt > 0 {
            self.save.salt = 0;
            self.refresh = Some(false);
            self.timers.push((3.6, Timed::Whisper("… das Salz weicht aus deinen Adern. Du atmest wieder ganz …".into())));
        }
    }

    fn use_slot(&mut self, si: usize) {
        let sl = self.world.slots[si].clone();
        if !self.save.figureheads.get(sl.el).copied().unwrap_or(false) {
            let n = el_name(sl.el);
            self.ui.toast(&format!("Hier fehlt die Galionsfigur {}.", if n == "Tiefe" { "der Tiefe".to_string() } else { format!("des {n}s") }));
            return;
        }
        let first = !self.save.mounted.get(sl.el).copied().unwrap_or(false);
        self.save.mounted.insert(sl.el.into(), true);
        self.apply_slot(si);
        self.fx.rise("soul", sl.x, sl.y, 20, 40.0, None);
        self.fx.px.play(Px::Respawn, sl.x, sl.y + 2.0).scale(1.3).gain(1.2);
        self.sfx("kindle");
        self.flash([0.4, 1.0, 0.85], 0.4);
        let n = ["fire", "ice", "wind", "earth"].iter().filter(|e| self.save.mounted.get(**e).copied().unwrap_or(false)).count();
        self.ui.banner("Galionsfigur angebracht", &format!("{n} von 4"), "big", 3.0);
        if first {
            // Die Galionsfigur erinnert sich an den Eid ihres Königs (die vier Eide)
            let mut pages: Vec<String> = oath_pages(sl.el).iter().map(|s| s.to_string()).collect();
            if n == 4 {
                pages.push("Vier Eide, eine Stimme. Wer bot den Königen das Nicht-Ertrinken an? Einer, der selbst nicht hinüber wollte …".into());
            }
            self.ui.open_dialog("Erinnerung der Galionsfigur", pages, vec![ch("Schweigen", Cmd::EndTalk)]);
        }
        self.check_whirl();
        self.persist(true);
    }
    /// Throne voll und alle vier Bossschiffe im See: der Strudel öffnet sich.
    pub fn whirl_ready(&self) -> bool {
        let s = &self.save;
        ["fire", "ice", "wind", "earth"].iter().all(|e| s.mounted.get(*e).copied().unwrap_or(false) && s.sea_kings.get(*e).copied().unwrap_or(false))
    }
    /// Lebendige Welt: Fußspuren und Staub unter dem Spieler, Rauch aus den Schornsteinen.
    fn update_life(&mut self, dt: f32, art: &Art) {
        // Schritte: Spuren in Sand, Schnee, Asche und Schlamm, Staub auf Wegen
        let (x, y) = (self.player.a.x, self.player.a.y);
        let moved = (x - self.last_pos.0).hypot(y - self.last_pos.1);
        self.last_pos = (x, y);
        if !self.sailing && !self.player.hidden && moved > 0.4 && moved < 20.0 {
            self.step_t -= dt;
            if self.step_t <= 0.0 {
                self.step_t = 0.26;
                let g = self.world.g((x / TS as f32) as i32, (y / TS as f32) as i32);
                let side = if (self.t * 3.85) as i32 % 2 == 0 { -3.0 } else { 3.0 };
                let (px, py) = (x + side * self.player.a.fy.abs().max(0.3), y + side * self.player.a.fx.abs() * 0.5);
                let print = match g {
                    Mat::Sand => Some([96, 76, 52, 120]),
                    Mat::Snow => Some([120, 140, 176, 150]),
                    Mat::Ash | Mat::Hex => Some([34, 28, 30, 120]),
                    Mat::Mud | Mat::Moss => Some([40, 32, 24, 140]),
                    _ => None,
                };
                if let Some(c) = print {
                    if self.fx.prints.len() < 160 {
                        self.fx.prints.push((px, py, 7.0, c));
                    }
                }
                let puff = match g {
                    Mat::Dirt | Mat::Sand | Mat::Ash | Mat::Hex => Some(if g == Mat::Ash || g == Mat::Hex { [0.3, 0.27, 0.27, 0.6] } else { [0.62, 0.54, 0.42, 0.5] }),
                    Mat::Snow => Some([0.9, 0.94, 1.0, 0.6]),
                    Mat::Mud => Some([0.25, 0.32, 0.22, 0.6]),
                    _ => None,
                };
                if let Some(col) = puff {
                    for _ in 0..2 {
                        self.fx.p(P { x: px + rr(-3.0, 3.0), y: py, z: 1.0, vx: rr(-14.0, 14.0), vz: 10.0 + rnd() * 12.0, g: 30.0, life: 0.5, col, size: 2.0, drag: 2.0, ..Default::default() });
                    }
                }
                // nasser Boden: jeder Schritt spritzt
                if self.look.wet > 0.35 && self.world.interior_at(x, y).is_none() {
                    for _ in 0..3 {
                        self.fx.p(P { x: px + rr(-2.0, 2.0), y: py, z: 1.0, vx: rr(-18.0, 18.0), vy: rr(-6.0, 6.0), vz: 24.0 + rnd() * 20.0, g: 260.0, life: 0.35, col: [0.7, 0.78, 0.84, 0.7], size: 1.0, ..Default::default() });
                    }
                    self.fx.drops.push((px, py, 0.05));
                }
            }
        }
        // Schornsteine der Häuser in der Nähe rauchen
        let (cx, cy) = self.cam_f;
        if rnd() < dt * 8.0 {
            for &pi in &self.world.chimneys {
                let p = &self.world.props[pi];
                if p.hidden {
                    continue;
                }
                if (p.x - cx).abs() > 700.0 || (p.y - cy).abs() > 500.0 || rnd() > 0.35 {
                    continue;
                }
                let Some(d) = art.prop(&p.kind) else { continue };
                let (w, h) = (d.spr.w as f32, d.spr.h as f32);
                let side = if p.flip { 1.0 } else { -1.0 };
                let (sx, sz) = (p.x + side * w * 0.22, h * 0.86);
                self.fx.p(P { x: sx + rr(-2.0, 2.0), y: p.y - 2.0, z: sz, vx: 8.0 + rnd() * 8.0, vz: 16.0 + rnd() * 10.0, life: 4.5, col: [0.32, 0.31, 0.33, 0.55], size: 5.0 + rnd() * 3.0, wobble: 6.0, drag: 0.2, ..Default::default() });
            }
        }
    }
    /// Glut und Rauch über den brennenden Bossschiffen im See der Glutwacht.
    fn update_hub_wrecks(&mut self, dt: f32) {
        let (cx, cy) = self.cam_f;
        for i in 0..self.world.hub_wrecks.len() {
            let w = &self.world.hub_wrecks[i];
            if !self.save.sea_kings.get(w.el).copied().unwrap_or(false) || (w.x - cx).abs() > 900.0 || (w.y - cy).abs() > 700.0 {
                continue;
            }
            let (x, y, fx, fy) = (w.x, w.y, w.h.sin(), -w.h.cos() * 0.62);
            if rnd() < dt * 9.0 {
                let a = rr(-0.8, 0.8) * 170.0;
                self.fx.p(P { x: x + fx * a + rr(-10.0, 10.0), y: y + fy * a, z: 40.0 + rnd() * 60.0, vx: rr(-10.0, 25.0), vz: 50.0 + rnd() * 60.0, life: 2.4, col: c::EMBER, glow: 1.2, wobble: 14.0, ..Default::default() });
            }
        }
    }
    /// Galgenfeste: der Nebel im Hafentor sperrt, bis der Skelettkapitän erlöst ist
    pub fn sync_exit_gate(&mut self) {
        let Some((p, x, y)) = self.world.exit_gate else { return };
        // alte Spielstände mit Flaschenschiff nie einsperren
        let open = self.save.bottle || self.save.ship_raised || self.save.kings.get("captain").copied().unwrap_or(false);
        self.world.props[p].hidden = open;
        let n = self.world.gates.len();
        self.world.dyn_blockers.truncate(n);
        self.world.dyn_blockers.push((x - 52.0, y - 30.0, x + 52.0, y + 34.0, !open));
    }
    pub(crate) fn check_whirl(&mut self) {
        if !self.whirlpool_open && self.whirl_ready() {
            self.whirlpool_open = true;
            self.timers.push((3.2, Timed::Whirl));
        }
    }
    // ---------------------------------------------------------------- Bosse
    fn enter_gate(&mut self, gi: usize) {
        let g = self.world.gates[gi].clone();
        self.player.a.x = g.x - g.dir.0 as f32 * 100.0;
        self.player.a.y = g.y - g.dir.1 as f32 * 100.0;
        if let Some(b) = self.world.dyn_blockers.get_mut(gi) {
            b.4 = true;
        }
        let k = king_for_zone(g.key);
        let bi = self.bosses.iter().position(|b| b.key == k).unwrap_or(0);
        self.sfx("fog");
        self.boss_activate(bi);
    }
    /// Neue Fahrt (NG+): Charakter, Ausrüstung, Schiff und Crew bleiben, Könige, Seebosse und
    /// der Endkampf beginnen von vorn, Gegner werden stärker.
    fn new_game_plus(&mut self) {
        let s = &mut self.save;
        s.ng += 1;
        s.kings.clear();
        s.figureheads.clear();
        s.mounted.clear();
        s.sea_kings.clear();
        s.end_won = false;
        s.end_naval = false;
        s.stain = None;
        s.last_fire = "kueste".into();
        s.ship_dock = "kueste".into();
        self.ui.dialog = None;
        self.persist(true);
        self.restart = true;
    }

    // ---------------------------------------------------------------- Segeln
    /// Testlauf: mit dem Schiff am Ende der Welt ankommen (Seeschlacht gegen die Letzte Fahrt).
    pub fn debug_end(&mut self) {
        self.debug_board();
        let (ex, ey) = self.world.end_arrive;
        self.ship.hull.x = ex;
        self.ship.hull.y = ey;
        self.ship.hull.h = std::f32::consts::FRAC_PI_2;
        self.cam_f = (ex, ey);
    }
    /// Testlauf `&slay`: den eben gerufenen Boss sofort besiegen.
    pub fn debug_slay(&mut self, key: &str) {
        if let Some(i) = self.bosses.iter().position(|b| b.key == key) {
            self.bosses[i].state = BS::Idle;
            let hp = self.bosses[i].hp;
            self.hurt_boss(i, hp + 1.0);
        }
    }

    pub fn debug_boss(&mut self, key: &str, phase2: bool) {
        if key == "mega" {
            self.save.end_naval = true;
            self.world.drain_end();
            self.world.tide = Some(endboss::TIDE_DRY);
            self.world_dirty = true;
            self.end.state = EP::Seabed;
        }
        let bi = if key == "mega" { self.bosses.len() - 1 } else { self.bosses.iter().position(|b| b.key == key).unwrap_or(0) };
        let zone = if key == "mega" { "ende" } else if key == "captain" { "kueste" } else { KINGS[bi.min(3)].zone };
        if let Some(a) = self.world.arenas.get(zone).cloned() {
            self.player.a.x = a.x - 120.0;
            self.player.a.y = a.y + 40.0;
            self.cam_f = (self.player.a.x, self.player.a.y);
            self.boss_activate(bi);
            if phase2 {
                // gleich in der zweiten Gestalt beginnen
                let b = &mut self.bosses[bi];
                b.phase = 2;
                b.hp = b.max_hp * 0.49;
                if !b.mega {
                    b.set_body(false);
                    b.name = king(b.key).monster.into();
                } else {
                    // gleich als Knochenkraken
                    b.set_body(false);
                    b.name = MEGA_NAME2.into();
                    b.el = "bone";
                    b.max_hp = MEGA_HP2;
                    b.hp = b.max_hp;
                }
            }
        }
    }
    /// Testansicht: jeden Gegnertyp schlafend in Reihen neben dem Spieler aufstellen.
    pub fn debug_zoo(&mut self, art: &Art) {
        let (px, py) = (self.player.a.x, self.player.a.y);
        let keys: Vec<&'static str> = self.edefs.iter().map(|d| d.key).collect();
        for (i, k) in keys.iter().enumerate() {
            // Raster um den Spieler; die Mitte bleibt frei
            let cell = if i >= 14 { i + 1 } else { i };
            let (cx, cy) = ((cell % 6) as f32 - 2.5, (cell / 6) as f32 - 2.0);
            let sp = Spawn { kind: k, x: px + cx * 130.0, y: py + cy * 105.0 + 30.0, elite: false, lvl: 0 };
            let mut e = self.make_enemy(&sp, art);
            e.state = ES::Lurk;
            e.a.fy = 1.0;
            e.a.fx = 0.0;
            self.enemies.push(e);
        }
    }
    /// Testansicht auf See: Haie, beide Geisterschiffe und der Kraken nahe am Schiff.
    pub fn debug_sea_zoo(&mut self) {
        let (sx, sy) = (self.ship.hull.x, self.ship.hull.y);
        for (i, s) in self.sharks.iter_mut().take(3).enumerate() {
            s.x = sx - 140.0 + i as f32 * 140.0;
            s.y = sy + 110.0;
            s.home = (s.x, s.y);
        }
        for (i, g) in self.ghosts.iter_mut().take(2).enumerate() {
            g.hull.x = sx - 260.0 + i as f32 * 520.0;
            g.hull.y = sy - 40.0;
        }
        self.kraken.home = (sx, sy - 160.0);
        // je ein Seeungeheuer jeder Art im Kreis ums Schiff
        let kinds = [SK::Serpent, SK::Eel, SK::Squid, SK::Jelly, SK::Ray, SK::Angler, SK::Bones, SK::Turtle, SK::Wyvern, SK::BigShark];
        for (j, k) in kinds.iter().enumerate() {
            if let Some(m) = self.seamons.iter_mut().find(|m| m.k == *k && !m.dead()) {
                let a = j as f32 / kinds.len() as f32 * std::f32::consts::TAU;
                m.x = sx + a.cos() * 360.0;
                m.y = sy + a.sin() * 260.0;
                m.home = (m.x, m.y);
                m.st = MS::Rise;
            }
        }
    }
    pub fn debug_board(&mut self) {
        let (px, py) = (self.player.a.x, self.player.a.y);
        let di = (0..self.world.docks.len()).min_by(|a, b| {
            let da = (self.world.docks[*a].px - px).hypot(self.world.docks[*a].py - py);
            let db = (self.world.docks[*b].px - px).hypot(self.world.docks[*b].py - py);
            da.partial_cmp(&db).unwrap()
        });
        if let Some(di) = di {
            self.place_ship(di);
            self.save.ship_raised = true;
            self.board(di);
            self.cam_f = (self.ship.hull.x, self.ship.hull.y);
        }
    }
    fn board(&mut self, _di: usize) {
        self.ship.sunk = false;
        self.ship.sinking = None;
        self.ship.depth = 0.0;
        self.ship.lift = 0.0;
        self.ship.tilt = 0.0;
        self.sailing = true;
        self.player.state = PS::Ship;
        self.player.hidden = true;
        self.ship.sail = 1;
        self.sfx("board");
        self.lock = None;
        if !self.boarded_once {
            self.boarded_once = true;
            self.ui.toast(if self.input.using_touch { "Stick steuern · Hieb/Schwer Breitseiten · E anlegen" } else { "←→ steuern · ↑↓ Segel · J/L Breitseiten · E anlegen" });
        }
    }
    fn disembark(&mut self, di: usize) {
        let d = self.world.docks[di].clone();
        self.sailing = false;
        self.player.state = PS::Free;
        self.player.hidden = false;
        self.player.a.x = d.px;
        self.player.a.y = d.py;
        self.ship.hull.x = d.x;
        self.ship.hull.y = d.y;
        self.ship.hull.h = d.heading;
        self.ship.hull.v = 0.0;
        self.ship.sail = 0;
        self.save.ship_dock = d.key.clone();
        self.sfx("board");
        // das Schiff kehrt in die Tiefe zurück, bis man es wieder ruft
        self.ship.sinking = Some(0.0);
        self.sfx("bubbles");
        self.sfx("creak");
        self.persist(true);
    }
    fn sing_shanty(&mut self) {
        if self.save.crew.is_empty() {
            self.ui.toast("Ohne Crew singt niemand.");
            return;
        }
        self.shanty_idx = self.shanty_idx.wrapping_add(1) % self.save.crew.len();
        let c = crew(&self.save.crew[self.shanty_idx]);
        self.shanty_t = 40.0;
        self.shanty_name = c.song_name.into();
        self.song_req = Some((c.song, 40.0));
        self.ui.toast(&format!("Die Crew singt „{}“. Der Wind dreht sich.", c.song_name));
    }
    fn enter_whirlpool(&mut self) {
        self.lock = None;
        self.cutscene = Some(Cut::Whirl { t: 0.0, moved: false });
        self.sfx("rise");
        self.ui.banner("Der Strudel", "Die See nimmt dich mit", "boss", 3.0);
    }
    /// Ankunft auf dem Meer am Ende der Welt (nach dem Strudel).
    fn arrive_end(&mut self) {
        if self.save.end_naval && !self.save.end_won {
            // das Meer ist schon leergelaufen: zu Fuß auf dem Meeresgrund
            self.end_land();
            self.ui.banner("DER MEERESGRUND", "Malakor wartet", "boss", 3.5);
            self.persist(true);
            return;
        }
        let (ex, ey) = self.world.end_arrive;
        self.sailing = true;
        self.player.state = PS::Ship;
        self.player.hidden = true;
        self.ship.hull.x = ex;
        self.ship.hull.y = ey;
        self.ship.hull.h = std::f32::consts::FRAC_PI_2;
        self.ship.hull.v = 0.0;
        self.ship.hull.alpha = 1.0;
        self.ship.sail = 1;
        // aus dem Strudel aufgetaucht: triefend nass
        self.ship.sunk = false;
        self.ship.sinking = None;
        self.ship.depth = 0.0;
        self.ship.wet = summon::WET;
        self.cam_f = (ex, ey);
        self.ui.banner("DAS ENDE DER WELT", "Wo das Meer ins Nichts stürzt", "boss", 3.5);
        self.persist(true);
    }

    // ---------------------------------------------------------------- Menüs
    pub fn pause_menu(&mut self) {
        self.sfx("click");
        self.ui.open_list(
            "Pause",
            vec![
                entry("Weiter", "", "", false, Cmd::Close),
                entry("Seekarte", "", "", false, Cmd::Map),
                entry("Steuerung", "", "", false, Cmd::Legend),
                entry("Fortschritt", "I", "", false, Cmd::Progress),
                entry("Werte", "", "", false, Cmd::Stats),
                entry("Optionen", "", "", false, Cmd::Options),
                entry("Cheat: Unendlich Perlen", if self.save.inf_pearls.is_some() { "an" } else { "aus" }, "Der Perlenbeutel wird nie leer. Nochmals wählen schaltet ab und stellt den alten Stand wieder her.", false, Cmd::Cheat),
                entry("Debug-Menü", "", "Boss-Trophäen, Crew und Säbelfeuer herbeizaubern (ohne Endboss).", false, Cmd::Debug),
                entry("Speichern und zum Titel", "", "", false, Cmd::ToTitle),
            ],
            Cmd::Close,
            false,
            false,
        );
    }
    fn stats_view(&mut self) {
        let s = &self.save;
        let d = derived(s);
        let spells: Vec<&str> = s.spells.iter().map(|k| spell(k).name).collect();
        let rows: Vec<(&str, String)> = vec![
            ("Stufe", s.level.to_string()),
            ("Leben", (d.max_hp as i32).to_string()),
            ("Ausdauer", (d.max_st as i32).to_string()),
            ("Geist", (d.max_mp as i32).to_string()),
            ("Waffe", format!("{}{}", weapon(&s.weapon).name, if s.weapon_level > 0 { format!(" +{}", s.weapon_level) } else { String::new() })),
            ("Schaden", (d.dmg as i32).to_string()),
            ("Zauberkraft", (d.spell_dmg as i32).to_string()),
            ("Zauber", spells.join(", ")),
            ("Gezeitensplitter", s.shards.to_string()),
            ("Galionsfiguren", format!("{} angebracht, {} erbeutet", s.mounted.values().filter(|v| **v).count(), s.figureheads.values().filter(|v| **v).count())),
            ("Crew", format!("{} von 4", s.crew.len())),
            ("Ertrunken", format!("{}×", s.deaths)),
            ("Fahrt", if s.ng > 0 { format!("Neues Spiel+{}", s.ng) } else { "Erste Fahrt".into() }),
        ];
        let items = rows.into_iter().map(|(a, b)| entry(a, &b, "", false, Cmd::None)).collect();
        let n = s.name.clone();
        self.ui.open_list(&n, items, Cmd::Pause, false, true);
    }
    /// Fortschritt: Geisterkönige, Seeungeheuer, Crew, Endkampf und Fahrt auf einen Blick.
    fn progress_view(&mut self) {
        self.sfx("click");
        let s = &self.save;
        let yes = |m: &std::collections::HashMap<String, bool>, k: &str| m.get(k).copied().unwrap_or(false);
        let mut items = vec![];
        let head = |t: &str| entry(&format!("— {t} —"), "", "", true, Cmd::None);
        let n_k = KINGS.iter().filter(|k| yes(&s.kings, k.key)).count();
        items.push(head(&format!("Geisterkönige {n_k}/4")));
        for k in KINGS.iter() {
            let name = k.name.split(',').next().unwrap_or(k.name);
            let st = if yes(&s.mounted, k.key) {
                "besiegt · Galionsfigur auf dem Thron"
            } else if yes(&s.figureheads, k.key) {
                "besiegt · Galionsfigur im Gepäck"
            } else {
                "lebt noch"
            };
            let zn = crate::world::ZONES.iter().map(|z| z.def()).find(|d| d.key == k.zone).map(|d| d.name).unwrap_or("");
            let desc = format!("{zn} · {}", k.monster);
            items.push(entry(name, st, &desc, false, Cmd::None));
        }
        let n_s = SEA_KINGS.iter().filter(|k| yes(&s.sea_kings, k.el)).count();
        items.push(head(&format!("Seeungeheuer {n_s}/4")));
        for k in SEA_KINGS.iter() {
            let name = k.monster.split(',').next().unwrap_or(k.monster);
            let st = if yes(&s.sea_kings, k.el) { "versenkt · brennt im See" } else { "schläft noch" };
            items.push(entry(name, st, &format!("Zweite Gestalt: {}", k.ship), false, Cmd::None));
        }
        items.push(head(&format!("Crew {}/4", s.crew.len())));
        for c in CREW.iter() {
            let on = s.crew.iter().any(|x| x == c.el);
            items.push(entry(c.name, if on { "an Bord" } else { "noch nicht gefunden" }, &format!("Shanty: {}", c.song_name), false, Cmd::None));
        }
        items.push(head("Das Ende der Welt"));
        let whirl = if self.whirl_ready() { "offen" } else { "geschlossen" };
        items.push(entry("Der Strudel", whirl, "Öffnet sich, wenn vier Galionsfiguren thronen und vier Ungeheuer versenkt sind.", false, Cmd::None));
        items.push(entry(crate::game::endboss::END_NAME, if s.end_won { "besiegt" } else { "wartet" }, "Der Fliegende Holländer, sein roter Kraken, Malakor und der Mondfresser.", false, Cmd::None));
        items.push(entry("Fahrt", &if s.ng > 0 { format!("Neues Spiel+{}", s.ng) } else { "Erste Fahrt".into() }, "", false, Cmd::None));
        self.ui.open_list("Fortschritt", items, Cmd::Close, true, true);
    }
    /// Debug-Menü: Trophäen der Bosse (ohne Endboss) und Crew herbeizaubern.
    fn debug_menu(&mut self) {
        let s = &self.save;
        let yes = |m: &std::collections::HashMap<String, bool>, k: &str| m.get(k).copied().unwrap_or(false);
        let mut items = vec![entry("Alle Trophäen", "", "Alle vier Galionsfiguren und alle vier Ungeheuer-Schiffe.", false, Cmd::DebugGive("all", ""))];
        for k in KINGS.iter() {
            let it = item(k.figurehead);
            items.push(entry(&format!("Trophäe: {}", it.name), if yes(&s.figureheads, k.key) { "vorhanden" } else { "" }, "Der König gilt als besiegt, die Galionsfigur liegt im Gepäck.", yes(&s.figureheads, k.key), Cmd::DebugGive("king", k.key)));
        }
        for k in SEA_KINGS.iter() {
            items.push(entry(&format!("Trophäe: {}", k.wreck), if yes(&s.sea_kings, k.el) { "vorhanden" } else { "" }, "Das Ungeheuer gilt als versenkt, sein Schiff brennt im See der Glutwacht.", yes(&s.sea_kings, k.el), Cmd::DebugGive("sea", k.el)));
        }
        items.push(entry("Ganze Crew an Bord", &format!("{}/4", s.crew.len()), "Alle vier Crewmitglieder heuern an.", s.crew.len() >= 4, Cmd::DebugGive("crew", "")));
        let (lit, all) = self.fire_count();
        items.push(entry("Alle Säbelfeuer", &format!("{lit}/{all}"), "Entzündet jedes Säbelfeuer, alle Reiseziele sind offen (das Feuer am Ende der Welt erst nach Malakor).", lit >= all, Cmd::DebugGive("fires", "")));
        self.ui.open_list("Debug-Menü", items, Cmd::Pause, true, true);
    }
    /// entzündete und erreichbare Säbelfeuer (verborgene zählen nicht)
    fn fire_count(&self) -> (usize, usize) {
        let open: Vec<_> = self.world.fires.iter().filter(|f| !self.world.props[f.prop].hidden).collect();
        (open.iter().filter(|f| self.save.lit_fires.contains(&f.id)).count(), open.len())
    }
    fn debug_give(&mut self, kind: &str, el: &'static str) {
        match kind {
            "all" => {
                for k in ["fire", "ice", "wind", "earth"] {
                    self.debug_give("king", k);
                    self.debug_give("sea", k);
                }
                return;
            }
            "king" => {
                if self.save.figureheads.get(el).copied().unwrap_or(false) {
                    return;
                }
                self.save.kings.insert(el.into(), true);
                self.save.figureheads.insert(el.into(), true);
                if let Some(bi) = KINGS.iter().position(|k| k.key == el) {
                    let b = &mut self.bosses[bi];
                    b.state = BS::Dead;
                    b.hidden = true;
                    b.hp = 0.0;
                }
                if let Some(gi) = self.world.gates.iter().position(|g| king_for_zone(g.key) == el) {
                    let pi = self.world.gates[gi].prop;
                    self.world.props[pi].hidden = true;
                    if let Some(bk) = self.world.dyn_blockers.get_mut(gi) {
                        bk.4 = false;
                    }
                }
                self.ui.toast(&format!("Trophäe: {}", item(king(el).figurehead).name));
            }
            "sea" => {
                if self.save.sea_kings.get(el).copied().unwrap_or(false) {
                    return;
                }
                self.save.sea_kings.insert(el.into(), true);
                if let Some(i) = SEA_KINGS.iter().position(|k| k.el == el) {
                    self.sea_bosses[i].state = SS::Dead;
                    if self.sea_boss == Some(i) {
                        self.sea_boss = None;
                    }
                }
                self.ui.toast(&format!("Trophäe: {}", sea_king(el).wreck));
            }
            "fires" => {
                for i in 0..self.world.fires.len() {
                    let f = &self.world.fires[i];
                    if !self.world.props[f.prop].hidden && !self.save.lit_fires.contains(&f.id) {
                        self.save.lit_fires.push(f.id.clone());
                    }
                }
                self.light_fires();
                self.sfx("kindle");
                self.ui.toast("Alle Säbelfeuer brennen.");
            }
            "crew" => {
                for c in ["fire", "ice", "wind", "earth"] {
                    if !self.save.crew.iter().any(|x| x == c) {
                        self.save.crew.push(c.into());
                    }
                }
                self.ui.toast("Die ganze Crew ist an Bord.");
            }
            _ => {}
        }
        self.check_whirl();
        self.persist(true);
        self.debug_menu();
    }
    pub fn persist(&mut self, force: bool) {
        if !force && self.save_t > 0.0 {
            self.save_dirty = true;
            return;
        }
        self.save_t = 1.0;
        self.persist_req = true;
    }
}

/// Die vier Eide: was jeder König gab, um nicht zu ertrinken (Erinnerung beim ersten Einsetzen seiner Galionsfigur)
fn oath_pages(el: &str) -> [&'static str; 3] {
    match el {
        "fire" => [
            "Ein Deck aus Feuer. Admiral Brandvogt steht am Steuer, während seine Flotte um ihn her versinkt.",
            "Eine Stimme aus dem Wasser bietet ihm einen Handel: Er wird nie ertrinken – wenn er die Flotte hergibt.",
            "Er nickt. Hundert Schiffe brennen bis auf den Kiel. Seitdem friert er nie. Seitdem schläft er nie.",
        ],
        "ice" => [
            "Ein Eisbrecher im Packeis. Königin Ysra hält ein Kind im Arm, das nicht mehr atmet.",
            "Die Stimme verspricht: Sie wird nicht ertrinken, wenn sie ihr Herz ins Eis legt.",
            "Sie legt es hinein. Seitdem ist ihr nie mehr kalt. Seitdem fühlt sie gar nichts mehr.",
        ],
        "wind" => [
            "Ein Sturm, der drei Tage dauert. Kapitän Rabensturm hat sich an den Mast gebunden.",
            "Die Stimme will seinen Namen. Nur den Namen – das Leben darf er behalten.",
            "Seitdem rufen ihn die Raben. Und er weiß nicht mehr, wen sie meinen.",
        ],
        _ => [
            "Ein Riff in der Tiefe. Morgrims Hand steckt zwischen Korallen fest, das Wasser steigt.",
            "Die Stimme bietet ihm eine neue Hand. Die alte muss er dem Riff lassen.",
            "Die Korallenhand wuchs. Sie gehorcht ihm – meistens. Nachts greift sie nach dem Mond.",
        ],
    }
}
