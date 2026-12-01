//! Dialoge (wenige Worte, viel Ungesagtes) und die Dienste der NPCs. Aktionen sind `Cmd`-Werte,
//! die das Spiel nach der Auswahl ausführt.

use super::data::*;
use super::Game;
use super::prolog;

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    None,
    EndTalk,
    Talk(usize),
    TalkPages(Vec<String>),
    Recruit(&'static str),
    LevelMenu,
    LevelStat(usize),
    UpgradeWeapon,
    WeaponShop,
    BuyWeapon(usize),
    Shop,
    Buy(&'static str, i64),
    RestMenu(usize),
    TravelMenu(usize),
    TravelTo(usize),
    Stand,
    Legend,
    Map,
    Close,
    Pause,
    Stats,
    Options,
    ToTitle,
    Cheat,
    ShipMenu,
    ShipUp(usize),
    /// Neues Spiel+ beginnen
    NewGamePlus,
    /// Fortschrittsübersicht
    Progress,
    /// Debug-Menü und seine Einträge (Art, Element)
    Debug,
    DebugGive(&'static str, &'static str),
    /// Laden eines Siedlungshändlers
    ShopAt(&'static str),
    /// das Flaschenschiff vom Geisterkapitän annehmen
    TakeBottle,
    /// an der Sündenstatue Frieden mit einer Siedlung erkaufen
    Atone(&'static str),
    /// Prolog: eine der drei Gaben der Weberin wählen
    Gift(u8),
    /// Prolog: mit dem Fährmann übersetzen (La Isla Alegre ↔ La Isla Oscura)
    Ferry,
}

#[derive(Clone)]
pub struct Choice {
    pub label: String,
    pub cmd: Cmd,
    pub disabled: bool,
}
pub fn ch(label: &str, cmd: Cmd) -> Choice {
    Choice { label: label.into(), cmd, disabled: false }
}

pub struct Script {
    pub pages: Vec<String>,
    pub choices: Vec<Choice>,
}
fn pages(p: &[&str]) -> Vec<String> {
    p.iter().map(|s| s.to_string()).collect()
}

#[derive(Clone)]
pub struct Entry {
    pub label: String,
    pub right: String,
    pub desc: String,
    pub disabled: bool,
    pub cmd: Cmd,
}
pub fn entry(label: &str, right: &str, desc: &str, disabled: bool, cmd: Cmd) -> Entry {
    Entry { label: label.into(), right: right.into(), desc: desc.into(), disabled, cmd }
}

const FIGS: [&str; 4] = ["fire", "ice", "wind", "earth"];

pub fn dialog_for(g: &mut Game, ni: usize) -> Script {
    // feindliche Siedlung: kein Wort, kein Handel
    if g.npc_refuses(ni) {
        return Script {
            pages: pages(&["„Mörder! Mit dir rede ich nicht.“", "„Geh zur Sündenstatue in der Glutwacht und tu Buße – vorher siehst du hier keine Ware und kein freundliches Gesicht.“"]),
            choices: vec![],
        };
    }
    let def = g.npcs[ni].def.clone();
    let s = &mut g.save;
    let missing = FIGS.iter().filter(|f| !s.mounted.get(**f).copied().unwrap_or(false)).count();
    let wrecks_missing = FIGS.iter().filter(|f| !s.sea_kings.get(**f).copied().unwrap_or(false)).count();
    let n = s.talked.entry(def.id.to_string()).or_insert(0);
    let first = *n == 0;
    *n += 1;
    let bye = ch("Lebewohl", Cmd::EndTalk);
    match def.dialog {
        "prolog" => Script {
            pages: if first {
                pages(&[
                    "Du … du atmest noch? Dann hat die See dich auch hier heraufgespuckt.",
                    "Das ist der Wrackzwinger. Mauern ringsum, so hoch, dass kein Ertrunkener je darüber kam. Im Süden nur der Abbruch über dem schwarzen Wasser.",
                    "Sie zieht die Schiffe die Klippe herauf und spinnt sie ein. Uns auch. Die Spinne … sie lauert unten an der Klippe, beim großen Fall.",
                    "Wer hier stirbt, den holt die See zurück, irgendwohin. Und wer sie erschlägt … für den steht am Fall ein Sarg bereit.",
                ])
            } else {
                pages(&["Geh … bevor sie wiederkommt.", "Beim Fall lauert sie, unten an der Klippe. Und neben dem Fall steht der Sarg."])
            },
            choices: vec![bye],
        },
        // Stillwasser: das helle Dorf der Ertrunkenen im Prolog; nach dem ersten Gespräch läutet die
        // Totenglocke (`prolog.rs`), danach bittet Klaas um seine Tochter Lene
        "prologKeeper" => Script {
            pages: if first {
                if s.prolog && s.prolog_lore & prolog::BELL == 0 {
                    g.plea_t = Some(-1.0);
                }
                pages(&[
                    "Na, endlich wach? Drei Nächte hast du an meinem Tresen geschlafen. Keine Sorge – hier wacht jeder einmal am Tresen auf.",
                    "Willkommen in Stillwasser, Ertrunkener. Hier ist immer Morgen, und das Bier schmeckt nach Salz. Beschwert hat sich noch keiner.",
                    "Weißt du, warum die Kneipe »Zur Letzten Flut« heißt? Einmal kommt eine Flut, die uns alle heimträgt. Seit der Mond nicht mehr ins Wasser schaut, kommt sie nicht. Also schenke ich aus und warte.",
                    "Nur eins macht mir Angst: die alte Glocke drüben am Mast auf dem Platz. Wenn sie läutet, gehen die Leute ans Wasser und kommen nicht wieder …",
                ])
            } else if s.prolog && s.prolog_lore & prolog::BELL != 0 && !s.items.contains_key("lenesCloth") {
                pages(&["Lene! Die Brücke über den Fluss, mitten im Dorf. Bitte, Fremder – beeil dich!"])
            } else if s.prolog && s.items.contains_key("lenesCloth") && !s.spider {
                pages(&[
                    "Ihr Tuch … nass und voller Schlamm. Und die Spur führt zum Tor hinaus, zu den Galgen?",
                    "Jesko hält das Galgentor, das große Tor in der Stadtmauer. Zeig ihm das Tuch, er lässt dich durch. Bring sie heim, Fremder. Die Runde geht auf mich – für immer.",
                ])
            } else {
                pages(&["Noch einen? Geht aufs Haus. Hier geht alles aufs Haus.", "Du willst also doch hinüber. Dann geh leise. Sie hört jeden Schritt.", "Und falls du je den Mond findest, Fremder … bring ihn zurück. Die Runde zur Letzten Flut geht auf mich."])
            },
            choices: vec![bye],
        },
        "prologGuest" => Script {
            pages: if first {
                pages(&[
                    "Prost, Neuer! Weißt du noch, wie du ertrunken bist? Ich nicht. Ist auch besser so.",
                    "Die See hat uns alle gefressen und hier wieder ausgespuckt. Seitdem trinken wir. Durst haben wir keinen – aber was soll man sonst tun?",
                ])
            } else {
                pages(&["Prost! … Ach, mein Krug ist leer. Er war schon immer leer."])
            },
            choices: vec![bye],
        },
        "prologGuest2" => Script {
            pages: if first {
                pages(&[
                    "Psst. Hörst du das? Nein? Dann ist sie gerade nicht hungrig.",
                    "Die Spinne, meine ich. Drüben auf der dunklen Insel, im Schlund. Früher war ich Bootsmann. Heute zähle ich, wer hinüberfährt – und wer zurückkommt.",
                ])
            } else {
                pages(&["Zurückgekommen ist noch keiner. Aber ich zähle trotzdem weiter."])
            },
            choices: vec![bye],
        },
        "prologDrinker" => Script {
            pages: if first {
                pages(&[
                    "Noch einen? Klaas schenkt aus, bis die Flut kommt. Die Flut kommt nie – also schenkt er ewig.",
                    "Komisch. Der Rum schmeckt nach Salz. Seit ich hier bin, schmeckt alles nach Salz.",
                ])
            } else {
                pages(&["Prost, Fremder. Auf die Letzte Flut."])
            },
            choices: vec![bye],
        },
        "prologDicer" => Script {
            pages: if first {
                pages(&[
                    "Würfelst du mit? Ich setze meinen Atem. Hab ihn eh nicht mehr gebraucht, seit das Schiff gesunken ist.",
                    "Merkwürdig: Ich werfe immer eine Sechs. Immer. Seit hundert Jahren. Es macht keinen Spaß mehr.",
                ])
            } else {
                pages(&["Sechs. Schon wieder. Natürlich."])
            },
            choices: vec![bye],
        },
        "prologDrunk" => Script {
            pages: if first {
                pages(&["Zzz … nur noch ein Glas … zzz … Mutter, die Segel … die Segel sind ganz schwarz …"])
            } else {
                pages(&["… zzz …"])
            },
            choices: vec![bye],
        },
        "prologWife" => Script {
            pages: if first {
                pages(&[
                    "Ist das nicht ein herrlicher Tag? Hier ist immer ein herrlicher Tag. Ich weiß gar nicht mehr, wann es zuletzt geregnet hat.",
                    "Mein Mann ist hinunter zu den Stegen gegangen, die Netze holen. Das ist schon eine Weile her. Aber er kommt bestimmt bald wieder.",
                ])
            } else {
                pages(&["Wenn du unten meinen Mann siehst – er trägt eine rote Mütze. Sag ihm, die Suppe wird kalt."])
            },
            choices: vec![bye],
        },
        "prologFisher" => Script {
            pages: if first {
                pages(&[
                    "Die Netze? Sind immer leer. Aber flicken muss man sie trotzdem, sonst weiß man nicht, wozu man noch da ist.",
                    "Nachts – wenn es hier je Nacht würde – höre ich es da unten rascheln. Viele Beine. Sehr viele Beine.",
                ])
            } else {
                pages(&["Leer. Wie immer. Geh lieber, bevor ich dir vom Rascheln erzähle."])
            },
            choices: vec![bye],
        },
        // der Fährmann: setzt von La Isla Alegre nach La Isla Oscura über und zurück
        "prologFerry" => Script {
            pages: if first {
                pages(&[
                    "Ich bin der Fährmann. Ich setze die Toten über – hinüber nach La Isla Oscura, wo das Wasser schwarz ist.",
                    "Ein Mädchen mit rotem Tuch? Letzte Nacht habe ich eins übergesetzt. Sie wollte nicht warten, bis die Flut kommt.",
                    "Steig ein, wenn du ihr folgen willst. Ich bringe dich auch wieder zurück.",
                ])
            } else {
                pages(&["Das Floß liegt bereit. Hinüber?"])
            },
            choices: vec![ch("Nach La Isla Oscura übersetzen", Cmd::Ferry), bye],
        },
        "prologFerry2" => Script {
            pages: if s.spider {
                pages(&["Die Wächterin schweigt. Der Sarg auf der Plattform über dem Schlund wartet auf dich – leg dich hinein, die Tiefe trägt dich weiter."])
            } else if s.prolog_lore & (1 << 4) != 0 {
                pages(&["Du hast sie gefunden. Es tut mir leid.", "Zurück nach Stillwasser? Oder hinauf zum Schlund, wo die Wächterin unter der Brücke lauert."])
            } else {
                pages(&["Zurück nach Stillwasser? Ich warte hier, solange du willst."])
            },
            choices: vec![ch("Zurück nach La Isla Alegre fahren", Cmd::Ferry), bye],
        },
        // Matrose Jesko hält das Galgentor (29.11.): erst mit Lenes Tuch zieht er das Gitter hoch
        "prologWarn" => Script {
            pages: if s.prolog && s.prolog_lore & prolog::BELL == 0 {
                pages(&[
                    "Halt, Ertrunkener. Hinter dem Galgentor führt der Weg hinunter zu den Stegen. Am Galgenplatz hängen sie, und am Fährsteg legt der Fährmann ab.",
                    "Das Gitter bleibt unten. Geh zurück in die Kneipe – Klaas schenkt jedem Neuen einen ein, und er weiß mehr als ich.",
                ])
            } else if s.prolog && !s.items.contains_key("lenesCloth") {
                pages(&[
                    "Die Totenglocke … sie hat alle ans Wasser gerufen. Klaas sucht seine Lene, sie war an der Brücke über den Fluss, mitten im Dorf.",
                    "Sieh nach ihr. Solange keiner weiß, wohin sie ist, bleibt das Gitter unten.",
                ])
            } else if s.prolog && s.prolog_quest & prolog::Q_GATE == 0 {
                s.prolog_quest |= prolog::Q_GATE;
                pages(&[
                    "Lenes Tuch? … Und die Spur führt zum Tor hinaus, hinunter zu den Stegen. Zum Fährmann.",
                    "Gut. Ich ziehe das Gitter hoch. Aber hinter dir lasse ich es fallen – was dort unten umgeht, darf nicht herauf.",
                    "Wenn du sie findest … sag ihr, Jesko hat am Tor gewartet. Und hüte dich vor dem Schlund drüben – unter der Brücke wartet die Spinne.",
                ])
            } else {
                pages(&["Geh. Ich halte das Tor. Ich würde selbst gehen – aber ich bin ja auch schon tot."])
            },
            choices: vec![bye],
        },
        "ghostCaptain" => Script {
            pages: if first {
                pages(&[
                    "Du hast mich zerschlagen … danke. Hundert Jahre hielt Malakors Fluch mich in diesen Knochen: Kapitän Kielholer, Wächter seiner Särge.",
                    "Jeden Ertrunkenen, den die Arme brachten, ließ ich auf den Haufen werfen. Du bist der Erste, der sich herausgekämpft hat. Komm näher – ich beiße nicht mehr.",
                    "Ich war Kapitän, wie du einer werden wirst. Mein Schiff schläft dort unten auf dem Grund, schwarz wie die Nacht, in der es sank.",
                    "Ich habe es in eine Flasche gebannt, als die Wellen über uns zusammenschlugen. Hier – nimm es.",
                    "Wenn du zum ersten Mal in See stechen willst, wirf die Flasche vom Steg ins Meer. Das Glas wird brechen, und dein Schiff steigt aus der Tiefe.",
                    "Danach musst du es nur noch rufen. An jedem Steg. Es kennt jetzt deine Stimme.",
                    "Und noch etwas: Malakor hat das Spiegelbild des Mondes gestohlen. Ohne den Mond steht die See still, und keiner von uns kommt hinüber. Hol ihn zurück – dann sehen wir uns auf der anderen Seite.",
                ])
            } else {
                pages(&["Nimm das Schiff. Mich hält hier nichts mehr außer ihm.", "Wirf die Flasche vom Steg ins Meer, wenn du ablegen willst."])
            },
            choices: vec![
                ch("Das Flaschenschiff annehmen", Cmd::TakeBottle),
                // die Weberin: die Meeresspinne des Prologs war die Fährfrau der Letzten Flut
                ch("Über die Spinne", Cmd::TalkPages(pages(&[
                    "Die Spinne aus dem Wrackzwinger? Sie ist keine Bestie. Sie war die Fährfrau der Flut – wir nannten sie die Weberin.",
                    "Sie wickelt die Toten ein, damit die Letzte Flut sie sanft hinübertragen kann. Seit die Flut ausbleibt, weiß sie nicht wohin mit ihnen. Also legt sie sie in Särge und wartet.",
                    if s.spider { "Du hast sie erschlagen – und ihr Geist hat dich zugedeckt und zu uns geschickt? Dann ist sie endlich frei. Wer trägt nun die Toten?" } else { "Du hast sie verschont? Gut. Wenn der Mond zurückkehrt, wird sie gebraucht." },
                ]))),
                bye,
            ],
        },
        "herald" => {
            if first {
                return Script {
                    pages: pages(&[
                        "Ah … noch einer, den die See wieder ausgespuckt hat.",
                        "Hör zu, Ertränkter. Nördlich von hier liegt die Glutwacht, die letzte Festung der Freibeuter. Dort brennt das Säbelfeuer.",
                        "Um das Feuer stehen vier leere Throne. Vier Könige der Geisterflotte tragen ihre Galionsfiguren in sich: Glut, Frost, Sturm und Tiefe.",
                        "Und draußen auf der See schlafen vier Ungeheuer, die einst Schiffe waren. Versenk sie, dann brennen ihre Schiffe im See der Festung.",
                        "Erst wenn die Throne besetzt sind und vier Schiffe im See brennen, öffnet sich der Strudel zum Ende der Welt.",
                        "Dort hat Malakor, der Ertrunkene König, sich verkrochen. Er wollte nicht hinüber, als er ertrank. Also fischte er das Spiegelbild des Mondes aus der See – denn an seinem Spiegelbild zieht der Mond die Gezeiten – und kettete es in den Bauch seines Holländers.",
                        "Seitdem steht das Meer still. Keine Ebbe, keine Flut. Und ohne die Letzte Flut, die die Ertrunkenen heimträgt, spuckt die See uns immer wieder aus. Dich auch.",
                        "Am Steg im Norden wartet ein Kapitän, der längst keiner mehr ist. Er hat etwas für dich – ohne Schiff kommst du hier nicht fort.",
                    ]),
                    choices: vec![bye],
                };
            }
            if missing == 0 {
                if wrecks_missing == 0 {
                    return Script { pages: pages(&["Der Strudel ruft dich. Mitten in der Glutwacht, zwischen den brennenden Schiffen. Fahr mit dem Schiff hinein.", "Und wenn du am Ende der Welt stehst … grüß Malakor nicht von mir. Hol den Mond zurück, Ertränkter. Dann kommt die Flut – und wir dürfen endlich gehen."]), choices: vec![bye] };
                }
                return Script {
                    pages: vec![
                        format!("Die Throne sind voll. Aber im Hafenbecken der Festung {} noch {wrecks_missing} Schiff{}.", if wrecks_missing > 1 { "fehlen" } else { "fehlt" }, if wrecks_missing > 1 { "e" } else { "" }),
                        "Die Ungeheuer schlafen weit draußen in den vier Himmelsrichtungen: Glutsee im Osten, Eismeer im Norden, Sturmsee im Westen, Tiefengrund im Süden.".into(),
                    ],
                    choices: vec![bye],
                };
            }
            Script {
                pages: vec![
                    format!("Noch {missing} Galionsfigur{}. Die Throne der Glutwacht warten.", if missing > 1 { "en fehlen" } else { " fehlt" }),
                    "Die Glut liegt im Nordosten, der Frost im Nordwesten. Rabenwacht im Südwesten, die Mangroven im Südosten.".into(),
                    "Und vergiss die See nicht. Dort draußen schlafen Dinge, die größer sind als jeder König.".into(),
                ],
                choices: vec![bye],
            }
        }
        "maid" => Script {
            pages: if first {
                pages(&["Willkommen in der Glutwacht, Ertränkter.", "Ich bin die Hüterin des Säbelfeuers. Bring mir Perlen, und ich gieße deine Seele in neue Stärke."])
            } else if missing > 0 {
                pages(&["Die Throne um das Feuer sind kalt. Sie warten auf ihre Gesichter."])
            } else if wrecks_missing > 0 {
                pages(&["Die Gesichter sind heimgekehrt. Doch der See ist noch nicht satt. Er will die Schiffe der vier Ungeheuer."])
            } else if s.end_won {
                pages(&["Der Mond hängt wieder am Himmel, und die Letzte Flut hat die Ertrunkenen heimgetragen. Hörst du, wie still es in der Festung geworden ist? Nur du bist geblieben – und ich, die das Feuer hütet.", "Doch die See vergisst nicht. Sie füllt sich wieder mit Königen und Ungeheuern, stärker als zuvor. Wenn du willst, beginnt deine Fahrt von vorn – du behältst alles, was du bist."])
            } else {
                pages(&["Hörst du es? Der See singt. Der Strudel ist offen. Fahr mit dem Schiff hinein – zwischen den Armen hindurch.", "Am Ende der Welt wartet Malakor, der Ertrunkene König, auf seinem Fliegenden Holländer. In dessen Bauch liegt der gestohlene Mond. Befreie ihn, und die Letzte Flut kommt."])
            },
            choices: [
                vec![ch("Stufe aufsteigen", Cmd::LevelMenu)],
                if s.end_won { vec![ch(&crate::game::ng_label(s.ng + 1), Cmd::NewGamePlus)] } else { vec![] },
                // wer sie ist, verrät sie nach und nach (Malakors ertrunkene Tochter)
                vec![ch("Über dich", Cmd::TalkPages(pages(if s.end_won {
                    &["Er wollte mich halten. Du hast mich gehen lassen.", "Doch ich bleibe beim Feuer, bis der letzte Ertrunkene heimgekehrt ist. Das bin ich ihm schuldig – und dir."]
                } else if missing == 0 {
                    &["Du hast es erraten, nicht wahr? Malakor ist mein Vater.", "Als die Letzte Flut kam, um mich zu holen, fischte er das Spiegelbild des Mondes aus dem Wasser. Kein Mond, keine Flut – kein Abschied.", "Er hat die ganze See angehalten, damit ich bleibe. Fahr zu ihm. Sag ihm, dass ich keine Angst mehr habe."]
                } else if missing <= 2 {
                    &["Als ich ertrank, sang mir mein Vater ein Lied. Ich höre es manchmal, wenn der Strudel unruhig ist.", "Er war Kapitän. Sein Schiff war schwarz, und es flog über das Wasser, als hätte es Angst, es zu berühren."]
                } else {
                    &["Ich? Ich hüte das Feuer. Länger, als die Festung steht.", "Mein Vater sagte immer: Wer das Licht hält, muss nie hinüber. Er hat sich geirrt."]
                })))],
                vec![ch("Über das Säbelfeuer", Cmd::TalkPages(pages(&["Das Feuer brennt auf den Klingen aller Kapitäne, die hier fielen. Es verlöscht nie ganz.", "Solange es brennt, kehrst du zurück. Wie wir alle. Das ist der Fluch der Glutwacht – und ihr Trost."]))),
                    ch("Über die Letzte Flut", Cmd::TalkPages(pages(&["Früher kam sie in jeder hundertsten Nacht: die Letzte Flut. Sie stieg leise, trug die Ertrunkenen hinüber und sank wieder.", "Dann stahl Malakor das Spiegelbild des Mondes, und die See hielt den Atem an. Keine Ebbe, keine Flut. Seitdem kehren wir zurück, immer wieder – weil uns nichts mehr fortträgt."]))),
                bye],
            ]
            .concat(),
        },
        "smith" => {
            let lvl = s.weapon_level;
            let (p, sh) = upgrade_cost(lvl);
            Script {
                pages: if first { pages(&["Mein Amboss ist aus einer Kanone gegossen. Er hat mehr Männer erschlagen als ich.", "Gezeitensplitter und Perlen. Dann härte ich dir die Klinge."]) } else { pages(&["Was soll es sein?"]) },
                choices: vec![
                    Choice { label: if lvl >= 5 { "Waffe ist vollendet".into() } else { format!("Waffe härten (+{}) · {p} Perlen, {sh} Splitter", lvl + 1) }, cmd: Cmd::UpgradeWeapon, disabled: lvl >= 5 },
                    ch("Waffen", Cmd::WeaponShop),
                    bye,
                ],
            }
        }
        "shipmaster" => Script {
            pages: if first {
                pages(&["Brack. Schiffsmeister der Glutwacht, seit das Feuer brennt.", "Bring mir Perlen, und ich mache aus deinem Kahn etwas, vor dem selbst die Könige der See ausweichen. Segel, Panzer, Kanonen – bis zur zwanzigsten Stufe."])
            } else {
                pages(&["Na, was soll's sein? Schneller, härter oder lauter?"])
            },
            choices: vec![ch("Schiff ausbauen", Cmd::ShipMenu), bye],
        },
        "merchant" => {
            let crew = crew_talk(s);
            Script {
                pages: if first {
                    pages(&["Oh, ein neues Gesicht. Wie selten, und wie schnell es wieder geht.", "Ich bin Sabeth. Ich verkaufe, was die See anspült: Kugeln, Pulver, Phiolen. Für Perlen, versteht sich."])
                } else {
                    pages(&["Wieder da? Die See lässt dich nicht los, was?"])
                },
                choices: vec![ch("Handeln", Cmd::Shop), ch("Die Crew", Cmd::TalkPages(crew)), bye],
            }
        }
        _ => {
            if let Some(el) = def.crew {
                let c = crew(el);
                if s.crew.iter().any(|x| x == el) {
                    let hub = g.zone_key == crate::world::Zone::Hain;
                    return Script {
                        pages: vec![format!("Unser Lied heißt „{}“. Wenn wir auf See sind, drück F, und wir singen.", c.song_name), if hub { "Das Feuer hier wärmt nicht. Aber es erinnert.".into() } else { "Wir sehen uns in der Glutwacht.".into() }],
                        choices: vec![bye],
                    };
                }
                let lines: &[&str] = match el {
                    "fire" => &["Die Glut hat mein Schiff gefressen. Mit allen, die ich kannte.", "Wenn du den Glutkönig suchst … nimm mich mit. Ich will sehen, wie er brennt."],
                    "ice" => &["Ich habe die Sterne über dem Eis gezählt. Neunhundert Nächte lang.", "Du hast ein Schiff? Dann brauchst du jemanden, der den Weg kennt."],
                    "wind" => &["Rabenwacht war einmal ein Hafen. Jetzt ist es ein Nest.", "Ich kann ein Segel flicken, während es reißt. Willst du so jemanden an Bord?"],
                    _ => &["Die Wurzeln hier unten flüstern, wenn man still ist.", "Ich habe Rümpfe aus Treibholz gebaut. Deiner sieht aus, als bräuchte er mich."],
                };
                return Script { pages: pages(lines), choices: vec![ch("Komm an Bord", Cmd::Recruit(c.el)), ch("Später", Cmd::EndTalk)] };
            }
            if let Some(key) = def.dialog.strip_prefix("shop_") {
                let d = shop_def(key);
                let k: &'static str = SHOPS.iter().find(|x| x.key == key).map(|x| x.key).unwrap_or("asche");
                let greet: &[&str] = match key {
                    "asche" => &["Glutgrund schmiedet seit hundert Jahren mit der Hitze des Glutkönigs.", "Ascheherzen, Glutrum, das Folio. Kaufen oder gehen, der Ofen wartet nicht."],
                    "frost" => &["Komm rein, bevor dir die Finger abfallen.", "Pelze aus dem Eismeer und Eisglas aus der Grotte. Wärmt Leib und Geist."],
                    "raben" => &["Karten, Kompasse, Federn, Muschelhörner. Alles, was einen Seemann heimbringt.", "Der Sturmkompass zeigt immer in den Wind. Den gibt es nur bei mir."],
                    _ => &["Hihi. Ein Lebender im Moor. Oder fast lebendig.", "Tinkturen, Puppen, Phiolen. Die Wurzeln flüstern mir die Rezepte."],
                };
                return Script { pages: if first { pages(greet) } else { vec![format!("Willkommen zurück in {}.", d.town)] }, choices: vec![ch("Waren ansehen", Cmd::ShopAt(k)), bye] };
            }
            if let Some(key) = def.dialog.strip_prefix("town_") {
                let lines: &[&str] = match key {
                    "asche" => &["Die Asche fällt jeden Morgen. Wir fegen sie, sie fällt wieder.", "Ilka schmiedet mit Glut aus dem Thronsaal. Frag nicht, wie sie rankommt.", "Hinter der Schlucht brennt der Thron des Admirals.", "Unsere Kinder husten. Aber sie lachen noch."],
                    "frost" => &["In Reifstein friert sogar der Schnaps.", "Wendla hat Pelze aus dem Eismeer. Sie taucht selbst dafür.", "Die Königin unter dem Eis singt manchmal. Dann knacken die Häuser.", "Ein warmes Feuer und eine Geschichte, mehr brauchen wir nicht."],
                    "raben" => &["Rabenwacht war der größte Hafen der Freibeuter.", "Orrin verkauft Karten von Orten, die es nicht mehr gibt.", "Der Sturmkönig hat die Glocken der Stadt gestohlen.", "Wenn die Raben auffliegen, kommt Sturm."],
                    _ => &["Moorhain steht auf Pfählen, sonst schluckt uns der Schlamm.", "Mabel weiß, welche Wurzel heilt und welche tötet.", "Die Mangroven bewegen sich nachts. Ich schwöre es.", "Korallenhand hat die Wurzeln zu einer Kathedrale verflochten."],
                };
                return Script { pages: vec![lines[(def.x as usize / 13 + *n as usize) % lines.len()].into()], choices: vec![bye] };
            }
            if def.dialog == "villager" {
                let lines = ["Die Glutwacht war früher voller Lieder.", "Hast du die Throne am Feuer gesehen? Jeder wartet auf ein Gesicht.", "Mein Mann fuhr mit der Sturmflotte. Er kam nie zurück.", "Pass auf dich auf, Ertränkter."];
                return Script { pages: vec![lines[(def.x as usize / 7) % 4].into()], choices: vec![bye] };
            }
            Script { pages: pages(&["…"]), choices: vec![bye] }
        }
    }
}

fn crew_talk(s: &Save) -> Vec<String> {
    if s.crew.is_empty() {
        return pages(&["Deine Crew? Du hast keine. Such in den Ländern der Könige, da sitzen Verlorene an jedem Feuer."]);
    }
    let names: Vec<&str> = s.crew.iter().map(|e| crew(e).name).collect();
    vec![format!("Du hast {} von 4 an Bord. {}.", s.crew.len(), names.join(", ")), "Eine volle Crew singt lauter. Und lautes Singen hält die Geister fern.".into()]
}

/// Schiffsausbauten: Tempo, Verteidigung, Angriff (je bis +20, `SHIP_MAX`).
pub const SHIP_UPS: [(&str, &str); 3] = [
    ("Tempo", "Mehr Segel, schnelleres Wenden. Bis Stufe 10 je +6 % Fahrt, darüber je +3 %."),
    ("Verteidigung", "Eisenbänder und Panzerplatten. Bis Stufe 10 je +24 Rumpf und −4 % Schaden, darüber je +16 und −2 %."),
    ("Angriff", "Mehr Kanonen und Geschütze. Bis Stufe 10 je +12 % Schaden, darüber je +8 %; mehr Kugeln je Breitseite."),
];
/// Kosten der nächsten Stufe: bis 10 wie früher (×1,45 je Stufe), darüber ×1,16 je Stufe
pub fn ship_up_cost(lvl: i32) -> i64 {
    (1500.0 * 1.45f64.powi(lvl.min(10)) * 1.16f64.powi((lvl - 10).max(0))).round() as i64
}
pub fn ship_level(s: &Save, i: usize) -> i32 {
    [s.ship_speed, s.ship_def, s.ship_atk][i]
}
pub fn ship_entries(s: &Save) -> Vec<Entry> {
    (0..3)
        .map(|i| {
            let lvl = ship_level(s, i);
            let cost = ship_up_cost(lvl);
            let right = if lvl >= SHIP_MAX { format!("+{SHIP_MAX} (voll)") } else { format!("+{lvl} → +{} · {cost}", lvl + 1) };
            entry(SHIP_UPS[i].0, &right, SHIP_UPS[i].1, lvl >= SHIP_MAX || s.pearls < cost, Cmd::ShipUp(i))
        })
        .collect()
}

pub fn level_entries(s: &Save) -> Vec<Entry> {
    let cost = level_cost(s.level);
    (0..5).map(|i| entry(STAT_NAMES[i], &s.stats.get(STAT_KEYS[i]).to_string(), &format!("{} Kosten: {cost} Perlen", STAT_DESC[i]), s.pearls < cost, Cmd::LevelStat(i))).collect()
}
pub fn weapon_entries(s: &Save) -> Vec<Entry> {
    WEAPONS
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let own = s.owned.iter().any(|o| o == w.key);
            let sc = STAT_KEYS.iter().position(|k| *k == w.scale).map(|i| STAT_NAMES[i]).unwrap_or("");
            entry(
                &format!("{}{}", w.name, if s.weapon == w.key { " (geführt)" } else { "" }),
                &if own { "besessen".to_string() } else { format!("{} Perlen", w.price) },
                &format!("Schaden {} · skaliert mit {sc}. {}", w.dmg, w.lore),
                !own && (w.price == 0 || s.pearls < w.price as i64),
                Cmd::BuyWeapon(i),
            )
        })
        .collect()
}
pub fn shop_entries(s: &Save) -> Vec<Entry> {
    vec![
        entry("Bleikugeln ×6", "150", item("bullets").desc, s.pearls < 150, Cmd::Buy("bullets", 150)),
        entry("Pulverbomben ×3", "300", item("bombs").desc, s.pearls < 300, Cmd::Buy("bombs", 300)),
        entry("Seelenphiole", if s.phials_max >= 4 { "ausverkauft" } else { "2500" }, item("phial").desc, s.pearls < 2500 || s.phials_max >= 4, Cmd::Buy("phial", 2500)),
    ]
}
