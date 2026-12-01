# Architektur: src/world

## world/mod.rs – Karte, Zonen, Ebenen, Kollision, Ende der Welt

`world/mod.rs`: Karte **1776×1328** Kacheln à 32 px.
**Strahlenförmig**: Glutwacht in der Mitte (`HUB` 888, 640), Galgenstrand südlich davon, die vier Königsinseln in den Diagonalen (Frost NW, Asche NO, Raben SW,
Mangroven SO), Seegebiete weit draußen N/O/W/S, große wilde Inseln dazwischen, die ummauerte **Prolog-Insel** (Wrackzwinger) in der Nordwest-Ecke (`PROLOG`,
für Schiffe gesperrt), Titelbild über offenem Meer (`TITLE_T`); `CORE` nur noch für den Umzug alter Spielstände.
Das Ende der Welt liegt in der Südost-Ecke (`END_X0`/`END_Y0`, `END_OFF` für alte Spielstände), Ladenräume bei `MW − 84`.
Zonen (`ZONES`, dazu `Zone::Wild` für alle wilden Inseln), Seegebiete (`SEAS`, weit draußen N/O/W/S, r 72;
Kampfrevier `SEA_ARENA` 40), `Region` (Inselform/Hochland/Bewuchs für Kern- und wilde Inseln),
Layouts je Insel (`layout_fortress/hub/fire/ice/wind/earth/end/prolog`;
Galgenfeste `fortress.rs`: Ringmauer und Terrassen wie `hub_cell` (`ring_level`, je Pixel rund über `fort_px` in `lpx`/`mat_px`), Bastionen/Türme als Mauermasse mit Räumen, Treppen per `fort_stair`;
Glutwacht kreisrund aus `hubgeo`/`hub_cell`, Ebenen und Hafenkante pixelgenau bei `cur_hub_round`), Hochland-Ebenen (`highlands`, pixelgenau `TerrainMap::lpx`),
Siedlungen, Läden mit Innenräumen, Wasserfälle (`place_waterfalls`: nur an Kanten mit 17 ebenen Reihen darüber;
ein Bach schlängelt sich von einem Quellteich mit Felsrand und Schilf bis an den Hangrand, dort beginnt die Kaskade; im Prolog `prolog_fall`:
extrem tiefer Fall genau ab dem Klippenkopf, `Waterfall.deep`; `prolog_edge`: begehbare Abbruchkante je 16 px;
daneben der Sarg `prolog_coffin` 70 px vor der Kante, ringsum und im Revier der Spinne westlich davon frei geräumt `clear_prolog_coffin`,
links und rechts zwei Piratenfackeln `prolog_torches`;
das Versteck der Spinne in der Klippenwand `prolog_lurk` (260 px westlich, Fußpunkt 200 px unter der Kante `prolog_lurk_top`)),
Hochland wie in A Link to the Past (`highlands`: wilde Inseln höchstens 2 Ebenen, Königsinseln 3, wenige große, rund geglättete Plateaus mit Abstand zum Ufer;
Häuser – `townhouse*`, `tavern`, `forge` – bekommen seit Runde 14 eine ebene Fläche über Grundriss und Vorplatz,
damit keine Stützmauer oder Felsstufe mehr durch ein Haus oder über einen Dorfplatz läuft; Rabenwacht:
Hauptgasse mit Markt als `flat_areas`), Treppen-Aufräumen (`flatten_tiny` ebnet Flächen unter 110 Kacheln ein; `prune_stairs`:
Aufgänge zu Inhalten wie Feuern, Figuren, Truhen, Gegnern, Siedlungen, je Fläche ab 8 Kacheln mindestens einer, große bis 3,
dazu eine Erreichbarkeitsprüfung vom Ufer aus; `force_access` gräbt danach für jede noch unerreichbare Fläche eine Treppe in die Südwand oder eine Rampe an der
Seite – Log „Aufgänge ergänzt, Flächen ohne Aufgang“; `content_tiles`, Antritte `landing` bleiben frei;
der Bewuchs hält die Kanten über Felswänden frei), Kollision (`px_walk`/`px_blocks`, `blocked`; Requisiten nach `collision`/`passable_kind`:
Flora und kleiner Kram wie Büsche, Stauden, Kristalle, Kokons, sitzende Tote, Schädelhaufen, Knochensärge sind begehbar, Bäume halten nur ihren Stamm von 5 px),
Ende der Welt (`end_rect`, `drain_end` – merkt sich `seabed_props`/`seabed_deco` –, `flood_end` (die Letzte Flut:
Meeresgrund wird wieder Meer), `raise_end_isle` (der **Mondfels** mit Säbelfeuer, Laternenring und Anleger „ende“ in der Mitte), `show_end_fire`;
**Gezeiten** `World.tide` (Lage der Wasserkante auf der Achse Nordwest 0 → Südost 1, None = aus;
liest der Shader über `Globals.fx7/fx8` und `view.rs`, das Requisiten und Deko des Meeresgrunds unter Wasser verbirgt), `tide_rect`/`tide_u`/`tide_wet`,
`edge_flow` (Weltrand: 1 stürzt hinab, mehr = gewaltiger, 0 trocken, < 0 strömt aus dem Abgrund zurück)), `chimneys`, `zone_at` (Ende nur im Endmeer,
sonst Kachel-Zone, auf See das nächste Kerngebiet), `wild_at`.
Erzeugung ~0,65 s (Zeiten je Schritt im Log „Welt: …“).

## world/nature.rs – natürlicher Bewuchs

`world/nature.rs`: **natürlicher Bewuchs** (Nutzerwunsch 7.11.).
`flora(b)` je Biom: Baumarten für Wald/Höhen/Wasser/Sandstrand (PixelLab-Arten statt bunter Fantasiebäume;
Mangroven `swampTree`), Unterholz, Waldrand, Offenland, Blumenarten, Schilf, Waldschwelle `cover`.
`compute_nat` → `World.nat` je Kachel: Landabstand zum Wasser (Bits 0–3), Schatten (4–5, `stamp_shade` nach allem Bewuchs), Hangfuß `NAT_SCREE`,
stilles Binnenwasser `NAT_INLAND`.
`scatter(region, rng, own)`: Bäume in Waldflecken aus Rauschen, zum Rand lichter (Stammabstand je Art × (1,25 − 0,4·Dichte)), Solitärbäume,
Palmen nur am Sandstrand; danach Unterholz im Schatten, Sträucher am Waldrand, Gras in Horsten und Blumenkolonien im Offenland, Schilf am stillen Ufer,
Strandgras auf der Düne, Treibholz, Geröll am Hangfuß;
Belegungsraster in 8-px-Zellen hält Bauten, Requisiten, Feuer, Figuren, Gegner, Fundstücke, Anleger, Wege, Treppen/Antritte und Siedlungen frei;
gibt die Anzahl zurück (Log „natürlicher Bewuchs“).
`deco_bucket` (Boden-Deko je 256-px-Eimer beim Zeichnen) nach denselben Standortregeln, `flora_map` für `&floramap`.

## Glutwacht-Bauten (layout_hub)

Glutwacht-Bauten (`layout_hub`): statt des Stegs die **hohe Steinbrücke** West–Ost über dem Strudel (`World.bridge: HubBridge`, `BRIDGE_HALF` 768,
`BRIDGE_H` 150, `BRIDGE_HW` 36; begehbar ist der Deckstreifen – `blocked` lässt ihn zu –,
Figuren darauf zeichnet `draw_char_lift` um `z(x)` höher und über der Brücke einsortiert;
Schiffe fahren darunter), **Seetor** `seaGate` an der Wasserlinie der äußeren Mauerfront, Liegeplatz am Nordkai (`cy − 24`, der Steg ragt ins Becken;
Nutzerwunsch 8.11.), Gedenkstätte am Westkai säumt den Brückenkopf, **Sündenstatue** `World.sin_statue` am Nordkai (`interact` „sin“).
Siedlungen haben Schlüssel (`settlement_keys` parallel zu `settlements`), `settlement_of(x, y)` (Glutwacht = „hain“).

## Startgebiet: La Isla Alegre und La Isla Oscura (nach der Karte des Nutzers, 30.11.)

`world/prolog.rs`: zwei Inseln, Lage relativ zu `Zone::Prolog.def()` (Kacheln, ganze Zahl = Kachelmitte; Ellipse × Winkel-Lappen + fBm).
**La Isla Alegre** (links, `IA` + Ostspitze `HEADLAND` + Hafengrund `DOCKS`): Ebene 1, zwei Dschungelhügel `HILLS` Ebene 2; Hänge statt Basalt.
**La Isla Oscura** (rechts, `IO`): Plateau Ebene 2 mit Basaltklippen (6 Reihen), Nordstrand `BEACH` Ebene 1 (Hang, `prolog_beach`), Schlund `HOLE` (Radius 14).
`deep_cliff`: Basalt nur östlich von `World.prolog_split` und nicht am Strand. `prolog_merge_pockets`: Ebenenreste unter 40 Kacheln gehen auf.
Stadtmauer: Achteck um `TOWN`, Kante = 7 × `WALL_LEN_H` (`town_corners`, `World.prolog_town`); `prolog_town_at` = im Dorf (Punkt im Achteck).
Mauerstücke `townWall0..3` (O–W 64 px, „\“, N–S, „/“ je 32 px, Fußpunkt Mittellinie + 10 px), Flussbögen `riverArch0` (Nord) / `riverArch1` (Südwest).
Die Mauer sperrt als Strecken `World.walls` (x0, y0, x1, y1, halbe Dicke; in `blocked`), auch über den Fluss; frei bleibt nur der Torweg.
Haupttor in der Südmauer (östliche Hälfte): `townGate` (Türme als Kreise in `walls`), Fallgitter `galgentor` = `World.prolog_gate`.
Fluss `RIVER` (Halbbreite `RIVER_HW`, Ebene 1, `prolog_river`): Quellteich zwischen den Hügeln → Nordbogen → S-Kurve durchs Dorf → Südwestbogen → Wasserfall ins Meer.
Treppen nur auf Wegen: `compute_faces` an Wänden; `prolog_finish` macht obere Wegkacheln an Kanten ohne Wand (Norden, Osten, Westen) zu Treppen.
`prolog_connect` rüstet für Gebiete ohne Rückweg Treppen nach (Hauptgebiete: Kneipentür, Strand von Oscura).
Echte Brücken: `prolog_bridges` sucht Wasserläufe auf Wegen → `World.bridges` (`FootBridge`); die Flussbrücke im Dorf ist Lenes Brücke (`prolog_creek`).
Stege `IA_PIERS` (Südost, der östliche = Fährsteg) und `IO_PIERS` (Nordstrand, der westliche = Anleger) aus Planken auf Meereshöhe (`prolog_pier`).
Fährmann-Plätze `World.prolog_ferry[0/1]`, Floß je Ufer `World.prolog_boats`; `prolog_water_path` (A* über Wasser) → `World.prolog_ferry_path`.
**Bohlen über dem Schlund**: `World.decks` (`Deck`: Strecke a→b mit halber Breite bzw. Kreis, Ebene) – darauf sperren weder Abgrund noch Wände, nur Requisiten.
`level_mask` auf Bohlen = deren Ebene; `abyss_at` (Sturz) und `on_deck`. Brücke genau schräg Südwest → Nordost (`prolog_bridge`), Plattform Radius `PLAT_R`.
Die Brückenenden reichen bis 40 px auf festen Grund (im Norden über die Felswand); `prolog_walkway` = [Kopf SW, Plattformrand SW, Rand NO, Kopf NO].
`deck_route(p)`: Schleifweg der Spinne über den näheren Brückenkopf zum Plattformrand. Sarg `coffinEmpty` in der Plattformmitte (`prolog_coffin`).
Reviere der Spinne `arenas["prolog"]` (Kopf NO) und `["prolog2"]` (Kopf SW), je 8 × 6 Kacheln auf festem Grund; Ausgangspunkt `prolog_lurk` = Brückenmitte.
`prolog_dusk` / `prolog_sea_dark` (Welt-x von–bis): nach Osten werden Licht und Meer dunkel (`Globals.sea_dark`, `scene.wgsl`).
Kneipe „Zur Letzten Flut“: Requisit `tavern` am Platz, Innenraum `tavern_room` im Meer nordwestlich. Geisterschiff westlich des dunklen Leuchtturms, abseits des Fährkurses.
`clear_prolog_coffin` räumt Sarg-Umkreis und beide Reviere (Leuchttürme, Pfosten, Flöße, Fackeln, Geisterschiff bleiben) und stellt drei Fackeln.
`prolog_area_of`: 0 Stillwasser (in der Mauer), 1 La Isla Alegre, 2 La Isla Oscura, 3 der Schlund (Brücke, Plattform, Rand).
`&pos=dorf|tuer|bruecke|tor|galgen|hafen|steg|leuchtturm|anleger|strand|schlund|revier|kopf|abgrund|dunkel|kokon|schiff`; `&reach` prüft Wege (`DEBUG.md`).

## world/plisle.rs – PixelLab-Insel und Prolog-Boden

`world/plisle.rs`: **PixelLab-Insel** `PL_ISLE` 25 (Schädelhorn):
flach (kein Hochland, keine Wege, kein `scatter`, keine Boden-Deko), `pl_ground` (Eckterrain aus dem Uferabstand, Kachelmaterialien danach),
`pl_props` (Ruinenbogen, Feuerstelle, Schädelpfähle, Ladung, Wrackbug, Ruderboot, Bewuchs nach Terrain);
der Boden-Bäcker holt die Farbe über `TerrainMap::art_px`.
**Prolog** ebenso, natürlich gegliedert: `prolog_nature` (Abstandsfelder: Rand, Fluss, Wege aus `prolog_roads`; Reviere der Spinne),
`pl_prolog_ground` setzt nur Eckwerte; gemalt wird prozedural im Waldstil (`sw_art::wald`, `art_px`): Alegre (`World.pla`, `G_PATH/G_MEADOW/G_SHADE/G_SAND`)
mit `ground_px`, Oscura (`World.plp`, Schlamm/Fels/Moos/totes Gras, Nachbarecken höchstens eine Stufe auseinander) mit `ground_px_dark`.
`pl_prolog_props` (Waldstil-Requisiten `w*`): auf Alegre dichter Wald in Gruppen (Palmen an der Küste, Birken am Fluss, Eichen mit Herbstgold, dunkle Bäume,
Herbstbäume, Büsche, Farn, Büschel, Blumen, Rohrkolben, Seerosen auf Fluss und Teich), im Dorf höchstens drei Gartenbäume;
auf Oscura tote, aschgraue Bäume, totes Gras, dunkler Farn, Dornen, Geröll an Klippe und Schlund. Frei bleiben Wege, Mauer, Häuser, Reviere.
Gestaltet in `world/prolog.rs` (siehe unten).

## world/prolog.rs – Dorf und Inseln

`prolog_roads` (Kacheln absolut): Kneipe → Platz → Hauptgasse → Galgentor → Galgenplatz → Stege → Fährsteg; Gasse über Lenes Brücke ins Westviertel,
Ufergasse, Leuchtturmweg; auf Oscura Anleger → Strand → Plateau → Brückenkopf NO, Randweg um den Schlund zum Kopf SW, zum dunklen Leuchtturm, zu Lenes Kokon.
`prolog_walls` (Mauer, Bögen, Tor), `prolog_village` (Kneipe `TAVERN`, Platz `SQUARE` mit Brunnen, Totenglocke `bellMast`, Ständen; zehn Hütten `cottage0..3`,
Ebba am Platz, Hinnerk am Westufer, Jesko innen am Tor, Ertrunkene; Lenes Tuch `prolog_cloth` an der Flussbrücke, Glockenhörige `prolog_bell_spawns`).
`put_near` sucht nahe dem Wunschort eine ebene Stelle passender Ebene; `put_on(kind, x, y, flip, lvl, mx, free)` nur auf freien Kacheln.
Innenraum `tavern_room` (15 × 11 Kacheln): Möbel `tv*`, Kamin mit PixelFX-Feuer, Zecher; man erwacht am Tresen (`prolog_start`), `prolog_door` vor der Tür.
`prolog_outside`: Galgenplatz `GALLOWS` (Galgen, Mastgalgen, Gräber, Rastfeuer `prolog_rest`, der Gehenkte `prolog_hanged`, Echo 1),
Stege mit Fischerbooten `sailboat0/1`, `prologFerry` und Floß am Fährsteg, Weg des Fährmanns zum Galgen `prolog_gallows_walk`, Leuchtturm `lighthouseRW` (`LIGHT_A`).
`prolog_oscura`: Anleger mit `prologFerry2` und Floß, Oststeg mit Ruderboot, Wracks `PROLOG_WRECKS` am Strand, `lighthouseDark` (`LIGHT_O`, Echo 3),
Gebein, Netze und Eier am Rand des Schlunds, Lenes Kokon `COCOON` (Echo 4), Echo 2 am Weg, Sarg in der Plattformmitte; `prolog_spot` liefert die Debug-Plätze.
## world/surf.rs – Brandungsstellen

`world/surf.rs` (**Brandung**, Runde 14, Punkt 31):
`compute_surf` am Ende der Erzeugung – Wasserkacheln mit Uferabstand 1 am offenen Meer (nicht `NAT_INLAND`, nicht im Prolog, nicht an Innenräumen),
daneben Fels/Basalt/Asche/Eis oder Land einer höheren Ebene (Klippe, Festungsmauer; keine Planken), etwa jede zweite;
`SurfPt` (Ort an der Kante, Richtung zum Wasser, `seed`, Stärke `big` 1 Fels bis ~2 Klippe), nach 512-px-Feldern sortiert (`surf_idx`, `surf_in`);
Log „Brandung an … Stellen“ (~2700, ~90 an Klippen und Mauern).

## world/wild.rs – wilde Inseln

`world/wild.rs`: 64 große **wilde Inseln** (`plan_wild`: rx 22–46 Kacheln, verteilt zwischen den festen Orten, nicht in Seegebieten/am Ende/im Prolog;
Biom nach nächstem Anker (Königsinsel oder Seegebiet); Gefahrenstufe 0–3 nach Entfernung; Namen aus Silben; Schlüssel „i<n>“).
`layout_wild`: Anleger zur Kartenmitte, Landeplatz (jede vierte mit Säbelfeuer), Herzstück je Art (`wild_feature`:
Lager, Ruine, Friedhof, Wrack, Hain, Schatz), Gegner mit `Spawn.lvl`, Truhen (`wild_chest`), Fundstücke,
nur zwei Wegmarken am Weg zum Herzstück (Grabsteine im Galgenstrand-Biom, sonst alte Steine), Wasserfälle.
`outer_routes`: Geisterschiff-Routen auf den Seewegen und 14 Schleifen draußen.

## world/view.rs – Streaming, Wasser, Deko

`world/view.rs`: **Streaming** (dazu Naturfälle als Kaskade über den Hang mit Schaumstufen und Quellringen, `draw_deep_fall` und `draw_prolog_dark`:
das Meer am Fuß des Prolog-Wasserfalls ist tiefschwarz): Boden in 256-px-Chunks (`ensure_chunks`, `CHUNK_SLOTS` 50, ältester Platz wird ersetzt).
Fehlt ein sichtbarer Chunk, wird er sofort gebacken (keine Löcher; nach Reisen mit größerem Budget; was noch fehlt, steht in `missing`).
Sonst entsteht der Ring um das Bild vorab, ein Chunk nach dem anderen über mehrere Bilder (`Job`/`Phase`:
Start → Paint in 16-Zeilen-Bändern → Encode in 32-Zeilen-Bändern) mit 5 ms je Bild.
Reine Wasser-Chunks sind ein einmal gebackener, zwischengespeicherter Chunk.
**Wasser** zeichnen die Chunks selbst (durchsichtige Pixel → `water_s` mit pixelgenauem Ufer); Ersatz-Wasser-Vierecke nur, wo kein Chunk liegt.
Grobe Maske `build_mask` je Kachel (Tiefe, Abgrund, Spiegelungen, Lücken).
Requisiten in 256-px-Eimern; **Boden-Deko** je Eimer erst beim Zeichnen (`deco_gen`, bis `DECO_KEEP` 900 Eimer, wenige je Bild), feste Deko (`world.deco`,
z. B. Meeresgrund) zusätzlich. Deko-Sprite-Cache `deco_spr`. Wasserfälle, Weltrand.
