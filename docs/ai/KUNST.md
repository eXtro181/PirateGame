# Architektur: crates/art (prozedurale Kunst)

## Grundbausteine: canvas.rs, atlas.rs, color.rs, noise.rs, light.rs, png.rs, font.rs, ui.rs

`canvas.rs` (Farbe + Normale + Höhe + Leuchten je Pixel), `atlas.rs` (2048er Seiten;
`style` = Pixelstil beim Packen), `color.rs`, `noise.rs`, `light.rs`, `png.rs`, `font.rs`, `ui.rs`.

## pixstyle.rs – PixelLab-Stil nachbilden

`pixstyle.rs`: **PixelLab-Stil nachbilden** (seit dem Grafik-Umbau des Nutzers vom 8.11. „2026 HD-2D“).
`pixel_style` (Sprites, beim Packen, wenn `Atlas.style`):
+1 px je Seite, Silhouetten-Abstandsfeld für 3D-Wölbung, Nischenverdeckung und Kantenglanz, automatischer Glanzwert je Material (`infer_spec`),
Töne in HSL fein gestuft (Farbton 6°, Sättigung 1/12, Helligkeit 22 Stufen mit Gamma),
Ausreißerpixel angeglichen (Leuchtpunkte und kontrastreiche Details bleiben), lichtabhängiger Umriss in einer dunklen Farbe des vorherrschenden Farbtons
(vorhandener weicher Umriss wird umgefärbt statt verdoppelt).
`pixel_tex` (Bodentexturen statt Körnung, `Materials.pixel`):
große Helligkeitsflecken eingeebnet, Pixel auf eine Tonleiter des Materials (dunkel kühler/satter, hell wärmer/blasser), andersfarbige Einzelheiten (Blumen,
Glut) behalten ihren Farbton, Pixelgruppen statt Rauschen.

## terrain.rs – Materialien und Chunk-Backen

`terrain.rs`: Materialien (`Materials`: Feld je Material×Gebiet, Paletten `biome_pal` einmalig statisch), Chunk-Backen schrittweise (`ChunkBake`:
Vorberechnung in Bändern – Materialraster, Ufer-Abstandsfeld `shore_field` (4-px-Zellen, 64 px Rand), Ebenenraster, Abstand nach unten,
seitliche Abstände per Zeilen-/Spaltenscan – dann `rows(n)` Zeilenbänder;
`bake_chunk` = alles am Stück), offene See ohne Pixelarbeit (`open_water_chunk`, `TerrainMap::open_water`),
Ebenen je Pixel (exaktes Material `TerrainMap::mat_px`, mehrstufige Wände `face_span` für die Glutwacht, tiefe Basaltklippe `deep_cliff` im Prolog),
Naturkanten als **Erd- und Felswände** (`hill_pixel`, Nutzerwunsch 7.11. „3D-Effekt viel zu schwach“:
überhängende Graslippe mit Lichtkante, dunkler Unterschnitt, kurzer Grashang, darunter Felsbrocken aus Worley-Zellen (breiter als hoch, Licht von links oben,
dunkle Fugen, Regenspuren, Moos/Eiszapfen/Glut je Gebiet), nach unten dunkler, `up` 130–235 = steile Normalen;
Ebenen wie in A Link to the Past (Nutzerwunsch 8.11.):
`SLOPE_PX` = `FACE_PX` 96 (Südwände drei Kacheln hoch), `BANK_PX` 22 (schmale Seitenwände aus Fels mit Graskante und dunkler Fuge, `slope_pixel`),
`RIM_PX` 10 (dünne Nordkante: dunkle Fuge, helle Lichtkante);
Aufgänge außerhalb von Festung und Siedlungen sind Steinstufen in der Wand), **Schlagschatten** jeder Wand auf der tieferen Ebene (`SHADOW_PX` 46 über `hi_u`,
dafür `MN` = `SHADOW_PX` + 8), Festungsmauern (`masonry_pixel`, dunklere Quader, helle Deckplatten), Naturwege statt Treppen (`path_pixel`), Körnung.
**Wasserpixel** (durchsichtig) tragen in der Normalen-Textur b = Uferabstand (0..255 ≙ 0..64 px) und a = 255 Wasser / 64 Abgrund (`encode_px` schreibt dafür
`emi[0..2]`).

## flora.rs, props.rs, buildings.rs, structures.rs, grave.rs, creatures.rs, throne.rs

`flora.rs`, `props.rs`, `buildings.rs`, `structures.rs` (eingesponnene Leiche `wrapped_body` waagrecht/senkrecht für die Prolog-Niederlage, Festung,
Liegeplätze, Werft `slipway`/`crane`/`ropeCoil`, See-Requisiten, hohe Mauern `high_wall`/`high_wall_v`,
Brüstung der Ringmauer `ring_wall_seg` (im echten Winkel gerendert) und `ring_post`, Wrack-Teile `mast_pillar`/`hull_arch`/`chain_post`, Spinnennetze/Kokons,
**Netze der Meeresspinne** `web_ball`/`web_net`/`web_ground` (Geschoss und Bodennetz, ohne Pixelstil),
**Seetor** `sea_gate` (Pfeiler im Wasser bis zur Mauerkrone, Spitzbogen über die 288 px breite Einfahrt),
**hohe Brücke** `hub_bridge` mit Höhenprofil `bridge_z` (Glocke), **Sündenstatue** `sin_statue` (kniender Büßer in Ketten, Opferschale, ×1,5),
**Truhe als 3D-Modell** `chest_rig`), `grave.rs` (Särge, Gräber, Galgen), `creatures.rs` (Strudel), `throne.rs` (früheres Titelmotiv:
Thron, Säulen, Krone, Kettenglieder – nur noch für die Vorschau; im Spiel genutzt wird der Schriftzug `title_logo`; `downscale` = Kastenfilter).
In `buildings.rs` macht **`roof_3d`** (Runde 14, „mehr 3D-Look der Häuser“) die Dächer von Stadthäusern, Taverne und Schmiede plastisch:
echte Neigung im Relief (Rückseite steigt zum First und blickt nach Norden, `up` 0;
Vorderseite fällt zur Traufe, `up` 118 – vorher galt das ganze Dach als senkrechte Wand), Walmflächen an beiden Enden (links Licht, rechts Schatten,
`hip_w` ≤ ¼ der Breite) mit hellen Gratkanten, Lichtsaum am First, Traufschatten auf der Wand, helle linke und dunkle rechte Gebäudeecke,
insgesamt etwas heller als das alte Schieferschwarz.

## wrecktown.rs – Wrackstadt des Prologs

Rig-Requisiten (29.11.): `wreckTavern` (gekenterte Galeone, eigene Geometrie: halbes Ellipsoid + Plankengänge, Steven, Ruder, Vorbau; Fuß = Tür),
`boatHouse0/1`, `sternHouse0/1`, `bellMast`, `wreckWall0/1` (90 px, Kasten 45×10, lückenlos), `mastPost`, `mastGallows0/1` (1 = leerer Strick),
`bellyRib`, `porthole`, `ghostShip` (`ship_rig("ice")` breitseits geneigt, `water` 0 schneidet das Heck ab, Seide/Kokons; `overhead` 190).
Entwurf 4: `lighthouseTavern` (Rundturm aus Bruchstein, 4 Geschosse, Glockenstube mit Totenglocke, Laternenraum mit Galerie; Galeonenrumpf am Fuß; Fuß = Tür; `overhead` 270),
`footBridge80` (Holzbrücke O–W, `bridge_rig`: gewölbtes Deck nach `structures::bridge_z`, Geländer, Bogenbalken, Pfähle, Laterne; Fuß = Mitte der Südkante),
`footBridgeNS80` (dieselbe um 90° gedreht, Fuß am Nordende, damit Figuren auf dem Deck davor liegen).
`ferryRaft0..8` (Fährfloß: sieben Stämme, zwei Querbalken mit Tauwerk, Bohlen, Stakenhalter mit Laterne; neun Kurse wie die Schiffe, `render_oblique`, Fuß = Wasserlinie).
Vorschau: `tools/dev/art wrecktown`.

## alegre.rs – La Isla Alegre und La Isla Oscura (30.11.)

`townWall0..3` (Stadtmauer: Sockel, Mauerkörper, Abdeckplatte, Zinnen beidseits im 16-px-Raster, Moos, Ranken; O–W 64 px, schräg/N–S 32 px, `render_oblique` gedreht;
Fuß = Mittellinie + halbe Dicke; `TILED`), `townGate` (zwei Türme mit roten Zeltdächern, Torbogen mit Zinnen, Banner, Laternen; Lücke 100 px für `galgentor`),
`riverArch0/1` (Flussbogen O–W bzw. schräg mit Wassergitter), `lighthouseRW` (rot-weiß geringelt, Galerie, heller Laternenraum, Licht 900 px),
`lighthouseDark` (schwarzer Basalt, Risse, Galerie halb weggebrochen, kaltes grünes Glimmen), `cottage0..3` (Hütten mit roten Ziegeldächern, Schornstein links),
`sailboat0/1` (Fischerboot, Segel aufgetucht bzw. rostrotes Gaffelsegel), `deckPlank` (32-px-Bohlenstück, schräg Südwest → Nordost gerendert),
`deckRound` (runde Plattform, Radius `PLAT_R` 190), `deckPost` (Geländerpfosten). Maße (`WALL_*`, `GATE_W`, `DECK_*`, `PLAT_R`) teilt die Welt. Vorschau: `tools/dev/art alegre`.
Alle in **HD-Comic** (1.12.): `hd_render` = `render_oblique_hd_style(.., toon)` mit `SS` 4 Feinpixeln je Weltpixel (vier flache Lichtstufen),
dann `hd::finish_ink` auf 2 Texel je Weltpixel (Tuschkontur; gereihte Stücke `townWall*`/`deck*` ohne); `deckRound` direkt in Texeldichte. ~0,45 s nativ.



## wald.rs – Waldstil des Startgebiets (Video des Nutzers, 1.12.)

**HD-Comic/Tusche** (1.12., keine Pixelgrafik): Maße in Malereinheiten (1 = 2 Weltpixel), gemalt im Feinraster `S` = 8 Punkte je Einheit (4 je Weltpixel),
`art()` verkleinert mit `hd::finish_ink` auf 2 Texel je Weltpixel (`TU` = 4 Texel je Einheit), `PropArt::hd(2)`; alle 34 Requisiten ~0,5 s nativ.
Comic: Töne über `pk`/`band` in vier flachen Stufen der Rampe, `ink()` (141118) für Konturen, Risse und Halme; Boden in drei Stufen (`band3`).
Gedämpftes Oliv-/Teal-Grün mit Herbstgold. `cluster`: Laubbüschel aus Kreisen, gefüllt mit einzelnen schrägen Blättern (`Leaf`, versetzte Zellen `LW`×`LH`,
die untere Reihe liegt vorn), dunkle Spalten, Rand franst an den Blättern aus, Licht oben links, Tuschkontur rund um jedes Büschel, Gold als ganze Blätter;
`crown_acc` malt die Büschel von vorn nach hinten (`done`-Feld, verdeckte Feinpunkte werden nicht gerechnet), danach die dunkle Masse in die Lücken.
Helfer: `tube` (Stämme, Äste, Wurzeln), `seg`/`strokes` (Halme, Wedel, Fiedern), `disc` (Blüten), `dome`, `boulder` (Findling mit verrauschtem Umriss und Buckeln),
`bark_tex` (dunkle Längsrillen).
Requisiten (`all()`): `wOak0..2`, `wAutumn0/1`, `wDeadOak0`, `wBirch0/1`, `wDark0/1`, `wDeadPine0`, `wPalm0/1`, `wBush0..3`, `wFern0/1`, `wTuft0/1`, `wTuftDead`,
`wFlower0..2`, `wCattail0/1`, `wLily0..2`, `wRock0..2`, `wStump0`. Boden (je Weltpixel, flache Stufen; der Shader filtert ihn im Startgebiet bilinear): `ground_mix` (zwei stärkste Bodenarten, harte Grenze, Tuschlinie Pfad/Gras),
`ground_px` (Wiese in drei Stufen, Halme `blades` als Tuschstriche, „ʌ“-Büschel, Blumen mit Tuschrand; Erdpfade mit dunklem Saum, Kiesel `pebbles` mit Tuschrand; Sand),
`ground_px_dark` (Oscura: Voronoi-Felsplatten mit Tuschrissen und Lichtband, Schlamm, Moos, totes Gras). Vorschau: `tools/dev/art wald`.

## dorf.rs – Requisiten von Stillwasser in HD-Comic (2.12.)

Eigens gebaute 3D-Modelle, vierfach gerendert mit flachen Stufen (`render_oblique_hd_style`) und Tuschkontur (`hd::finish_ink`), 2 Texel je Weltpixel;
gleiche Namen, Größen und Fußpunkte wie die Pixelfassungen: `torch lamppost bench table crates barrels well anchorDeco nets laundry bridgePost cannon flag
skullpile wardPost stall0/1 grave0/1 graveOpen0 buried0/1 plRowboat plFirePit tavern gallows0..3 gibbet0/1 coffinEmpty coffinBones0 sitDead0/1
plSkeleton plDriftwood plMast plWreckA/B plWreckBow plRuinArch plMushrooms plGlowShroom plEggs`; Galgen und Gibbet mit eigenen HD-Schwingbildern
(`hanged`, `cage`, 9 Lagen, ohne Rand: Oberkante = Haken); `renamed` gibt PixelLab-Namen eine Kopie (plTorch, plAnchor, plSkullTotem, plCargo, plBones).
`MARGIN` 24 px Rand beim Rendern (nichts wird abgeschnitten, der Atlas beschneidet). `src/art.rs::hd_props` setzt sie als Comic-Fassung ein
(Schatten, Kollision, Licht von der Pixelfassung; Flammenbilder, wo keine eigenen). Wrackstadt (`wrecktown::HD`) sowie Kneipenmöbel, Netze und Kokons
(`structures::HD`) rendern ebenso in HD; PixelLab-Bäume/-Felsen werden durch Waldkunst ersetzt. Vorschau: `tools/dev/art dorf`.
Figuren des Startgebiets (Redesign 2.12.): `Atlas.comic` → `sheet` nimmt `figur::frame_hd` (3D-Figur, siehe `figur.rs`), nicht mehr den Pixelmaler.
Abschneide-Prüfung aller HD-Bilder: `tools/dev/art clip` (meldet Bilder, deren Deckendes den Rand berührt; Ziel 0), Figuren-Vorschau `tools/dev/art fig`.

## figur.rs – neues Figurenmodell (2.12.)

Menschen als 3D-Rig: natürliche Proportionen (Hüfte 19, Schulter 31, Kopf 36 px bei s = 1), Gesicht (Augen mit Iris-Ellipsoid, Brauen, Nase, Mund,
Ohren), Haare (`hair` 1 kurz, 2 lang, 3 Dutt), Bart, Hüte (`hat` 1 Dreispitz, 2 Kopftuch, 3 Kapuze, 4 Zweispitz mit Feder), Mantel mit Revers,
Knöpfen, Kragen und glatten Schößen, Hemd, Gürtel mit Schnalle, Schärpe, Schürze, Robe, Lumpenzacken, Stiefel mit Stulpe, Waffen
(Säbel, Dolch, Dreizack, Hammer, Degen, Pistole), Laterne; Skelett (Rippen, Schädel mit Leuchtaugen), Ertrunkene (Tang, Muscheln, glimmende Augen).
`pose(anim, f)`: Gelenkwinkel je Animation (Stehen atmend, Gehen, Hieb mit Ausfallschritt, Rolle, Treffer, Tod liegend mit Blutlache,
Zauber, Trinken, Sitzen, Schießen); `frame_hd` rendert mit `render_yaw_hd_style` (4 Feinpixel je Weltpixel, ohne Stufen), Tuschkontur,
2 Texel je Weltpixel; Bildgröße mit Rand (`size`), Prüfung `tools/dev/art clip`. ~1,4 s für 490 Bilder nativ.

## spinne.rs – Riesenspinne des Schlunds (nach dem Bild des Nutzers, 2.12.)

Ersetzt `beasts::sea_spider` (Schlüssel `seaSpider`): Meeresungeheuer aus Spinne und Krake – acht lange, hoch gewölbte Beine (Knie ~46),
nass-schwarz mit dichten Borsten, rostbraunen Gelenkknoten, Seepocken, Muschelbänken (`mussels`) und Tangsträhnen (`kelp`); bemooster Leib
mit Muscheln, Seepocken, Algenfladen, Schnecken und Haarkranz; Tentakelbart (9 Tentakel mit Saugnäpfen, zwei seitlich eingerollt, Schleim).
Gang in zwei Vierergruppen, Aufbäumen/Zustoßen (`P.atk`), eingerollte Beine im Tod. `beast_frame` rendert zweifach überabgetastet mit Tusche
in einfacher Dichte, `Atlas.smooth` (Bit 7 von `Spr.k`) zeichnet weich. `Kind` 370 × 358 px, Fußrand 70. Boss-Bereich 783 von 1520 px,
Zeichnen ~2,4 s im Testbrowser. Vorschau `tools/dev/art spinne`, Prüfung in `art clip`.

## hd.rs – HD-Grafik (1.12.)

`K` = 2 Texel je Weltpixel; `downsample` (Kastenfilter, Farbe linear gemittelt, deckend ab halber Deckung, Relief/Höhe umgerechnet), `finish` (+ dünne Kontur),
`finish_ink` (+ Tuschkontur außen, 1 Texel). `comicize`: Comic-Fassung eines Pixelbilds (1 px Rand, Scale2x, Kuwahara, sieben Stufen,
Tusche innen/außen; Anker `2·a + 2`); `Atlas.comic` setzt es beim Einfügen ein. `comic_burst`, `comic_swoosh` (Effekte), `comic_glyph` (Schrift).
HD-Bilder tragen `PropArt.k` = 2 (Bild, Anker, Kronenzeile in Texeln; `overhead()` nach `hd()` rechnet Weltpixel um); `add_prop` setzt `Atlas.k`,
`Atlas::add_hd` legt w·k × h·k Texel ab, `Spr.k` merkt die Dichte (w, h, ax, ay bleiben Weltpixel). `rig::render_oblique_hd`: Rig vergrößert,
Muster (`pat_off`, Maserung weich über `hq`), Verschattung und Punkte in Weltmaßen, ohne Pixelkontur; `render_oblique_hd_style(.., true)` = vier flache Stufen.
## pixellab.rs – PixelLab-Grafik

`pixellab.rs`: **PixelLab-Grafik** (Schädelhorn, Prolog und natürlicher Bewuchs – `plSnowPine plPine plSnowBush plCharTree` (Glut-Licht)
`plDryGrass plOak plFlowers plDriftwood plWillow plGlowShroom` (Leuchtpilze mit kaltem Licht); düstere Abwandlungen `VARIANTS`/`Tint` ohne eigene Dateien:
`plOakBlight plLeafBlood plTreeDark plPineDark plGhostTree plRimeTree plGrassDead plFernDark plFlowersBlood plFlowersGhost`):
`decode` (PNG → RGBA), `ground().texel(base, ecken, x, y)` wählt die Wang-Kachel nach Eckterrain in der Kette ab Satz `base` (`SET_ISLE`:
`SAND`/`GRASS`/`FOREST`; `SET_PROLOG`: Kette aus drei Sätzen `MUD`/`ROCK`/`MOSS`/`PGRASS` = Schlamm, Schieferfels, totes Moos, dunkles Gras;
alle Sätze mit derselben Tabelle `WANG`; die drei Prolog-Sätze sind um 20 % aufgehellt),
`dutchman()` macht aus `dutchman.png` den **Fliegenden Holländer** (einmal Scale2x, dann pixelgenau ×3 = `DUTCH_K` 6;
Relief aus geglätteter Helligkeit, Wölbung von Bug bis Heck und quer über die Bordwand, weich hochgerechnet;
grüne Pforten/Segellöcher leuchten, die nasse Bordwand glänzt;
Fußpunkt Mitte des Rumpfs auf der Wasserlinie `DUTCH_WL`), `prop_arts()` macht aus den Objekten Requisiten (`pl*`, Relief aus Helligkeit + Wölbung,
Fußpunkt aus den untersten deckenden Zeilen, Kronen blenden aus, Feuerstelle und Piratenfackel `plTorch` mit Licht;
Feuerkorb in `TORCH_FIRE` px Höhe, die Flamme zeichnet `view.rs` per PixelFX).
Neue Bilder: PixelLab-API (`create_topdown_tileset` 32 px Standard bzw. `create_map_object` „low top-down“, je 1 Generierung).

## font.rs – Pixelschrift und Zierschrift

`font.rs`: Pixelschrift 5×7 (Fließtext) und **Zierschrift** (`display_glyph`, `DISPLAY_CHARS`):
Antiqua-Versalien aus Strichen (Breitfeder um −20° gekippt, Keilserifen, Fase), Graustufen zum Einfärben.

## chars.rs – Figuren

`chars.rs`: Figuren 64×72 mit allen Animationen, `Look` (`weapon_scale`: die Spielfigur führt eine 1,45-mal so große Klinge, der Bildrahmen wächst mit;
`female`: Frauenfigur – schmalere Schultern, Taille, Mieder mit Schnürung, längerer ausgestellter Mantel, Wimpern und Lippen, Bob bzw. lange Strähnen,
kein Bart; `LOOK_OPTS` mit „Geschlecht“ als neunter Option, `player_look` nimmt 9 Werte), `preset`/`PRESET_NAMES` (Gegner, NPCs, Crew,
Dorfbewohner in gedeckten Farben, aufgebrachter Mob `mobA/B/C`, Könige, Malakor, Geisterkapitän `ghostCaptain`, Skelettkapitän `skelCaptain` (zwei Säbel: `Look.dual`), Weberin `weaver` (Geist),
die freundlichen Ertrunkenen von Stillwasser `drownA..D` und der Wirt `drownKeeper` – Rolle NPC, fahle meergrüne Haut, Tang, schwach leuchtende Augen),
`wants_anim` je Rolle.
Kleidungsdetails für alle Menschen (Paspeln, Saum, Taschenklappen, Bandelier mit Schnalle, Gürteltasche, Manschetten, Stiefelstulpen,
Augenglanz) und Feinschliff `finish` je Bild (Formlicht an den Kanten, Gewebe, Mantelfalten, Haarsträhnen, Metallglanz, Mikrorelief).

## rig.rs, beasts.rs, malakor.rs – Kreaturen-Rig

`rig.rs` (3D-Rig für Kreaturen, 3/4-Kamera `PITCH` 0,55, schreibt Höhe je Pixel;
Höhlenschatten aus dem Tiefenpuffer und Glanzlichter auf Metall), `beasts.rs` (Tier-/Monster-Gegner und Seebosse als Rigs, `KINDS`, darunter `seaSpider`
– die Riesige Meeresspinne, Maßstab 2,47, nur im Boss-Bereich:
borstige Beine, Adern, Eiterbeulen (zum Teil geplatzt), Pilzbefall, Würmer, Eiersack, offene Wunden, 15 Augen, Geifer an den Klauen;
voller Miesmuscheln, Seepocken, Tangsträhnen und Moospolster, zwei Beine (3. und 6.) sind Holzbeine mit Eisenringen und -schuh;
Kletterbilder als Animation „cast“ (nur Richtung 0):
Rig um π gedreht und gekippt, Rücken zur Kamera), `malakor.rs` (Mantel und Armglied des roten Kraken,
**Spiegelmond** `moon_orb` (silberne Scheibe mit Mondmeeren, Kratern und Wellenbändern wie ein Spiegelbild, selbstleuchtend),
**Kettenglieder** `chain_link` (Ring/Steg), Wirbel `vertebra` der Knochenarme, Haiskelette; die alten Schädelmäntel `bone_mantle` werden nicht mehr benutzt).

## ships.rs – Schiffe

`ships.rs`: Schiffe als Rig (eigenes Schiff `build_black`:
schwarze Galeone mit Goldleisten, Heckgalerie, geflickten schwarzen Segeln, Wanten mit Webeleinen, Ankern, Totenengel-Galion,
Deck mit Ankerspill/Steuerrad/Fässern; Ausbauten `Upg` je 0..=20 sichtbar; 4 Bossschiffe, `dutchman` – nur noch für die Vorschau;
im Spiel ist der Holländer seit 9.11. ein PixelLab-Bild, `pixellab::dutchman`), 16 Kurse (9 gerendert, Rest gespiegelt), `ship_scale` (eigenes 2,1,
Bossschiffe 3,25), `deck_point` (Deckpunkt → Bildpunkt für Crew an Deck), `title_ship`.
