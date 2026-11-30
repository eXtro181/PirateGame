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

## Startinsel Stillwasser (Entwurf 4, natürlich nach Hirta/St Kilda, 30.11.)

`world/prolog.rs`: drei Inseln im Meer, Lage relativ zu `Zone::Prolog.def()` (Ellipse × Winkel-Lappen + fBm): Dorfinsel `VI`, Galgeninsel `GI`, Spinneninsel `SI`.
Dorfinsel: Höhenfeld `vi_height` (Küste im Norden hoch, Bucht `BAY` tief, Hügel `HILL`, Bachtal eingekerbt, Rauschen ±0,3) → Ebene = abgerundete Höhe 1–4.
So folgen die Terrassen Höhenlinien im Bogen um die Bucht; an offenen Küsten fällt das Hochland als Klippe ins Meer, an der Bucht liegt der Kai (Ebene 1).
Galgeninsel Kuppe 2 (`KNOLL`), sonst 1; Spinneninsel Hochland 2 (`HL`), sonst 1. `prolog_merge_pockets`: Ebenenreste unter 40 Kacheln gehen in der Umgebung auf.
Jede Stufe nimmt `FACE_PX` (96 px) der oberen Terrasse ein: zum Meer/Abgrund und über mehrere Ebenen Basaltklippe, sonst Hang, im Dorf (`prolog_village_at`) Trockenmauer bzw. Kaimauer.
Treppen: auf Wegen (`compute_faces`), zufällige außerhalb der Wegkorridore löscht `prolog_finish`; `prolog_connect` rüstet für jedes Gebiet ohne Rückweg eine Treppe nach.
Gezeitendamm `DAM` (Ebene 1, Wasser beiderseits) führt von der Dorfinsel zur Galgeninsel; der Priel `PRIEL` quert ihn (Wasser auf Ebene 1, Holzbrücke).
Galgentor: zwei `galgentor`-Segmente am Dammanfang (`World.prolog_gate` + `prolog_gate_extra`), Mastpfosten ohne Kollision, Brückenpfosten.
Echte Brücken: `prolog_bridges` sucht Wasserläufe auf Wegen → `World.bridges` (`FootBridge`: Deckhöhe `z_at`, `on`, Sortierung `sort_y`).
Auf einer Brücke ist `blocked` falsch und `level_mask` umfasst Brücken- und Uferebene; Kunst `footBridge80` (O–W) bzw. `footBridgeNS80` (N–S).
Dorfbach `CREEK_VI` (zwei Kacheln breit, Ebene je Stelle aus dem Gelände) von der Quelle im Kerbtal bis in die Bucht; `prolog_creek_falls` setzt an jeder Stufe einen Fall,
zuletzt über die Kaimauer. `CREEK_E1/E2` (Spinneninsel, drei Kacheln) stürzen in den Abgrund. Fälle biegen sich zum weiteren Lauf (`Waterfall.bend`); die Kaskade sucht die Felskante,
und füllt je Spalte nur von der Kante aufwärts bis zum Bachwasser; Brücken entstehen erst danach über dem endgültigen Wasser (`prolog_bridges` in `prolog_finish`).
Stege `GI_PIER`/`SI_PIER` aus Planken (Ebene 1); Fährmann-Plätze `World.prolog_ferry[0/1]`, Floß je Ufer `World.prolog_boats` (`ferryRaft8`/`ferryRaft0`).
`prolog_water_path` (A* über Wasser, Küstenabstand teuer, geglättet) → `World.prolog_ferry_path`, der Kurs der Überfahrt.
Abgrund `HOLE` (`Mat::Abyss`, Radius 12 Kacheln mit Zacken und Ostbucht, Vorbild Holes of Scraada) auf der Spinneninsel; Laufsteg `WALK` und Plattform `PLAT` darüber.
Sarg `coffinEmpty` auf der Plattform (`prolog_coffin`); die Arme steigen `prolog_arm_depth` (260 px) unter ihm auf; E1/E2 stürzen östlich der Plattform in den Abgrund (deep 520/220).
`prolog_edge` = Abbruchkante des Abgrunds; die Spinne lauert westlich der Plattform (`prolog_lurk`), Revier `arenas["prolog"]` (10 × 6 Kacheln) davor.
`prolog_sea_dark` (Welt-y von–bis): südlich der Galgeninsel wird das Meer schwarz (`Globals.sea_dark`, `water_x` in `scene.wgsl`).
Kneipe: Requisit `lighthouseTavern` (Leuchtturm, 4 Geschosse, Glockenstube, Galeonenhalle am Fuß) auf dem Hügel; Innenraum `tavern_room` im Meer nordwestlich.
`prolog_finish` (aus `prolog_fall`): Treppen ausdünnen, Kaskaden, Abgrundkante, Spinnenlager, Revier, Geisterschiff an der Südwestküste der Spinneninsel.
`clear_prolog_coffin` räumt den Sarg-Umkreis und das Revier (Brückenpfosten, Flöße, Fackeln, Geisterschiff bleiben) und stellt zwei Fackeln.
PixelLab-Boden und Bewuchs gelten für alle Prolog-Ebenen ≥ 1 (`plisle.rs`); die Bewuchskarte `&floramap=prolog` deckt alle drei Inseln.
`&pos=tuer|dorf|bruecke|hafen|tor|damm|galgen|steg|anleger|schlund|revier|abgrund|schiff`; `&reach` prüft Erreichbarkeit und Rückwege (`DEBUG.md`).

## world/plisle.rs – PixelLab-Insel und Prolog-Boden

`world/plisle.rs`: **PixelLab-Insel** `PL_ISLE` 25 (Schädelhorn):
flach (kein Hochland, keine Wege, kein `scatter`, keine Boden-Deko), `pl_ground` (Eckterrain aus dem Uferabstand, Kachelmaterialien danach),
`pl_props` (Ruinenbogen, Feuerstelle, Schädelpfähle, Ladung, Wrackbug, Ruderboot, Bewuchs nach Terrain);
der Boden-Bäcker holt die Farbe über `TerrainMap::art_px`.
**Prolog** ebenso, aber natürlich gegliedert statt Zufallsflecken: `prolog_nature` (Abstandsfelder per Breitensuche:
Rand der Platte, Bach, Wege aus `prolog_roads`; `PrologNature`), `pl_prolog_ground` (`World.plp`, je Bereich:
im Dorf Fels nur in der Wegmitte, auf dem Platz und an Klippenrändern, Moos am Wegrand und an Bachufern, sonst Gras; auf der Galgeninsel totes Moos und Fels;
auf der Spinneninsel nackter Fels mit Schlammpfützen; Schlamm am Bach und um die Wracks;
Nachbarecken höchstens eine Stufe auseinander), `pl_prolog_props` (je Bereich:
auf der Dorfinsel bis zu sieben Baumgruppen im Bachtal und am Hangfuß (Windschutz), nie an der Klippenkante, Büschel gehäuft an Hangfuß, Kanten, Wegrand und Bach;
auf der Galgeninsel Gruppen toter, verdorrter, nachtgrüner und bleicher Bäume mit verwelktem Gras,
Dornen, dunklem Farn und Geisterblumen, auf der Spinneninsel dichteres Geröll; Schilf am Bach; zwei Netzbäume und Eier am Rand des Spinnenreviers;
Häuser, Figuren, Platz, Wege und Revier bleiben frei).
Gestaltet in `world/prolog.rs` (siehe unten).

## world/prolog.rs – Dorf, Galgeninsel, Spinneninsel

`prolog_roads` liefert die Wege (Kneipe → Platz → Dorfstraße → Lenes Brücke → Hafen → Damm → Galgeninsel → Steg; Kaiweg, Fischer, Obstwiese; Spinneninsel).
`prolog_village` (Vorbild Village Bay): Wegflags, Leuchtturm-Kneipe, Platz `SQUARE` mit Häusern, Häuserreihe an der Dorfstraße, Kai mit vertäuten Booten,
Fischer am Westufer, Obstwiese in Reihen am Osthang, Ertrunkene; `put_near` sucht nahe dem Wunschort eine ebene Stelle passender Ebene.
Innenraum `tavern_room` (15 × 11 Kacheln): Möbel `tv*` aus `structures.rs`, Kamin mit PixelFX-Feuer (`view.rs`), Zecher `prologGuest/Guest2/Drinker/Drunk/Dicer`.
Man erwacht am Tresen (`prolog_start`); `prolog_door` = vor der Kneipentür; `Door.tavern` für den Hinweis „Kneipe »…« betreten“.
Ebba, Hinnerk und Jesko stehen am Hafen vor dem Damm; Lenes Tuch `prolog_cloth` an der Brücke, Glockenhörige an `prolog_bell_spawns`.
`prolog_gallows_isle`: Galgen auf der Kuppe, Mastgalgen, Gräber, Rastfeuer `prolog_rest`, der Gehenkte `prolog_hanged`, Echo 1, Steg mit `prologFerry`.
`prolog_spider_isle`: Anleger mit `prologFerry2`, Gebein, Netze im Hochland, Lenes Kokon, Echos 2/3, Wracks `PROLOG_WRECKS`, Sarg auf der Plattform.
`put_on(kind, x, y, flip, lvl, mx, free)` setzt Requisiten nur auf die passende Ebene und freie Kacheln; `prolog_spot` liefert die Debug-Plätze.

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
