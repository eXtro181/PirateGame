# Architektur: src/game

## game/mod.rs – Game

`game/mod.rs`: `Game` (Ablauf, Kamera, Interaktion `interactables` nur im Umkreis des Spielers, Feuer/Reisen, Tod/Perlenfleck, Truhen, Tore, Segeln,
Zwischensequenzen `Cut`, Menübefehle `Cmd`, NG+, Ortsname `place_name`/`env_key`/`place_music` – wilde Inseln nach Biom, Seekarte aufdecken `chart_reveal`).
**`Game::near(x,y)`**: nur Gegner/NPCs/Dorfbewohner im Umkreis der Kamera (±1500 × ±1000 px) werden aktualisiert.
`hittables` nimmt auf See nur Haie/Ungeheuer in Schiffsnähe.

## Zeit im Spiel (Trefferstopp, Zeitlupe, Kamerastoß)

Zeit im Spiel: `Game.update` skaliert `dt` bei **Trefferstopp** (`hit_stop`, ×0,05) und **Zeitlupe** (`slow_mo(t, k)`);
Kamera, Licht und Bildwirkungen laufen mit `real_dt`.
`kick(dx, dy, k)` = gerichteter Kamerastoß (federt zurück).
`boss_intro_t` = Bossauftritt (Kinobalken, Zoom, bewusste Stille).
`sfx_at(name, x, y)` = Klang am Ort, `tension()` = Kampfspannung.

## game/look.rs – Bildwirkungen, Wetter, Tageszeit

`game/look.rs` (**Bildwirkungen, Wetter, Tageszeit**, Runde 13):
`Look` – Tageszeit (`DAY_LEN` 1800 s, `night()`), Wetterfronten (alle 40–110 s neues Ziel,
Regen/Schnee/Asche/Wind nach der Neigung der Stimmung `Env.rain/snow/ash/wind`), Nässe (steigt im Regen, trocknet langsam), Augen-Anpassung (`exposure`),
Aufprallbild, Druckwelle, Zoom (`zoom_in`, Grundzoom 1,22 bei „Kamera nah“), Kinobalken; `apply` schreibt `fx0..fx6`;
`Game::impact_frame` (nur mit Bildschirmzittern), `shockwave`, `low_hp_k`.

## game/feel.rs – Kampfgefühl

`game/feel.rs` (**Kampfgefühl**, Runde 13): perfektes Ausweichen (Treffer in den ersten 0,24 s der Rolle → Zeitlupe, Nachbilder, Ausdauer),
`material_hit` (Knochen, Funken, Geisterschleim, Splitter), Haltung der Bosse (`Boss.posture`, voll = `BS::Stagger`, Anzeige unter dem Bossbalken),
`update_feel` (Haltung erholt sich, Nachbilder, Atemwolken in der Kälte, Anzeige blendet sich nach 7 s ohne Anlass aus – `hud_a`), `draw_feel` (Nachbilder,
Ausholglanz vor gegnerischen Hieben), `player_lantern` (Laterne als Lebensanzeige), `smash_props` (Fässer/Kisten zerbrechen:
`hidden`), `update_fires_alive` (Glut und Funken an Säbelfeuern).

## game/surf.rs – Brandung

`game/surf.rs` (**Brandung**): je Stelle eigener Takt 3–6,2 s (`beat`);
beim Anschlag PixelFX-Platschen (`Px::Splash`, an Klippen größer, bei Wind stärker), selten gedämpftes „surge“;
gezeichnet ein atmender Schaumsaum, ein sich ausbreitender und zerfließender Schaumfleck und ein mit dem Wind verwehender Gischtschleier (`glow`).

## game/sealife.rs – Fische und Treibgut

`game/sealife.rs`: Fischschwärme in Ufernähe (Abziehbilder unter der Oberfläche, scheuen das Schiff) und Treibgut auf hoher See
– ortsfest aus einem Raster abgeleitet, ohne Speicher.

## game/tide.rs – Die Letzte Flut

`game/tide.rs` (**Die Letzte Flut**, Sieg-Sequenz nach Malakor, siehe Spielwelt):
`start_tide`, `update_tide`/`draw_tide`, `tide_swap`, `debug_tide_at`, `tide_env`/`tide_music`;
die Spinne nutzt die Kletterbilder („cast“) zum Spinnen und Hinaufklettern; Geister mit `flags::GHOST`;
Epilog in `Ui.story` (`hud.rs` zeichnet es über der Abblende).

## game/hub.rs – Glutwacht-Leben

`game/hub.rs` (**Glutwacht-Leben**, Nutzerwunsch 8.11.): `HubLife` in `Game.hub`.
**Krakenaugen**: alle 16–40 s (erstmals nach 9 s) ein Augenpaar an einer freien Stelle des Beckens im Bild (`pick_eyes_spot`:
5–16,5 Kacheln vom Mittelpunkt, `hub_cell` = Wasser, nicht im Streifen hinter der Brücke), 3,6–5,4 s: weiche gedrehte Abziehbilder unter der Oberfläche (`ell`:
Leib, sieben Arme, Augenhöhle, mandelförmige bernsteingelbe Augäpfel, waagrechte Pupillen, die dem Spieler folgen, Blinzeln),
dazu `glow` und ein schwaches Licht, Blasen, Klang „bubbles“/„surge“.
**Brückenspinne**: wenn im Prolog verschont (`!save.spider`) und die Kamera näher als 1500 px an der Glutwacht ist (`hub_spider_on`),
lädt `build_prolog_boss` die Spinnenbilder in den Boss-Bereich (~0,6 s, nur bei Bedarf);
sie hängt kopfüber (Gehbilder mit `rot` π, Füße an der Bogenunterseite `z(x) − 4 − Bogenstärke`, hinter der Brücke einsortiert,
die Bogenstirn verdeckt die Beine), läuft mit 36 px/s zwischen den Brückenköpfen hin und her, hält inne (2,5–6 s an den Enden), leises „skitter“ in der Nähe;
kein Gegner, nicht angreifbar.

## game/gallows.rs – Galgen-Sequenz

`game/gallows.rs` (**Galgen-Sequenz**, Nutzerwunsch 8.11.):
Wer in Stillwasser (in der Stadtmauer, `World::prolog_town_at`, samt Kneipe; `TOWN` „stillwasser“, `hostile.rs: prolog_town`) einen Ertrunkenen schlägt,
bringt das Dorf gegen sich auf (Banner „STILLWASSER ERHEBT SICH“, nicht gespeichert, `end_prolog` vergisst es):
die Ertrunkenen werden zu `drownMobA/B/C` (Leben 440–520, Schaden 40–54, meergrün getönte Mob-Bögen).
Tötet einen die Meute (`Game.folk_kill`, gesetzt über `cur_folk` in `update_enemy`), beginnt statt der Sarg-Niederlage `Cut::Gallows` (`start_gallows`;
Zeitplan `DRAG_T` … `END`): schwarz, man hängt am Galgen auf dem Galgenplatz vor dem Tor (`gallows_prop`: westlich von `prolog_split`; mittlerer Gehängter fehlt über `World.hang_free`;
gezeichnet wird das Leichen-Bild der Spielfigur um 90° aufgerichtet, ohne Waffe, pendelnd), darunter acht Ertrunkene mit Fackeln (`draw_gallows`),
Nacht (Lichtstimmung „galgen“, `night_k`; danach `Game.gallows_night`), die Menge geht, der Fährmann kommt den Weg `World.prolog_gallows_walk` herauf
(die Straße von den Stegen herauf), schneidet den Strick durch, der Leichnam fällt, er hebt ihn auf (Abblende) → `Step::Coffin`:
Ablegen jenseits des Brückenkopfs Nordost (`World.prolog_walkway[3]`, `Q_ACROSS` gesetzt) → `start_coffin(true)`.
Der Schleifweg (`Drag`, Weg aus `World::deck_route`) führt über den näheren Brückenkopf und die Brücke zur Plattform, nie quer über den Schlund;
die Spinne steigt über die Ostkante der Plattform hinab (dort kreuzt ihr Weg die Brücke nicht) (`World.prolog_plat`).
Lange Schleifwege (über `HOP_LEN` 1300 px) blenden kurz nach Beginn des Schleifens ab und springen auf dem Weg auf `HOP_NEAR` 460 px an den Sarg heran
(`coffin_hop_at`, `Game.coffin_hop`); wer in den Abgrund stürzt (`World::abyss_at`, nicht auf den Bohlen), wird von `last_safe` geholt.
Ohne lebende Spinne endet die Sequenz mit Abblenden (`Step::End` → `end_prolog`).
Während Galgen- und Sarg-Sequenz kein Ortsname.

## game/crossing.rs – Überfahrt im Prolog

`game/crossing.rs` (Entwurf 4): Fährmann-Dialog → `Cmd::Ferry` → `start_crossing` → `Cut::Crossing { t, to_si }` (Dauer `cross_t`: Kurslänge / 85 px/s, 6–14 s).
Das Fährfloß folgt `World.prolog_ferry_path` (A* übers Wasser) vom Liegeplatz `prolog_boats[0]` zu `[1]` bzw. zurück, sanft an- und ablegend.
Es dreht sich in Fahrtrichtung (`raft_frame`: 16 Kurse → Bild `ferryRaft0..8`, gespiegelt), der Fährmann stakt am Heck (`pole`), die Spielfigur steht am Bug.
Laterne am Heck, Kielwasser, Stakenstöße, ein Flüstern; Kamera über `cam_hold`.
Danach steht man am anderen Steg (`World.prolog_ferry`); `Q_ACROSS` merkt das Ufer, an dem Fährmann und Floß warten (`ferry_away`, `sync_ferry`).
Wiederbeleben im Prolog löscht `Q_ACROSS` (man erwacht diesseits).

## game/prolog.rs – Prolog-Stimmung

`game/prolog.rs` (**Prolog-Stimmung**, 8.11.): `prolog_dark` (0 auf La Isla Alegre und in der Kneipe, 1 auf La Isla Oscura,
weich nach Welt-x über `World.prolog_dusk`) mischt die Lichtstimmung `prolog_dorf` → `prolog` (in der Kneipe `kneipe`) und den Nebel (`draw.rs`);
Ortsnamen der Bereiche `AREAS` (Stillwasser, La Isla Alegre, La Isla Oscura, Der Schlund; `World::prolog_area_of`) mit etwas Spiel an den Grenzen (`prolog_area_now`, `Game.prolog_area`, `place_name`);
Musik `prolog_music` (Dorf „leine“, Dunkel „tiefe“, nach der zweiten Vorahnung Stille); `update_prolog`:
solange die Spinne unter der Brücke krabbelt (`update_spider_crawl`), Schritte je nach Abstand zu ihr (ab 1700 px;
Lautstärke 0,06–0,86, alle 5,5–0,9 s) und drei Vorahnungen (`HINTS`, je Schwelle einmal, `Game.prolog_hint`).

## game/hostile.rs – feindliche Siedlungen

`game/hostile.rs` (**feindliche Siedlungen**, Nutzerwunsch 7.11.):
alle NPCs sind angreifbar (`Target::Npc/Walker`, nur für Hiebe und Geschosse des Spielers über `npc_targets`, nicht beim Anvisieren), aber friedlich;
ein Treffer in einer Siedlung (`npc_town`/`walker_town`, Händler über `shop_<schlüssel>`) macht sie feindlich (`save.hostile`, Banner):
Dorfbewohner werden zum Mob (`mobA/B/C` mit `Enemy.folk`, `sync_hostile` nach jedem Neuerzeugen der Gegner und bei `hostile_dirty`),
benannte Figuren verweigern Gespräch und Handel (`npc_refuses` → `dialog_for`), in der Glutwacht stehen Wachen bei ihnen;
außerhalb von Siedlungen nur ein Zucken („Lass das!“), Crew und Geisterkapitän gehören nirgends dazu.
**Sündenstatue** (`Use::Sin` → `sin_menu`, `Cmd::Atone`): Frieden je Siedlung für `atone_cost` = 1500 × (1 + 0,5·NG) Perlen.

## game/summon.rs – Schiff rufen

`game/summon.rs` (**Schiff rufen**: das Schiff ruht in der Tiefe; am Steg „Rufe dein Schiff“ → `Cut::Summon`: spektakulär (Nutzerwunsch 7.11.):
Rumpeln, wachsender Schatten, Licht aus der Tiefe, das Wasser kreist (`fx:whirl`-Sprites), Wellenringe;
nach `BUBBLES` 2 s Durchbruch mit Fontäne (`Px::Geyser`), Masten zuerst (`SprOpt.cut_bottom`), das Schiff springt über die Wasserlinie (`Ship.lift` bis 30 px),
krängt (`Ship.tilt` = `SprOpt.rot`) und kracht bei `IMPACT` zurück (Gischt rundum, drei Wellenringe, Nebel, Klang „plunge“), Wasserfälle von Deck,
schaukelt aus (`rise_pose`); Wasser läuft herab (Tropfen, Rinnsale, nasse Färbung `Ship.wet`), automatisch an Bord;
beim allerersten Mal vorher Wurf des Flaschenschiffs (`Use::Bottle`, Bogen, Lichtblitz, Glasscherben, Platschen; danach `save.ship_raised`);
beim Anlegen versinkt es (`Ship.sinking`, `SINK` 3,4 s, `sink_pose`:
legt sich zur Seite, Sog `draw_ship_vortex` mit Licht aus der Tiefe, platzende Blasen, zuletzt eine Fontäne).
Kapitän Kielholer (Boss `captain` der Galgenfeste, einphasig, `CAPTAIN_*`) zerfällt zu seinem Geist (`ghostCaptain`); der gibt das Flaschenschiff (`Cmd::TakeBottle`, `save.bottle`) und löst sich auf (`ghost_fade`, `npc_gone`);
ohne Flasche: „Ein verlassener Steg“)

## game/coffin.rs – Prolog-Ende am Sarg

`game/coffin.rs` (**Prolog-Ende am Sarg**: Zeitplan `plan`/`finish`, Sieg = hineinsteigen und Deckel zu,
Niederlage = die Spinne spinnt die Leiche zu einem weißen Kokon ein (`x:wrapH`/`x:wrapV`, Fäden `silk`),
schleift ihn an einem Faden hinter sich her zum Sarg (`Drag`:
Weg zuletzt quer über das Kopfende, `RUN_Y` 100 px nördlich des Sargfußes, Fadenlänge `DRAG_LEN` 135 px – der Kokon bleibt hinter ihrem Hinterleib sichtbar –,
95 px/s; Kokon-Requisiten der Insel im weiten Umkreis des Kampfes und am Todesort werden verborgen, sonst sähe man einen „liegen bleiben“), dreht sich um,
hebt ihn mit den Vorderbeinen hinein, schiebt den Deckel zu, huscht am Kopfende vorbei zur Ostkante der Plattform und
klettert kopfüber hinab ins Schwarze des Schlunds (`Boss.climb` 2 + Ausblenden); erst danach zwei Riesenarme südöstlich aus dem Schlund (`arm_path`, abseits der Brücke:
Catmull-Rom vom schwarzen Grund über die Klippe, Umschlingung um den Sarg, Leuchtpunkte), Sarg wird hinabgezogen; Kamera per `cam_hold`, Spinne per `Boss.cine`;
die drei Fackeln am Sarg geben sehr helles Licht (seit Runde 14 etwas gedämpft, Farbe 1,7/0,96/0,42
– mit Augen-Anpassung und Streulicht-Hof überstrahlten sie sonst die ganze Szene), der offene Sarg ein warmes.
**Sarg, Deckel und Fackeln** (`prolog_coffin_prop`, `prolog_torch_props`) sind verborgen, solange der Kampf nicht entschieden ist (`prolog_coffin_props`);
beim Sieg (1,4 s nach dem Tod der Spinne) bzw. zu Beginn der Niederlage erscheinen sie (`reveal_prolog_coffin`/`coffin_reveal`:
Nebel, Einblenden 1,7 s, die Fackeln entzünden sich bei 0,6 und 0,95 s).
Tod im Prolog durch Spinne oder Dorf setzt nur `coffin_due` (sonst `prolog_revive`); die Sequenz beginnt zu Beginn des nächsten Bilds – stirbt man durch einen Hieb der Spinne,
ist sie während ihres Zugs per `mem::replace` aus `bosses` genommen (`update_boss`), `start_coffin` fände sie dort nicht.
Ob die Spinne kämpft, fragt `player_died` daher über `spider_fighting` ab: während `update_boss` merkt `Game.boss_busy` Schlüssel und Kampfzustand des echten Bosses.

## game/actors.rs – Spieler, Gegner, NPCs, Geschosse

`game/actors.rs` (Spieler, Gegner-KI mit Gefahrenstufe `lvl`: Leben ×(1+0,35·lvl), Schaden ×(1+0,12·lvl), Perlen ×(1+0,4·lvl);
NPCs, Wanderer, Geschosse, Schaden; Hiebe, Treffer, Paraden, Schüsse und Tode lösen PixelFX-Effekte aus)
- Sturzangriff (15.11.): `Player.plunge` (im Sprung angegriffen, `t < 0,85`), `plunge_strike` bei der Landung: Radius 52, Schaden
  `dmg · heavy_mul · 1,5`, ×2 gegen `ES::Idle`/`ES::Lurk` („Hinterhalt!“), Druckwelle, Trefferstopp; `Player.land_t` = Landestauchung.
- Tode nach Schadensart: `HurtOpt.kind` (0 Hieb, 1 Feuer, 2 Frost/Blitz, 3 Wucht) → `Enemy.last_kind` → `enemy_die` (Effekte) und
  `draw.rs` (verkohlt getönt bzw. kein Leichnam bei Frost). Feuer: `explode`, Feuerball; Frost/Blitz: Eissplitter, Blitzkette; Wucht: Sturz, schwerer Hammer/Knüppel.

## game/boss.rs – Könige, Malakor zu Fuß, Meeresspinne

`boss.rs` (4 Könige × 2 Phasen + Malakor zu Fuß `mega` + die **Riesige Meeresspinne** `spider` im Prolog
– krabbelt von Anfang an kopfüber unter der Brücke über dem Schlund (`Boss.under`, `game/schlund.rs`: `Game.crawl`, 36 px/s, Pausen, Klicken in der Nähe);
kommt man einem Brückenkopf auf 300 px nahe (oder betritt die Bohlen bzw. ein Revier), huscht sie darunter zu diesem Kopf (`spider_wake`, `Game.rise`, 300 px/s)
und springt in hohem Bogen (`Boss.hop`, 0,9 s) dahinter auf den Rand – erst dann Name, Kinobalken und Brüllen; ihr Revier ist das an diesem Kopf (`Boss.arena`);
Elementeffekte `el_fx`: Feuerring/Flammensäule, Frostnova/Eissplitter, Blitzschlag, Erdstachel, Geysir, Säure;
die Spinne **schleudert Netze** (`AK::Volley` → drei `Shot`s „web“ im hohen Bogen mit Faden vom Maul, entfalten sich im Flug; beim Aufschlag `web_lands`:
Volltreffer spinnt ein (`Game.web_t` 1,25 s, Angriff/Ausweichen reißt los), sonst bleibt ein Netz kleben (`WebPatch`, `WEB_LIFE` 7 s, verlangsamt auf 42 %,
Hindurchrollen zerreißt es))

## game/endboss.rs – Endkampf-Ablauf

`endboss.rs` (Endkampf-Ablauf `EP`)

## game/seaboss.rs – Seebosse

`seaboss.rs` (4 Seebosse)

## game/seamon.rs – Seeungeheuer

`seamon.rs` (**Seeungeheuer**: 10 Arten `SK`, ~420 Stück, Zustände Sleep/Rise/Hunt/Strike/Dive/Dead, nur nahe am Schiff aktiv, `sea_slams` für Tentakelschläge,
Ziel `Target::SeaMon`)

## game/ship.rs – Schiff, Geisterschiffe, Haie, Kraken

`ship.rs` (Schiff – 74 px/s je Segelstufe, `depth`/`wet`/`sunk`/`sinking` für Auftauchen, Nässe und Versinken –, Crew an Deck, Geisterschiffe, 60 Haie,
Kraken `KRAKEN_HOME`, Strudel und Krakenarme)

## game/crew.rs – Crew-Geschütze

`crew.rs` (Crew-Geschütze, zielen auch auf Ungeheuer)

## game/critters.rs – Tiere

`critters.rs` (Tiere)

## game/draw.rs – Figuren/Gegner zeichnen

`draw.rs` (Figuren/Gegner zeichnen)

## game/env.rs – Licht und Stimmung je Zone

`env.rs` (Licht/Stimmung je Zone, „wild“, Seegebiete)

## game/fx.rs – Partikel und Effekte

`fx.rs` (Partikel, Kettenblitz, Telegraphen, `px` = laufende PixelFX-Effekte; die eigenen Hiebbögen und Druckringe sind entfernt)

## game/dialog.rs – Dialoge

`dialog.rs`

## game/data.rs – Spieldaten und Spielstand

`data.rs` (Gegenstände, Gegner, Könige, Crew, Läden, Spielstand `Save` v7 mit `prolog`/`spider`/`bottle`/`ship_raised`
– `migrate` v6 verschiebt alte Positionen in die neue Welt, löscht alte Wild-Schlüssel und die Seekarte, v7 gibt alten Fahrten ihr Schiff (`ship_raised`) –,
Schiffsausbauten `SHIP_MAX` 20 mit `ship_speed_mul`/`ship_turn_mul`/`ship_hull`/`ship_dmg_taken`/`ship_atk_mul` (bis 10 wie früher, darüber schwächer),
Seekarte `CHART_*`/`chart_*`)

## game/input.rs – Eingabe

`input.rs`.

## Versalzung, Stimme im Wasser, Überlieferung, Eide (15.11.)

- Versalzung: `Save.salt` (0..5, `serde(default)`), `data::salt_k` multipliziert `max_hp`; +1 je Tod in `player_died` (nicht im Prolog),
  `Game::cleanse_salt` nach Königs- (`boss.rs`) und Seeboss-Sieg (`seaboss.rs`); HUD-Kruste in `hud.rs` (`bw`).
- Stimme im Wasser: `Game::fire_voice` wählt je Rast einen Gedanken; `Game.voice_q` wartet, bis kein Menü/Dialog offen ist.
- `Timed::Whisper` zeigt einen Gedanken zeitversetzt; `Ui::whisper` bricht lange Gedanken in zwei Zeilen um.
- Überlieferung: `Item.lore`, `Weapon.lore` (`data.rs`); Läden zeigen Wirkung + Überlieferung (Listen jetzt mit drei Beschreibungszeilen).
- Die vier Eide: `oath_pages(el)` am Ende von `game/mod.rs`, Dialog beim ersten Einsetzen in `use_slot`; vierte Figur: Seite über die Stimme.
- Wiedergänger: `Save.revenant` (alter Perlenfleck beim zweiten Tod, `player_died`), Gegner `revenant` (`data::enemies`, Bogen = Kopie von
  `art.player`, eingetragen in `refresh_player`), erscheint in `spawn_all`; erschlagen → Perlen zurück (`enemy_die`). Test: `&revenant`.
- Laternenmagd „Über dich“ (`dialog.rs`, `maid`): vier Stufen nach `missing` und `end_won`.
- Logbuch: Gegenstände `log1..log8` (`ITEMS`), auf wilden Inseln mit `k % 8 == 3` (`layout_wild`); Text in `lore` (Gedanke nach dem Fund).
- Regenspritzer: `update_feel` (feel.rs) setzt bei Regen PixelFX-Platscher um die Kamera, nicht auf Wasser, nicht drinnen.
- Welt nach jedem König: in der Ziel-Lichtstimmung (`game/mod.rs`, nach `env::env(self.env_key(), …)`) bei besiegtem König der Insel
  Regen ×0,35, Schnee ×0,6, Asche ×0,5, Nebel ×0,7, Strahlen ×1,3, Umgebung ×1,08. Weberin: Thema beim Geisterkapitän (`dialog.rs`).
