//! Spieldaten: Herkunft, Gaben, Waffen, Zauber, Gegenstände, Gegner, Könige und Spielstand.
//! Entfernungen/Geschwindigkeiten sind für 32-px-Kacheln ausgelegt (doppelt so groß wie v0.5).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Weapon {
    pub key: &'static str,
    pub name: &'static str,
    pub dmg: f32,
    pub scale: &'static str,
    pub speed: f32,
    pub stam: f32,
    pub range: f32,
    pub heavy_mul: f32,
    pub parry: f32,
    pub icon: &'static str,
    pub price: u32,
    /// Überlieferung (zwei Zeilen, Erzählweg wie in Soulslikes)
    pub lore: &'static str,
}
pub const WEAPONS: [Weapon; 6] = [
    Weapon { key: "cutlass", name: "Entermesser", dmg: 17.0, scale: "str", speed: 1.0, stam: 14.0, range: 1.6, heavy_mul: 2.0, parry: 1.0, icon: "saber", price: 0, lore: "Die Klinge, mit der du ertrunken bist. Sie hat dich nicht losgelassen – und du sie nicht." },
    Weapon { key: "hammer", name: "Ankerhammer", dmg: 30.0, scale: "str", speed: 0.66, stam: 24.0, range: 1.9, heavy_mul: 1.9, parry: 1.0, icon: "hammer", price: 2400, lore: "Aus einem Ankerschaft geschmiedet. Wer ihn schwingt, spürt den Zug der Tiefe." },
    Weapon { key: "rapier", name: "Rapier", dmg: 13.0, scale: "dex", speed: 1.3, stam: 10.0, range: 1.9, heavy_mul: 1.8, parry: 1.6, icon: "rapier", price: 1800, lore: "Ein Offiziersdegen aus Ysras Hof. Schnell, elegant und einst sehr stolz." },
    Weapon { key: "dagger", name: "Dolch", dmg: 11.0, scale: "dex", speed: 1.45, stam: 9.0, range: 1.3, heavy_mul: 1.7, parry: 1.0, icon: "dagger", price: 900, lore: "Schmugglerklinge. Kurz genug für einen Ärmel, scharf genug für einen Kapitän." },
    Weapon { key: "fetish", name: "Muschelfetisch", dmg: 9.0, scale: "fai", speed: 1.1, stam: 12.0, range: 1.4, heavy_mul: 1.6, parry: 1.0, icon: "fetish", price: 1500, lore: "Muscheln, Zähne, ein Faden aus Tang. Die Gezeitenpriester beteten damit um Ebbe." },
    Weapon { key: "club", name: "Morscher Knüppel", dmg: 10.0, scale: "str", speed: 0.95, stam: 13.0, range: 1.5, heavy_mul: 1.8, parry: 1.0, icon: "club", price: 0, lore: "Ein Stück Reling. Es hat schon Bessere als dich überlebt." },
];
pub fn weapon(k: &str) -> &'static Weapon {
    WEAPONS.iter().find(|w| w.key == k).unwrap_or(&WEAPONS[0])
}

pub struct Offhand {
    pub key: &'static str,
    pub name: &'static str,
    pub dmg: f32,
    pub stam: f32,
    pub icon: &'static str,
}
pub const OFFHAND: [Offhand; 2] = [
    Offhand { key: "pistol", name: "Steinschlosspistole", dmg: 34.0, stam: 10.0, icon: "pistol" },
    Offhand { key: "tide", name: "Gezeitenstoß", dmg: 24.0, stam: 18.0, icon: "tide" },
];
pub fn offhand(k: &str) -> Option<&'static Offhand> {
    OFFHAND.iter().find(|w| w.key == k)
}

pub struct Spell {
    pub key: &'static str,
    pub name: &'static str,
    pub mp: f32,
    pub icon: &'static str,
}
pub const SPELLS: [Spell; 2] = [Spell { key: "bolt", name: "Kettenblitz", mp: 22.0, icon: "bolt" }, Spell { key: "fireball", name: "Feuerball", mp: 18.0, icon: "fireball" }];
pub fn spell(k: &str) -> &'static Spell {
    SPELLS.iter().find(|s| s.key == k).unwrap_or(&SPELLS[0])
}

pub struct Origin {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub weapon: &'static str,
    pub off: &'static str,
    pub stats: [i32; 5],
    pub level: i32,
}
pub const ORIGINS: [Origin; 6] = [
    Origin { id: "matrose", name: "Deckmatrose", desc: "Ausgewogen. Empfohlen für den Einstieg.", weapon: "cutlass", off: "pistol", stats: [6, 6, 6, 6, 4], level: 6 },
    Origin { id: "kanonier", name: "Kanonier", desc: "Langsam, harte Treffer, starke Breitseiten.", weapon: "hammer", off: "none", stats: [7, 5, 9, 3, 3], level: 6 },
    Origin { id: "duellant", name: "Duellant", desc: "Parieren und Gegenschläge.", weapon: "rapier", off: "none", stats: [5, 7, 4, 9, 3], level: 6 },
    Origin { id: "schmuggler", name: "Schmuggler", desc: "Schnell, Pistole, mehr Perlen von Gegnern.", weapon: "dagger", off: "pistol", stats: [5, 7, 4, 8, 4], level: 6 },
    Origin { id: "sumpfkind", name: "Sumpfkind", desc: "Gezeitenzauber auf Distanz, wenig Leben.", weapon: "fetish", off: "tide", stats: [4, 6, 3, 5, 10], level: 6 },
    Origin { id: "treibgut", name: "Treibgut", desc: "Stufe 1, nur Lumpen und ein Knüppel. Für Profis.", weapon: "club", off: "none", stats: [3, 3, 3, 3, 3], level: 1 },
];
pub struct Gift {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}
pub const GIFTS: [Gift; 6] = [
    Gift { id: "rum", name: "Zusätzliche Rumflasche", desc: "Eine Heilung mehr von Anfang an." },
    Gift { id: "coin", name: "Glücksdublone", desc: "Gegner lassen mehr Perlen fallen." },
    Gift { id: "chart", name: "Alte Seekarte", desc: "Die Karte (M) ist von Anfang an aufgedeckt." },
    Gift { id: "bombs", name: "Pulverbomben", desc: "Fünf Bomben für den Anfang." },
    Gift { id: "pearl", name: "Schwarze Perle", desc: "Wertlos – oder doch nicht?" },
    Gift { id: "none", name: "Nichts", desc: "Für echte Seeleute." },
];
pub const STAT_KEYS: [&str; 5] = ["vit", "end", "str", "dex", "fai"];
pub const STAT_NAMES: [&str; 5] = ["Vitalität", "Ausdauer", "Kraft", "Geschick", "Tiefenglaube"];
pub const STAT_DESC: [&str; 5] = ["Mehr Leben.", "Mehr Ausdauer.", "Schaden mit Hammer, Säbel, Knüppel.", "Schaden mit Rapier, Dolch und Pistole.", "Mehr Geist und stärkere Zauber."];

#[derive(Clone, Copy, PartialEq)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Unique,
}
impl Rarity {
    pub fn col(self) -> [u8; 4] {
        match self {
            Rarity::Common => [216, 207, 184, 255],
            Rarity::Uncommon => [95, 242, 200, 255],
            Rarity::Rare => [232, 164, 67, 255],
            Rarity::Unique => [220, 82, 64, 255],
        }
    }
}
pub struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub rarity: Rarity,
    pub desc: &'static str,
    /// Überlieferung (zwei Zeilen, Erzählweg wie in Soulslikes)
    pub lore: &'static str,
}
pub const ITEMS: [Item; 37] = [
    Item { key: "pearls", name: "Perlenbeutel", rarity: Rarity::Common, desc: "Ein nasser Beutel voller Perlen.", lore: "Perlen wachsen nur um Kummer. Die Ertrunkenen zahlen mit dem, was die See ihnen ließ." },
    Item { key: "rum", name: "Rumflasche", rarity: Rarity::Rare, desc: "Eine Rumflasche mehr an jedem Feuer.", lore: "Klaas sagt, Rum hält die Kälte draußen. Die Kälte sagt nichts – sie wartet." },
    Item { key: "phial", name: "Seelenphiole", rarity: Rarity::Uncommon, desc: "Füllt den Geist. Eine Phiole mehr an jedem Feuer.", lore: "Meeresleuchten in Glas. Wer daraus trinkt, hört kurz die Brandung seiner Kindheit." },
    Item { key: "bullets", name: "Bleikugeln", rarity: Rarity::Common, desc: "Sechs Kugeln für die Pistole.", lore: "Gegossen aus dem Blei gesunkener Kanonen. Jede Kugel lag schon einmal auf dem Grund." },
    Item { key: "bombs", name: "Pulverbomben", rarity: Rarity::Common, desc: "Drei Bomben. Mit 1 werfen.", lore: "Pulver, das trocken blieb – in dieser See ein kleines Wunder." },
    Item { key: "soulflower", name: "Seelenblume", rarity: Rarity::Uncommon, desc: "Gezeitensplitter für den Schmied.", lore: "Blüht nur, wo ein Ertrunkener zum letzten Mal an das Ufer dachte." },
    Item { key: "shard", name: "Gezeitensplitter", rarity: Rarity::Uncommon, desc: "Der Schmied härtet damit deine Waffe.", lore: "Ein Splitter der stillstehenden Gezeit, kalt wie ein angehaltener Atemzug." },
    Item { key: "fireball", name: "Folio der Glut", rarity: Rarity::Unique, desc: "Lehrt den Zauber Feuerball.", lore: "Brandvogt schrieb es in der Nacht, als seine Flotte brannte. Die Seiten riechen noch nach Teer." },
    Item { key: "bolt", name: "Sturmglas", rarity: Rarity::Rare, desc: "Dein Geist wächst um 20.", lore: "Ein Glas voll Gewitter. Wer genau hinhört, hört darin ein Schiff um Hilfe rufen." },
    Item { key: "ring", name: "Ring der Ertrunkenen", rarity: Rarity::Rare, desc: "Du nimmst 12 % weniger Schaden.", lore: "Getragen von denen, die zu lange unten waren. Die Haut darunter ist weiß und gefurcht." },
    Item { key: "coat", name: "Mantel des Lotsen", rarity: Rarity::Rare, desc: "Ausdauer erholt sich schneller.", lore: "Der Lotse kannte jede Untiefe – bis auf die eine, an der er starb." },
    // Prolog: Lenes Tuch (Auftrag des Wirts) und die drei Gaben der Weberin
    Item { key: "lenesCloth", name: "Lenes Kopftuch", rarity: Rarity::Unique, desc: "Nass, mit einem L bestickt. Die Spur führt nach Süden.", lore: "Klaas schenkte es ihr zum Namenstag. Es riecht nach Salz und Bier – nach Zuhause." },
    Item { key: "weaverThread", name: "Lebensfaden der Weberin", rarity: Rarity::Unique, desc: "Eine Rumflasche mehr an jedem Feuer.", lore: "Ein silberner Faden, dünner als ein Haar. Solange er hält, reißt auch dein Leben nicht." },
    Item { key: "weaverSilk", name: "Seidenhaut der Weberin", rarity: Rarity::Unique, desc: "Du nimmst 10 % weniger Schaden.", lore: "Gesponnen für die, die sie hinübertrug. Kein Wasser dringt hindurch, kaum eine Klinge." },
    Item { key: "weaverFang", name: "Giftzahn der Weberin", rarity: Rarity::Unique, desc: "Deine Waffe trifft 10 % härter.", lore: "Der Zahn, mit dem sie die Särge versiegelte. Er sticht noch immer, wenn man ihn zu fest hält." },
    Item { key: "figurehead_fire", name: "Galionsfigur der Glut", rarity: Rarity::Unique, desc: "Die Seele des Glutkönigs.", lore: "Brandvogt gab seine Flotte, um nicht zu ertrinken. Nun brennt er mit ihr, für immer." },
    Item { key: "figurehead_ice", name: "Galionsfigur des Frostes", rarity: Rarity::Unique, desc: "Die Seele der Frostkönigin.", lore: "Ysra Frostweh tauschte ihr Herz gegen das Nicht-Ertrinken. Im Eis schlägt es noch." },
    Item { key: "figurehead_wind", name: "Galionsfigur des Sturms", rarity: Rarity::Unique, desc: "Die Seele des Sturmkönigs.", lore: "Rabensturm verkaufte seinen Namen. Die Raben rufen ihn noch, doch niemand antwortet." },
    Item { key: "figurehead_earth", name: "Galionsfigur der Tiefe", rarity: Rarity::Unique, desc: "Die Seele des Königs der Tiefe.", lore: "Morgrim gab seine Hand, die Korallen eine neue. Sie greift noch immer nach dem Mond." },
    // Inselwaren: nur bei den Händlern der Siedlungen zu haben
    Item { key: "shellHorn", name: "Muschelhorn", rarity: Rarity::Rare, desc: "Rabenwacht. Wer hineinbläst, atmet tiefer: +20 Ausdauer.", lore: "Die Kinder von Rabenwacht blasen hinein, wenn ein Schiff nicht heimkehrt. Es antwortet nie." },
    Item { key: "driftCharm", name: "Treibholz-Amulett", rarity: Rarity::Uncommon, desc: "Rabenwacht. Die See spült dir mehr zu: +15 % Perlen von Gegnern.", lore: "Aus dem Holz eines Wracks geschnitzt. Die See gibt zurück, was einmal ihr gehörte." },
    Item { key: "emberHeart", name: "Ascheherz", rarity: Rarity::Rare, desc: "Glutgrund. Ein Klumpen Glut im Griff: +10 % Waffenschaden.", lore: "Glutgrund hütet die letzte Glut der Brandvogt-Flotte. Sie wärmt nicht. Sie brennt." },
    Item { key: "glowRum", name: "Glutrum", rarity: Rarity::Rare, desc: "Glutgrund. Eine Rumflasche mehr an jedem Feuer.", lore: "In Glutgrund gebrannt, über Asche gelagert. Schmeckt nach Rauch und Trotz." },
    Item { key: "frostMantle", name: "Frostmantel", rarity: Rarity::Rare, desc: "Reifstein. Pelz aus dem Eismeer: +30 Leben.", lore: "Fell der weißen Robben, die Ysras Hof bewachten. Sie trauern noch um ihre Königin." },
    Item { key: "iceGlass", name: "Eisglas", rarity: Rarity::Rare, desc: "Reifstein. Klarer Geist: +15 Geist, +10 % Zauberkraft.", lore: "In Reifstein geschliffen. Darin sieht man den Atem, den man längst nicht mehr hat." },
    Item { key: "stormCompass", name: "Sturmkompass", rarity: Rarity::Unique, desc: "Rabenwacht. Zeigt immer in den Wind: Schiff eine Stufe schneller.", lore: "Die Nadel zeigt in den Wind – oder dorthin, wo Rabensturm seinen Namen verlor." },
    Item { key: "ravenFeather", name: "Rabenfeder", rarity: Rarity::Uncommon, desc: "Rabenwacht. Leicht wie der Wind: Ausdauer erholt sich 20 % schneller.", lore: "Raben folgen den Ertrunkenen. Eine Feder heißt: Einer hat dich schon für tot gehalten." },
    Item { key: "bogTonic", name: "Moortinktur", rarity: Rarity::Rare, desc: "Moorhain. Gerbt die Haut: 8 % weniger Schaden.", lore: "Mabel braut es aus Moorwasser und Geduld. Frag nicht, was im Bodensatz liegt." },
    Item { key: "voodooDoll", name: "Voodoopuppe", rarity: Rarity::Rare, desc: "Moorhain. Flüstert Zauber: +10 Geist, +10 % Zauberkraft.", lore: "Die Puppe trägt dein Gesicht, sobald du sie berührst. Moorhain verkauft sie trotzdem." },
    // Logbuch des Geisterkapitäns: acht Seiten auf acht wilden Inseln (Erzählweg, `wild.rs`)
    Item { key: "log1", name: "Logbuch, Seite 1", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Tag eins auf dem Holländer. Der Kapitän heißt Malakor. Er lacht selten – nur wenn er von seiner Tochter spricht." },
    Item { key: "log2", name: "Logbuch, Seite 2", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Die Kleine ist krank. Malakor läuft jeden Hafen an, holt jeden Heiler. Keiner kann helfen." },
    Item { key: "log3", name: "Logbuch, Seite 3", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Sie ist tot. Seit drei Tagen sitzt der Kapitän am Heck und starrt auf das Spiegelbild des Mondes." },
    Item { key: "log4", name: "Logbuch, Seite 4", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Heute Nacht kam die Letzte Flut, um das Kind zu holen. Der Kapitän sprang mit einem Netz ins Wasser." },
    Item { key: "log5", name: "Logbuch, Seite 5", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Er hat den Mond gefangen. Das Spiegelbild zappelt in Ketten im Laderaum. Seitdem bewegt sich das Meer nicht mehr." },
    Item { key: "log6", name: "Logbuch, Seite 6", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Die Mannschaft ertrinkt, einer nach dem anderen – und kommt zurück. Der Kapitän nennt es Treue. Ich nenne es Fluch." },
    Item { key: "log7", name: "Logbuch, Seite 7", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Er bietet den Königen Handel an: das Nicht-Ertrinken gegen ihr Liebstes. Brandvogt hat eingeschlagen. Die anderen folgen." },
    Item { key: "log8", name: "Logbuch, Seite 8", rarity: Rarity::Rare, desc: "Eine Seite aus dem Logbuch des Geisterkapitäns.", lore: "Ich verlasse das Schiff und nehme sein erstes Modell mit, das Flaschenschiff. Wer es ins Meer wirft, ruft ein Schiff aus der Tiefe." },
];
pub fn item(k: &str) -> &'static Item {
    ITEMS.iter().find(|i| i.key == k).unwrap_or(&ITEMS[0])
}

#[derive(Clone, Copy, PartialEq)]
pub enum Body {
    /// Figur aus dem Figuren-Maler (Mensch, Untoter, Monster in Menschengestalt)
    Sheet(&'static str),
    /// Wesen aus dem Kreaturen-Rig (Krabben, Mimics, Drachen …)
    Beast(&'static str),
}

pub struct EnemyDef {
    pub key: &'static str,
    pub name: &'static str,
    pub hp: f32,
    pub dmg: f32,
    pub speed: f32,
    pub aggro: f32,
    pub reach: f32,
    pub windup: f32,
    pub recover: f32,
    pub pearls: f32,
    pub body: Body,
    pub poise: f32,
    pub ranged: bool,
    pub aoe: f32,
    pub charge: bool,
    pub mimic: bool,
    pub burn: bool,
    pub chill: bool,
    pub shot: &'static str,
    pub volley: i32,
}
const fn en(key: &'static str, name: &'static str, hp: f32, dmg: f32, speed: f32, aggro: f32, reach: f32, windup: f32, recover: f32, pearls: f32, body: Body, poise: f32) -> EnemyDef {
    EnemyDef { key, name, hp, dmg, speed: speed * 2.0, aggro: aggro * 2.0, reach: reach * 2.0, windup, recover, pearls, body, poise, ranged: false, aoe: 0.0, charge: false, mimic: false, burn: false, chill: false, shot: "bullet", volley: 1 }
}
pub fn enemies() -> Vec<EnemyDef> {
    use Body::*;
    vec![
        en("skeleton", "Ertrunkener Matrose", 60.0, 16.0, 38.0, 110.0, 22.0, 0.5, 0.6, 60.0, Sheet("skeleton"), 20.0),
        // das eigene Spiegelbild aus dem Bilderbogen der Spielfigur (`refresh_player`), hält die Perlen des alten Flecks
        en("revenant", "Dein Wiedergänger", 240.0, 24.0, 42.0, 170.0, 26.0, 0.42, 0.5, 0.0, Sheet("revenant"), 45.0),
        // aufgebrachter Mob einer feindlichen Siedlung
        en("mobA", "Aufgebrachter Dorfbewohner", 70.0, 11.0, 40.0, 150.0, 22.0, 0.55, 0.7, 25.0, Sheet("mobA"), 14.0),
        en("mobB", "Aufgebrachter Dorfbewohner", 64.0, 13.0, 38.0, 150.0, 26.0, 0.6, 0.7, 25.0, Sheet("mobB"), 12.0),
        en("mobC", "Aufgebrachte Dorfbewohnerin", 56.0, 10.0, 46.0, 150.0, 18.0, 0.42, 0.6, 25.0, Sheet("mobC"), 10.0),
        // die Ertrunkenen von Stillwasser (Prolog), wenn man sie angreift: viel zu stark, sie
        // erschlagen jeden und hängen ihn am Galgenweg auf (`gallows.rs`); keine Beute
        en("drownMobA", "Zorniger Ertrunkener", 520.0, 46.0, 50.0, 260.0, 26.0, 0.42, 0.5, 0.0, Sheet("mobA"), 999.0),
        en("drownMobB", "Zorniger Ertrunkener", 480.0, 52.0, 46.0, 260.0, 30.0, 0.5, 0.55, 0.0, Sheet("mobB"), 999.0),
        en("drownMobC", "Zornige Ertrunkene", 440.0, 40.0, 54.0, 260.0, 24.0, 0.38, 0.5, 0.0, Sheet("mobC"), 999.0),
        EnemyDef { aoe: 52.0, ..en("skelBrute", "Ankerträger", 150.0, 32.0, 28.0, 100.0, 28.0, 0.95, 1.0, 180.0, Sheet("skelBrute"), 60.0) },
        EnemyDef { ranged: true, ..en("skelGunner", "Musketen-Gerippe", 45.0, 20.0, 30.0, 150.0, 130.0, 0.9, 1.2, 80.0, Sheet("skelGunner"), 10.0) },
        EnemyDef { burn: true, ..en("ashSkeleton", "Aschegänger", 80.0, 20.0, 42.0, 120.0, 22.0, 0.45, 0.5, 110.0, Sheet("ashSkeleton"), 25.0) },
        en("drowned", "Tangertrunkener", 95.0, 22.0, 34.0, 110.0, 30.0, 0.6, 0.7, 120.0, Sheet("drowned"), 30.0),
        // Prolog: von der Totenglocke gerufene Ertrunkene am Bach (schwach, zum Lernen) und der
        // Gehenkte am Galgenweg (Zwischengegner)
        en("bellDrown", "Glockenhöriger", 46.0, 9.0, 28.0, 120.0, 26.0, 0.75, 0.85, 20.0, Sheet("drowned"), 10.0),
        EnemyDef { aoe: 44.0, ..en("hanged", "Der Gehenkte", 300.0, 22.0, 34.0, 150.0, 30.0, 0.8, 0.9, 350.0, Sheet("skelBrute"), 70.0) },
        EnemyDef { chill: true, ..en("drownedIce", "Frostertrunkener", 95.0, 22.0, 34.0, 110.0, 30.0, 0.6, 0.7, 120.0, Sheet("drownedIce"), 30.0) },
        en("stormSailor", "Sturmmatrose", 85.0, 19.0, 46.0, 120.0, 26.0, 0.4, 0.5, 120.0, Sheet("stormSailor"), 20.0),
        en("crab", "Strandkrabbe", 35.0, 10.0, 52.0, 80.0, 16.0, 0.35, 0.5, 30.0, Beast("crab"), 5.0),
        en("crabWarrior", "Krabbenkrieger", 170.0, 28.0, 32.0, 100.0, 26.0, 0.75, 0.8, 220.0, Beast("crabWarrior"), 70.0),
        EnemyDef { charge: true, ..en("shell", "Muschelkriecher", 70.0, 18.0, 26.0, 90.0, 18.0, 0.6, 0.6, 90.0, Beast("shell"), 40.0) },
        EnemyDef { mimic: true, ..en("livingChest", "Lebendiger Schatzrechner", 90.0, 22.0, 44.0, 120.0, 22.0, 0.4, 0.6, 260.0, Beast("livingChest"), 40.0) },
        EnemyDef { mimic: true, ..en("mimicChest", "Schatz-Mimic-Rechner", 120.0, 26.0, 40.0, 120.0, 24.0, 0.45, 0.6, 320.0, Beast("mimicChest"), 50.0) },
        EnemyDef { aoe: 68.0, ..en("skelkraken", "Skelett-Kraken · Leviathans Zorn", 420.0, 30.0, 30.0, 120.0, 36.0, 0.9, 1.0, 900.0, Beast("skelkraken"), 120.0) },
        EnemyDef { ranged: true, shot: "cannon", ..en("cannonAngler", "Kanonen-Angel-Fisch-Dämon", 120.0, 26.0, 24.0, 170.0, 150.0, 1.1, 1.4, 240.0, Beast("cannonAngler"), 60.0) },
        EnemyDef { charge: true, ..en("cannonEater", "Kanonen-Fresser-Dämon", 140.0, 28.0, 30.0, 110.0, 26.0, 0.7, 0.8, 260.0, Beast("cannonEater"), 60.0) },
        en("stormHarpy", "Sturm-Wind-Harpye-Konstrukt", 70.0, 18.0, 62.0, 140.0, 22.0, 0.4, 0.6, 160.0, Sheet("stormHarpy"), 15.0),
        EnemyDef { charge: true, ..en("wyvern", "Küsten-Wyvern · Schiffszerschmetterer", 520.0, 34.0, 50.0, 150.0, 34.0, 0.8, 1.0, 1400.0, Beast("wyvern"), 140.0) },
        EnemyDef { aoe: 72.0, ..en("orcCaptain", "Ork-Schlachter-Kapitän", 560.0, 36.0, 30.0, 130.0, 34.0, 0.9, 1.0, 1400.0, Sheet("orcCaptain"), 160.0) },
        EnemyDef { aoe: 88.0, ..en("bellConstruct", "Uhrwerk-Glocken-Matrosen-Konstrukt", 600.0, 34.0, 24.0, 130.0, 40.0, 1.1, 1.1, 1500.0, Sheet("bellConstruct"), 200.0) },
        en("abyssPirate", "Tiefen-Abgrund-Pirat", 100.0, 22.0, 36.0, 120.0, 26.0, 0.55, 0.6, 180.0, Sheet("abyssPirate"), 35.0),
        EnemyDef { ranged: true, shot: "soul", volley: 3, ..en("voodoo", "Voodoo-Mutanten-Kapitän", 160.0, 22.0, 30.0, 160.0, 140.0, 0.9, 1.0, 420.0, Sheet("voodoo"), 60.0) },
        EnemyDef { ranged: true, shot: "cannon", volley: 3, ..en("turtleWorm", "Schild-Kröten-Festungs-Wurm", 720.0, 30.0, 18.0, 170.0, 160.0, 1.2, 1.3, 1800.0, Beast("turtleWorm"), 260.0) },
        EnemyDef { aoe: 80.0, ..en("trueMimic", "Mimic-Kapitäns wahre Gestalt", 650.0, 38.0, 34.0, 130.0, 40.0, 0.9, 0.9, 1800.0, Beast("trueMimic"), 200.0) },
    ]
}

pub struct King {
    pub key: &'static str,
    pub zone: &'static str,
    pub name: &'static str,
    pub monster: &'static str,
    pub sheet: &'static str,
    pub beast: &'static str,
    pub hp: f32,
    pub dmg: f32,
    pub figurehead: &'static str,
    pub pearls: f32,
}
pub const KINGS: [King; 4] = [
    King { key: "fire", zone: "asche", name: "Admiral Brandvogt, der Glutkönig", monster: "Brandvogt, Dämonen-Kapitän-Mantikor", sheet: "kingFire", beast: "manticore", hp: 1300.0, dmg: 30.0, figurehead: "figurehead_fire", pearls: 4000.0 },
    King { key: "ice", zone: "frost", name: "Königin Ysra Frostweh", monster: "Ysra, Abgrund-Gorgonen-Königin", sheet: "kingIce", beast: "gorgonQueen", hp: 1250.0, dmg: 28.0, figurehead: "figurehead_ice", pearls: 4000.0 },
    King { key: "wind", zone: "raben", name: "Kapitän Rabensturm, der Sturmkönig", monster: "Rabensturm, Uhrwerk-Sturm-Monster", sheet: "kingWind", beast: "clockStorm", hp: 1200.0, dmg: 27.0, figurehead: "figurehead_wind", pearls: 4000.0 },
    King { key: "earth", zone: "mangroven", name: "Morgrim Korallenhand, König der Tiefe", monster: "Morgrim, Kraken-Basilisk-Chimäre", sheet: "kingEarth", beast: "krakenBasilisk", hp: 1450.0, dmg: 32.0, figurehead: "figurehead_earth", pearls: 4000.0 },
];
pub fn king(k: &str) -> &'static King {
    KINGS.iter().find(|x| x.key == k).unwrap_or(&KINGS[0])
}
pub const MEGA_NAME: &str = "Malakor, der Ertrunkene König";
pub const MEGA_NAME2: &str = "Malakor, der Mondfresser";
pub const MEGA_HP: f32 = 2400.0;
pub const MEGA_HP2: f32 = 2800.0;
pub const MEGA_DMG: f32 = 32.0;
pub const MEGA_PEARLS: f32 = 20000.0;
pub fn el_col(el: &str) -> [f32; 3] {
    match el {
        "fire" => [1.0, 0.45, 0.15],
        "ice" => [0.55, 0.85, 1.0],
        "wind" => [0.85, 0.92, 1.0],
        _ => [0.55, 0.9, 0.4],
    }
}
pub fn el_name(el: &str) -> &'static str {
    match el {
        "fire" => "Glut",
        "ice" => "Frost",
        "wind" => "Sturm",
        _ => "Tiefe",
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct LookIdx {
    #[serde(default)]
    pub body: i32,
    #[serde(default)]
    pub skin: i32,
    #[serde(default)]
    pub hair: i32,
    #[serde(default, rename = "hairCol")]
    pub hair_col: i32,
    #[serde(default)]
    pub beard: i32,
    #[serde(default)]
    pub hat: i32,
    #[serde(default)]
    pub coat: i32,
    #[serde(default)]
    pub patch: i32,
    /// 0 Mann, 1 Frau
    #[serde(default)]
    pub female: i32,
}
impl LookIdx {
    pub fn arr(&self) -> [i32; 9] {
        [self.body, self.skin, self.hair, self.hair_col, self.beard, self.hat, self.coat, self.patch, self.female]
    }
    pub fn set(&mut self, i: usize, v: i32) {
        match i {
            0 => self.body = v,
            1 => self.skin = v,
            2 => self.hair = v,
            3 => self.hair_col = v,
            4 => self.beard = v,
            5 => self.hat = v,
            6 => self.coat = v,
            7 => self.patch = v,
            _ => self.female = v,
        }
    }
    pub fn default_look() -> Self {
        LookIdx { body: 0, skin: 1, hair: 1, hair_col: 5, beard: 1, hat: 1, coat: 0, patch: 0, female: 0 }
    }
    /// Name eines Ertrunkenen aus Vor- und zusammengesetztem Beinamen (Zufallsgenerator)
    pub fn random_name(female: bool, r: &mut dyn FnMut() -> f32) -> String {
        const MEN: [&str; 20] = ["Jorek", "Hagen", "Tarvin", "Bram", "Corvin", "Edric", "Ulf", "Morten", "Kaspar", "Lorenz", "Anselm", "Ivar", "Gorm", "Severin", "Ruben", "Konrad", "Silas", "Matthis", "Arvid", "Bastian"];
        const WOMEN: [&str; 20] = ["Isolde", "Mara", "Elva", "Runa", "Sigrun", "Liska", "Wanda", "Thea", "Ylva", "Greta", "Alwine", "Ronja", "Freya", "Hedda", "Marla", "Senta", "Kalla", "Imke", "Brida", "Nele"];
        const A: [&str; 20] = ["Sturm", "Salz", "Teer", "Nebel", "Anker", "Grau", "Kraken", "Möwen", "Krähen", "Knochen", "Rost", "Tang", "Fels", "Schwarz", "Eisen", "Blut", "Asche", "Tiefen", "Wellen", "Gischt"];
        const B: [&str; 15] = ["wind", "auge", "hand", "zahn", "herz", "wasser", "fuß", "bart", "klinge", "dorn", "segel", "haken", "schlund", "mut", "grab"];
        let mut k = |n: usize| ((r() * n as f32) as usize).min(n - 1);
        let first = if female { WOMEN[k(20)] } else { MEN[k(20)] };
        // „Bart“ passt nicht zu jeder: Frauen bekommen einen anderen zweiten Teil
        let mut b = B[k(15)];
        if female && b == "bart" {
            b = "dorn";
        }
        format!("{first} {}{b}", A[k(20)])
    }
    /// zufälliges Aussehen (Zufallsgenerator im Editor); `r` liefert Zufallszahlen 0..1
    pub fn random(r: &mut dyn FnMut() -> f32) -> Self {
        let mut k = |n: i32| ((r() * n as f32) as i32).min(n - 1);
        let female = k(2);
        LookIdx {
            body: k(2),
            skin: k(4),
            // Frauen tragen öfter langes Haar oder einen Zopf
            hair: if female == 1 { [1, 2, 2, 3, 3, 4][k(6) as usize] } else { k(5) },
            hair_col: k(6),
            beard: if female == 1 { 0 } else { k(4) },
            hat: k(5),
            coat: k(6),
            patch: if k(5) == 0 { 1 } else { 0 },
            female,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Stats {
    pub vit: i32,
    pub end: i32,
    pub str: i32,
    pub dex: i32,
    pub fai: i32,
}
impl Stats {
    pub fn get(&self, k: &str) -> i32 {
        match k {
            "vit" => self.vit,
            "end" => self.end,
            "str" => self.str,
            "dex" => self.dex,
            _ => self.fai,
        }
    }
    pub fn inc(&mut self, k: &str) {
        match k {
            "vit" => self.vit += 1,
            "end" => self.end += 1,
            "str" => self.str += 1,
            "dex" => self.dex += 1,
            _ => self.fai += 1,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Stain {
    pub x: f32,
    pub y: f32,
    pub pearls: i64,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Save {
    #[serde(default)]
    pub version: i32,
    pub name: String,
    #[serde(default)]
    pub look: LookIdx,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub gift: String,
    #[serde(default)]
    pub weapon: String,
    #[serde(default)]
    pub off: String,
    #[serde(default)]
    pub weapon_level: i32,
    #[serde(default)]
    pub owned: Vec<String>,
    #[serde(default)]
    pub stats: Stats,
    #[serde(default)]
    pub level: i32,
    #[serde(default)]
    pub pearls: i64,
    #[serde(default)]
    pub flasks_max: i32,
    #[serde(default)]
    pub phials_max: i32,
    #[serde(default)]
    pub bullets: i32,
    #[serde(default)]
    pub bombs: i32,
    #[serde(default)]
    pub shards: i32,
    #[serde(default)]
    pub spells: Vec<String>,
    #[serde(default)]
    pub spell: usize,
    #[serde(default)]
    pub items: HashMap<String, bool>,
    #[serde(default)]
    pub picked: Vec<String>,
    #[serde(default)]
    pub chests: Vec<String>,
    #[serde(default)]
    pub last_fire: String,
    #[serde(default)]
    pub lit_fires: Vec<String>,
    #[serde(default)]
    pub stain: Option<Stain>,
    /// Cheat „Unendlich Perlen“: Some(Perlen vor dem Einschalten)
    #[serde(default)]
    pub inf_pearls: Option<i64>,
    #[serde(default)]
    pub kings: HashMap<String, bool>,
    #[serde(default)]
    pub figureheads: HashMap<String, bool>,
    #[serde(default)]
    pub mounted: HashMap<String, bool>,
    /// Endkampf gewonnen (Malakor besiegt); Schlüssel im Spielstand bleibt „megalodon“
    #[serde(default, rename = "megalodon")]
    pub end_won: bool,
    /// das Erwachen im Sarg ist gesehen
    #[serde(default)]
    pub woke: bool,
    /// Prolog läuft noch (Wrackzwinger); alte Spielstände ohne das Feld haben ihn hinter sich
    #[serde(default)]
    pub prolog: bool,
    /// die Riesige Meeresspinne ist erschlagen
    #[serde(default)]
    pub spider: bool,
    /// Prolog-Fundstellen (Bit 1–3 Erinnerungen, 4 Kokon, 5 Totenglocke; `game/prolog.rs`)
    #[serde(default)]
    pub prolog_lore: u8,
    /// Prolog-Ablauf (29.11.): Galgentor offen/zu, Rastfeuer, Gehenkter, Festungs-Finale (`prolog::Q_*`)
    #[serde(default)]
    pub prolog_quest: u8,
    /// Flaschenschiff vom Geisterkapitän am Galgenstrand (noch nicht ins Meer geworfen)
    #[serde(default)]
    pub bottle: bool,
    /// Siedlungen, die dem Spieler feindlich gesinnt sind (Schlüssel wie „asche“, „raben“, „hain“);
    /// an der Sündenstatue der Glutwacht kauft man Frieden
    #[serde(default)]
    pub hostile: Vec<String>,
    /// das Schiff ist schon einmal aus der Tiefe gestiegen (danach ruft man es an jedem Steg);
    /// Spielstände vor v7 hatten es von Anfang an
    #[serde(default)]
    pub ship_raised: bool,
    /// Schiffsausbauten beim Schiffsmeister (0..=20, `SHIP_MAX`)
    #[serde(default)]
    pub ship_speed: i32,
    #[serde(default)]
    pub ship_def: i32,
    #[serde(default)]
    pub ship_atk: i32,
    /// besiegte Seebosse (Wrack erbeutet)
    #[serde(default)]
    pub sea_kings: HashMap<String, bool>,
    /// Seeschlacht am Ende der Welt gewonnen (die Insel ist aufgetaucht)
    #[serde(default)]
    pub end_naval: bool,
    #[serde(default)]
    pub crew: Vec<String>,
    /// Neues Spiel+: Anzahl abgeschlossener Fahrten (0 = erste Fahrt)
    #[serde(default)]
    pub ng: i32,
    #[serde(default)]
    pub talked: HashMap<String, i32>,
    #[serde(default)]
    pub ship_dock: String,
    #[serde(default)]
    pub explored: Vec<String>,
    /// Seekarte: aufgedeckte Felder (je CHART_CELL × CHART_CELL Kacheln) als Bits
    #[serde(default)]
    pub chart: Vec<u8>,
    #[serde(default)]
    pub deaths: i32,
    /// Versalzung: jeder Tod lagert Salz ein (je −5 % Leben, höchstens 5); ein Königs- oder Seeboss-Sieg spült es fort
    #[serde(default)]
    pub salt: i32,
    /// Wiedergänger: stirbt man, bevor man den Perlenfleck zurückgeholt hat, steht der alte Leichnam
    /// dort als Gegner wieder auf und hält dessen Perlen fest
    #[serde(default)]
    pub revenant: Option<Stain>,
    #[serde(default)]
    pub play_time: f64,
    #[serde(default)]
    pub created_at: f64,
}

pub struct Derived {
    pub max_hp: f32,
    pub max_st: f32,
    pub max_mp: f32,
    pub spell_dmg: f32,
    pub dmg: f32,
    pub off_dmg: f32,
    pub armor: f32,
    pub st_regen: f32,
}
/// Anteil des Lebens, den die Versalzung übrig lässt (1 = kein Salz)
pub fn salt_k(s: &Save) -> f32 {
    1.0 - 0.05 * s.salt.clamp(0, 5) as f32
}

pub fn derived(s: &Save) -> Derived {
    let w = weapon(&s.weapon);
    let sc = s.stats.get(w.scale) as f32;
    let lvl = s.weapon_level as f32;
    let has = |k: &str| s.items.contains_key(k);
    Derived {
        max_hp: ((60.0 + s.stats.vit as f32 * 9.0 + if has("frostMantle") { 30.0 } else { 0.0 }) * salt_k(s)).round(),
        max_st: (55.0 + s.stats.end as f32 * 7.0 + if has("shellHorn") { 20.0 } else { 0.0 }).round(),
        max_mp: (40.0 + s.stats.fai as f32 * 6.0 + if has("bolt") { 20.0 } else { 0.0 } + if has("iceGlass") { 15.0 } else { 0.0 } + if has("voodooDoll") { 10.0 } else { 0.0 }).round(),
        spell_dmg: ((18.0 + s.stats.fai as f32 * 4.5) * if has("iceGlass") { 1.1 } else { 1.0 } * if has("voodooDoll") { 1.1 } else { 1.0 }).round(),
        dmg: (w.dmg * (0.7 + sc * 0.06) * (1.0 + lvl * 0.12) * if has("emberHeart") { 1.1 } else { 1.0 } * if has("weaverFang") { 1.1 } else { 1.0 }).round(),
        off_dmg: match offhand(&s.off) {
            Some(o) => (o.dmg * (0.75 + if s.off == "tide" { s.stats.fai } else { s.stats.dex } as f32 * 0.05)).round(),
            None => 0.0,
        },
        armor: if s.items.contains_key("ring") { 0.88 } else { 1.0 } * if s.items.contains_key("bogTonic") { 0.92 } else { 1.0 } * if has("weaverSilk") { 0.9 } else { 1.0 },
        st_regen: if s.items.contains_key("coat") { 1.3 } else { 1.0 } * if s.items.contains_key("ravenFeather") { 1.2 } else { 1.0 },
    }
}
/// Neues Spiel+: Lebenspunkte der Gegner je Fahrt
pub fn ng_hp(s: &Save) -> f32 {
    1.0 + 0.5 * s.ng.max(0) as f32
}
/// Neues Spiel+: Schaden der Gegner je Fahrt
pub fn ng_dmg(s: &Save) -> f32 {
    1.0 + 0.3 * s.ng.max(0) as f32
}
/// Händler der Siedlungen: Schlüssel, Siedlung, Händler, Waren (Gegenstand, Preis, einmalig)
pub struct ShopDef {
    pub key: &'static str,
    pub town: &'static str,
    pub name: &'static str,
    pub goods: &'static [(&'static str, i64, bool)],
}
pub const SHOPS: [ShopDef; 4] = [
    ShopDef { key: "asche", town: "Glutgrund", name: "Schmiedin Ilka", goods: &[("emberHeart", 5000, true), ("glowRum", 7000, true), ("fireball", 6000, true), ("bombs", 260, false)] },
    ShopDef { key: "frost", town: "Reifstein", name: "Pelzhändlerin Wendla", goods: &[("frostMantle", 4500, true), ("iceGlass", 4000, true), ("phial", 2500, false)] },
    ShopDef { key: "raben", town: "Rabenwacht", name: "Kartenhändler Orrin", goods: &[("stormCompass", 6000, true), ("ravenFeather", 3500, true), ("shellHorn", 2500, true), ("driftCharm", 3200, true), ("bullets", 130, false)] },
    ShopDef { key: "mangroven", town: "Moorhain", name: "Kräuterhexe Mabel", goods: &[("bogTonic", 4000, true), ("voodooDoll", 5000, true), ("phial", 2800, false), ("bombs", 300, false)] },
];
pub fn shop_def(k: &str) -> &'static ShopDef {
    SHOPS.iter().find(|s| s.key == k).unwrap_or(&SHOPS[0])
}
/// Perlenstand bei „Unendlich Perlen“
pub const INF_PEARLS: i64 = 999_999_999;

/// Schiffsausbauten beim Schiffsmeister: höchste Stufe je Kategorie (Tempo, Verteidigung, Angriff).
/// Bis Stufe 10 wirken die Stufen wie früher, darüber etwas schwächer.
pub const SHIP_MAX: i32 = 20;
fn ship_lo(l: i32) -> f32 {
    l.clamp(0, 10) as f32
}
fn ship_hi(l: i32) -> f32 {
    (l.clamp(0, SHIP_MAX) - 10).max(0) as f32
}
/// Fahrt: +6 % je Stufe bis 10, darüber +3 %
pub fn ship_speed_mul(l: i32) -> f32 {
    1.0 + 0.06 * ship_lo(l) + 0.03 * ship_hi(l)
}
/// Wendigkeit: +4 % je Stufe bis 10, darüber +2 %
pub fn ship_turn_mul(l: i32) -> f32 {
    1.0 + 0.04 * ship_lo(l) + 0.02 * ship_hi(l)
}
/// Rumpf: 120 + 24 je Stufe bis 10, darüber +16
pub fn ship_hull(l: i32) -> f32 {
    120.0 + 24.0 * ship_lo(l) + 16.0 * ship_hi(l)
}
/// Anteil des Schadens, den das Schiff nimmt: −4 % je Stufe bis 10, darüber −2 % (Stufe 20: 40 %)
pub fn ship_dmg_taken(l: i32) -> f32 {
    1.0 - 0.04 * ship_lo(l) - 0.02 * ship_hi(l)
}
/// Breitseiten und Crew-Geschütze: +12 % je Stufe bis 10, darüber +8 %
pub fn ship_atk_mul(l: i32) -> f32 {
    1.0 + 0.12 * ship_lo(l) + 0.08 * ship_hi(l)
}
/// Perlenstand als Text („unendlich“ beim Cheat)
pub fn pearl_str(s: &Save) -> String {
    if s.inf_pearls.is_some() { "unendlich".into() } else { s.pearls.to_string() }
}
pub fn level_cost(level: i32) -> i64 {
    (120.0 * 1.1f64.powi(level)).round() as i64
}
pub fn upgrade_cost(lvl: i32) -> (i64, i32) {
    ((600.0 * 1.6f64.powi(lvl)).round() as i64, lvl + 1)
}

pub fn new_save(name: &str, look: LookIdx, origin: &str, gift: &str, now: f64) -> Save {
    let o = ORIGINS.iter().find(|x| x.id == origin).unwrap_or(&ORIGINS[0]);
    Save {
        version: 7,
        name: name.to_string(),
        look,
        origin: o.id.into(),
        gift: gift.into(),
        weapon: o.weapon.into(),
        off: o.off.into(),
        weapon_level: 0,
        owned: vec![o.weapon.into()],
        stats: Stats { vit: o.stats[0], end: o.stats[1], str: o.stats[2], dex: o.stats[3], fai: o.stats[4] },
        level: o.level,
        pearls: if gift == "pearl" { 1 } else { 0 },
        flasks_max: 3 + if gift == "rum" { 1 } else { 0 },
        phials_max: 1,
        bullets: if o.off == "pistol" { 8 } else { 0 },
        bombs: if gift == "bombs" { 5 } else { 0 },
        shards: 0,
        spells: vec!["bolt".into()],
        spell: 0,
        items: HashMap::new(),
        picked: vec![],
        chests: vec![],
        last_fire: "kueste".into(),
        lit_fires: vec![],
        stain: None,
        inf_pearls: None,
        kings: HashMap::new(),
        figureheads: HashMap::new(),
        mounted: HashMap::new(),
        end_won: false,
        woke: false,
        prolog: true,
        spider: false,
        prolog_lore: 0,
        prolog_quest: 0,
        bottle: false,
        hostile: vec![],
        ship_raised: false,
        ship_speed: 0,
        ship_def: 0,
        ship_atk: 0,
        sea_kings: HashMap::new(),
        end_naval: false,
        crew: vec![],
        ng: 0,
        talked: HashMap::new(),
        ship_dock: "kueste".into(),
        explored: if gift == "chart" { ["kueste", "hain", "asche", "frost", "raben", "mangroven"].iter().map(|s| s.to_string()).collect() } else { vec!["kueste".into()] },
        chart: vec![],
        deaths: 0,
        salt: 0,
        revenant: None,
        play_time: 0.0,
        created_at: now,
    }
}

const FIRES: [&str; 11] = ["kueste", "hain", "asche", "asche2", "frost", "frost2", "raben", "raben2", "mangroven", "mangroven2", "ende"];
/// Gültige Feuer: die festen und die der wilden Inseln („w12“)
fn fire_ok(f: &str) -> bool {
    FIRES.contains(&f) || (f.len() > 1 && f.starts_with('w') && f[1..].chars().all(|c| c.is_ascii_digit()))
}

/// Seekarte: Feldgröße in Kacheln und Felder je Zeile/Spalte
pub const CHART_CELL: i32 = 16;
pub const CHART_W: i32 = (crate::world::MW + CHART_CELL - 1) / CHART_CELL;
pub const CHART_H: i32 = (crate::world::MH + CHART_CELL - 1) / CHART_CELL;
pub fn chart_has(c: &[u8], x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || x >= CHART_W || y >= CHART_H {
        return false;
    }
    let i = (y * CHART_W + x) as usize;
    c.get(i / 8).is_some_and(|b| b & (1 << (i % 8)) != 0)
}
/// Feld aufdecken; true, wenn es neu ist
pub fn chart_set(c: &mut Vec<u8>, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || x >= CHART_W || y >= CHART_H {
        return false;
    }
    let n = ((CHART_W * CHART_H) as usize).div_ceil(8);
    if c.len() < n {
        c.resize(n, 0);
    }
    let i = (y * CHART_W + x) as usize;
    let fresh = c[i / 8] & (1 << (i % 8)) == 0;
    c[i / 8] |= 1 << (i % 8);
    fresh
}
/// Alle Felder um einen Kachelpunkt (Radius in Feldern) aufdecken; true, wenn eines neu ist
pub fn chart_reveal(c: &mut Vec<u8>, tx: i32, ty: i32, r: i32) -> bool {
    let (cx, cy) = (tx.div_euclid(CHART_CELL), ty.div_euclid(CHART_CELL));
    let mut any = false;
    for y in -r..=r {
        for x in -r..=r {
            if x * x + y * y <= r * r + r {
                any |= chart_set(c, cx + x, cy + y);
            }
        }
    }
    any
}

/// Ältere/fehlerhafte Spielstände reparieren.
pub fn migrate(s: &mut Save) {
    let old = s.version;
    s.version = 7;
    if old < 4 {
        // v4: Karte vergrößert, alles um (80, 60) Kacheln verschoben
        if let Some(st) = s.stain.as_mut() {
            st.x += (80 * crate::world::TS) as f32;
            st.y += (60 * crate::world::TS) as f32;
        }
    }
    if old < 5 {
        // v5: Welt verzehnfacht. Der Archipel liegt jetzt in der Mitte, das Ende der Welt in der
        // neuen Südost-Ecke: Perlenfleck und aufgehobene Gegenstände („id@x,y“) mitverschieben.
        let shift = |tx: i32, ty: i32| -> (i32, i32) {
            if tx >= 404 && ty >= 300 {
                (tx + crate::world::END_OFF.0, ty + crate::world::END_OFF.1)
            } else {
                (tx + crate::world::CORE.0, ty + crate::world::CORE.1)
            }
        };
        let ts = crate::world::TS as f32;
        if let Some(st) = s.stain.as_mut() {
            let (tx, ty) = ((st.x / ts).floor() as i32, (st.y / ts).floor() as i32);
            let (nx, ny) = shift(tx, ty);
            st.x += (nx - tx) as f32 * ts;
            st.y += (ny - ty) as f32 * ts;
        }
        for p in s.picked.iter_mut() {
            if let Some((id, pos)) = p.split_once('@') {
                if let Some((a, b)) = pos.split_once(',') {
                    if let (Ok(tx), Ok(ty)) = (a.parse::<i32>(), b.parse::<i32>()) {
                        let (nx, ny) = shift(tx, ty);
                        *p = format!("{id}@{nx},{ny}");
                    }
                }
            }
        }
    }
    if old < 6 {
        // v6: die Inseln liegen strahlenförmig um die Glutwacht, die wilden Inseln sind neu
        // (größer, Schlüssel „i<n>“ statt „w<n>“). Fleck und Fundstücke auf den festen Inseln
        // ziehen mit ihrer Insel um; Spuren der alten wilden Inseln verfallen.
        const OLD: [(&str, i32, i32, i32, i32); 6] = [
            ("kueste", 888, 740, 46, 26),
            ("hain", 888, 652, 36, 33),
            ("asche", 996, 640, 42, 30),
            ("frost", 784, 598, 44, 32),
            ("raben", 784, 716, 44, 32),
            ("mangroven", 996, 736, 42, 30),
        ];
        let moved = |tx: i32, ty: i32| -> Option<(i32, i32)> {
            for (k, ox, oy, rx, ry) in OLD {
                if (tx - ox).abs() <= rx + 8 && (ty - oy).abs() <= ry + 8 {
                    let d = crate::world::ZONES.iter().find(|z| z.def().key == k)?.def();
                    return Some((tx + d.cx - ox, ty + d.cy - oy));
                }
            }
            None
        };
        let in_end = |tx: i32, ty: i32| tx >= crate::world::END_X0 - 8 && ty >= crate::world::END_Y0 - 8;
        let ts = crate::world::TS as f32;
        if let Some(st) = s.stain.as_mut() {
            let (tx, ty) = ((st.x / ts).floor() as i32, (st.y / ts).floor() as i32);
            if let Some((nx, ny)) = moved(tx, ty) {
                st.x += (nx - tx) as f32 * ts;
                st.y += (ny - ty) as f32 * ts;
            }
        }
        s.picked = s
            .picked
            .iter()
            .filter_map(|p| {
                let (id, pos) = p.split_once('@')?;
                let (a, b) = pos.split_once(',')?;
                let (tx, ty) = (a.parse::<i32>().ok()?, b.parse::<i32>().ok()?);
                if in_end(tx, ty) {
                    return Some(p.clone());
                }
                moved(tx, ty).map(|(nx, ny)| format!("{id}@{nx},{ny}"))
            })
            .collect();
        let wild = |k: &String| k.starts_with('w') && k[1..].chars().next().is_some_and(|c| c.is_ascii_digit());
        s.lit_fires.retain(|f| !wild(f));
        s.explored.retain(|k| !wild(k));
        s.chests.retain(|c| !wild(c));
        if wild(&s.last_fire) {
            s.last_fire = "hain".into();
        }
        if wild(&s.ship_dock) {
            s.ship_dock = "hain".into();
        }
        // die Seekarte neu aufdecken (beim Laden um die erkundeten festen Inseln)
        s.chart.clear();
    }
    if old < 7 {
        // v7: das Schiff ruht in der Tiefe und steigt erst auf, wenn man das Flaschenschiff des
        // Geisterkapitäns ins Meer wirft – ältere Fahrten hatten ihr Schiff schon
        s.ship_raised = true;
    }
    if s.weapon.is_empty() {
        s.weapon = "cutlass".into();
    }
    if s.off.is_empty() {
        s.off = "none".into();
    }
    if s.owned.is_empty() {
        s.owned = vec![s.weapon.clone()];
    }
    if s.phials_max == 0 {
        s.phials_max = 1;
    }
    if s.flasks_max == 0 {
        s.flasks_max = 3;
    }
    if s.spells.is_empty() {
        s.spells = vec!["bolt".into()];
    }
    if s.spell >= s.spells.len() {
        s.spell = 0;
    }
    if s.ship_dock.is_empty() {
        s.ship_dock = "kueste".into();
    }
    if !fire_ok(&s.last_fire) {
        s.last_fire = "kueste".into();
    }
    s.lit_fires.retain(|f| fire_ok(f));
    if s.explored.is_empty() {
        s.explored = vec!["kueste".into()];
    }
    let l = &mut s.look;
    l.coat = l.coat.rem_euclid(6);
    l.skin = l.skin.rem_euclid(4);
    l.hair = l.hair.rem_euclid(5);
    l.hair_col = l.hair_col.rem_euclid(6);
    l.beard = l.beard.rem_euclid(4);
    l.hat = l.hat.rem_euclid(5);
    l.body = l.body.rem_euclid(2);
    l.patch = if l.patch != 0 { 1 } else { 0 };
}

pub struct Crew {
    pub el: &'static str,
    pub name: &'static str,
    pub song: &'static str,
    pub song_name: &'static str,
}
pub const CREW: [Crew; 4] = [
    Crew { el: "fire", name: "Kanonierin Asra", song: "glut", song_name: "Glutwind" },
    Crew { el: "ice", name: "Navigatorin Lene", song: "frost", song_name: "Eisige Leine" },
    Crew { el: "wind", name: "Bootsmann Kalo", song: "sturm", song_name: "Rabensturm" },
    Crew { el: "earth", name: "Zimmermann Ode", song: "tiefe", song_name: "Tiefer Grund" },
];
pub fn crew(el: &str) -> &'static Crew {
    CREW.iter().find(|c| c.el == el).unwrap_or(&CREW[0])
}
