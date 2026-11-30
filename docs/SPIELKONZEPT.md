# Throne of the Drowned – Spielkonzept

Gesamtdokument zu Idee, Spielablauf, Welt, Figuren, Systemen, Grafik, Klang und Technik.
Stand: 1. November 2026 (Version 0.6, Zweig `perf`). Technische Kurzreferenz für die Entwicklung: `CLAUDE.md`.

---

## 1. Überblick

| | |
|---|---|
| **Titel** | Throne of the Drowned (Arbeitstitel bis Oktober 2026: „Schwarzwasser“) |
| **Genre** | Soulslike-Action-RPG mit Seefahrt, Top-Down-3/4-Sicht |
| **Plattform** | Browser (Desktop und iPhone), WebGL2, läuft ohne Installation |
| **Live** | https://extro181.github.io/PirateGame/ |
| **Sprache** | Deutsch (alle Texte, Dialoge, Menüs) |
| **Technik** | Rust + Bevy 0.16 mit eigenem wgpu-Renderer, kompiliert nach WebAssembly |
| **Besonderheit** | Keine einzige Bild- oder Audiodatei: Grafik, Welt, Musik und Klänge entstehen beim Start aus Code |

**Kurzbeschreibung.**
Du bist ein Ertrunkener, den die See zurückgegeben hat.
Du erwachst in einem Sarg auf einem Piratenfriedhof, findest eine Festung voller Feuer und zerbrochener Throne und erfährst,
dass vier Geisterkönige und vier Ungeheuer der See die Welt zwischen sich aufgeteilt haben.
Hinter allem steht Malakor, der Ertrunkene König, der am Ende der Welt auf seinem Fliegenden Holländer wartet.
Er hat das Spiegelbild des Mondes gestohlen – seitdem steht die See still, und die Letzte Flut, die die Ertrunkenen heimträgt, kommt nie.

**Säulen des Spiels**
1. **Dark Fantasy**: gedämpftes Licht, Lichtinseln aus Feuern und Laternen, Nebel, Stimmung je Gebiet.
2. **Soulslike-Kampf**: Ausdauer, Rolle, Parieren, schwere Bosse mit zwei Gestalten, Tod mit Perlenfleck.
3. **Seefahrt**: eigenes Schiff mit Crew, Breitseiten, Seeungeheuer und Geisterschiffe.
4. **Handgemachter Look aus Code**: HD-Pixelart mit Licht, Höhe und 3D-Wirkung, vollständig prozedural.

---

## 2. Geschichte und Spielablauf

0. **Prolog – Stillwasser, die Galgeninsel und der Abgrund** (Entwurf 4, 29.11.):
   Das Spiel beginnt auf **Stillwasser** in der Nordwest-Ecke, drei mit PixelLab gestalteten Inseln, die nach Süden immer düsterer werden.
   Man erwacht **am Tresen der Kneipe „Zur Letzten Flut“**:
   Gläserklirren im Dunkeln, dann blendet die warme Schankstube auf – eingerichtet wie eine echte Hafenkneipe:
   ein langer Schanktresen mit Messingleiste, Zapfhähnen, Krügen und Kerzen, Barhocker davor, hinter dem kahlen,
   bärtigen Wirt Klaas ein Fassgestell und zwei Regale voller Flaschen, ein Kamin mit prasselndem Feuer und Teppich davor, ein Aushangbrett mit Steckbriefen,
   runde Tische mit Stühlen und Kerzen, ein langer Tisch mit Bank, zwei Tragpfosten mit Laternen, ein Kronleuchter über dem Gang, Kisten, Fässer, eine Kanone,
   Anker, Netze und die Piratenflagge.
   An den Tischen sitzen Zecher (einer schläft über seinem Glas, einer würfelt seit hundert Jahren nur Sechsen), einer steht am Tresen.
   „Na, endlich wach?“
   **Die drei Inseln (Entwurf 4, 29.11.; natürlich überarbeitet 30.11.)**: Vorbild ist **Hirta (St Kilda)** mit der Village Bay – eine echte,
   verlassene Insel, deren Dorf am Hang über einer Bucht liegt. Die **Dorfinsel** steigt nach Norden zu einem Hügel an, auf dem ein **Leuchtturm**
   mit vier Geschossen steht; in seiner offenen Glockenstube hängt die Totenglocke, an seinen Fuß ist eine Galeone gebaut, deren Rumpf die Schankstube bildet.
   Die Terrassen folgen den Höhenlinien im Bogen um die Bucht: im Dorf Trockenmauern mit Steintreppen, draußen grasige Hänge, an den offenen Küsten
   Basaltklippen mit hellen Kotstreifen der Seevögel und Flechten. Oben unter dem Hügel liegt der Platz mit Brunnen und Ständen, darunter stehen die Häuser
   von **Stillwasser** in einer Reihe an der Dorfstraße, unten am Wasser der Kai mit vertäuten Booten, am Westufer die Fischer, am Osthang die Obstwiese in Reihen.
   Der Bach entspringt auf der Hochweide, fließt schmal im Kerbtal durchs Dorf, fällt in gebogenen Fällen über jede Stufe und zuletzt über die Kaimauer
   in die Bucht; über ihn führen drei Holzbrücken mit Geländer (an der Dorfstraße verschwand Lene). Bäume wachsen geschützt im Bachtal und am Hangfuß.
   Jede Terrasse, in die man hinabspringen kann, hat eine Treppe zurück. Um die Dorfinsel liegt klares, blaues Meer.
   Vom Hafen führt der **Gezeitendamm** – Wasser zu beiden Seiten, eine Holzbrücke über den Priel – zur kleinen **Galgeninsel**;
   am Dammanfang sperrt das **Galgentor** (Fallgitter zwischen Mastpfosten) den einzigen Weg.
   Auf der Galgeninsel steht der Galgen auf einer Kuppe, darunter Gräber, Mastgalgen, das Rastfeuer und der Gehenkte;
   im Süden wartet am Steg der **Fährmann** (Kapuzenmantel, Laterne) mit seinem Floß.
   Auf seinem **Fährfloß** stakt er hinüber zur **Spinneninsel** – das Floß folgt dem offenen Wasser um die Küsten und dreht sich in Fahrtrichtung –,
   und das Meer wird dabei immer dunkler, bis es schwarz ist wie Tinte.
   Dort liegen Gebein am Weg, Netze und Lenes Kokon im Hochland, ein Wrackfriedhof, das **Geisterschiff** an der Südwestküste –
   und der **Abgrund**, ein eingestürzter Höhlenschlund mit zerklüftetem Rand (Vorbild Holes of Scraada, Shetland), in den zwei Bäche als Wasserfälle stürzen.
   Ein Laufsteg aus Planken führt hinaus auf eine Plattform, die über der Tiefe schwebt; dort erscheint später der Sarg.
   Draußen liegt **Stillwasser**, ein helles Dorf im Morgenlicht voller freundlicher **Ertrunkener** (fahle, meergrüne Haut, nasses Haar, Tang an der Kleidung,
   schwach leuchtende Augen), die nicht wissen, dass sie tot sind:
   ein Dorfplatz mit Brunnen und Marktständen, Fachwerkhäuser, die Ecke der Fischer mit Netzen und Booten, Obstwiesen jenseits einer Brücke über den Bach.
   Es ist immer Morgen, das Bier schmeckt nach Salz, die Netze sind immer leer, und alle raten: Geh nicht nach Süden.
   Am Gezeitendamm warnt Matrose Jesko.
   Man kann die Ertrunkenen angreifen – aber dann **erhebt sich ganz Stillwasser**:
   Alle Dorfbewohner werden zu einer zornigen, meergrünen Meute, die viel zu stark ist.
   Erschlagen sie einen, wird es schwarz, und man hängt am Galgen auf der Kuppe der Galgeninsel,
   darunter steht stumm die Menge mit Fackeln („Stillwasser vergibt nicht.“).
   Dann sinkt die Nacht herab, die Menge wendet sich ab und verliert sich im Nebel, und eine Laterne schwankt den Weg vom Steg herauf:
   Der **Fährmann** steigt die Kuppe hinauf, schneidet den Strick durch, hebt den Leichnam auf („Die Wächterin wartet schon.“) und rudert ihn hinüber.
   Auf der Spinneninsel übernimmt die Spinne – von da an wie bei der Niederlage gegen sie.
   Ist die Spinne schon tot, verblasst die Galgennacht einfach, und man erwacht am Galgenstrand.
   Wer über den Damm geht, dem dämmert es: Bannpfähle mit Schädeln, Galgen mit Gehängten, Käfige, Gräber, tote und bleiche Bäume auf der Galgeninsel.
   Drüben auf der Spinneninsel Gebein – Schädelhaufen, sitzende Tote, Knochen –, Netze auf Pfählen und über dem Boden, Kokons, Eier, nur Leuchtpilze geben Licht;
   im Osten ein Wrackfriedhof mit drei Schiffen im Morast.
   Licht, Nebel und Musik folgen dem Weg: im Dorf ein Shanty, im Dunkeln die Tiefe, zuletzt Stille.
   **Erweitert (27.11.)**: Im Wasserfass der Kneipe spiegelt sich die Laterne, aber nicht das eigene Gesicht – erste Ahnung, tot zu sein.
   Drei schimmernde **Erinnerungen** (Galgeninsel, Gebein, Hochland) zeigen das eigene Ertrinken: der Sturm auf der „Seeschwalbe“, das Spiegelbild
   des Mondes, das vom Meer verschwindet, und die Arme aus Seide mit der Stimme der Weberin; alle drei geben eine Rumflasche mehr.
   **Ablauf (29.11.)**: Nach dem ersten Gespräch mit Wirt Klaas läutet die **Totenglocke**. Die Gäste stehen wie an Fäden gezogen auf und gehen hinaus,
   die Ertrunkenen im Dorf wandern zur Bachbrücke und steigen ins Wasser. Klaas fleht: Seine Tochter **Lene** spülte an der Brücke die Krüge – bring sie zurück.
   An der Brücke im unteren Dorf warten drei schwache **Glockenhörige** (erster Kampf) und nur Lenes nasses Kopftuch; kleine Fußspuren führen nach Süden.
   Das **Galgentor** am Anfang des Gezeitendamms öffnet Matrose Jesko erst, wenn man ihm das Tuch zeigt, und lässt das Fallgitter
   hinter einem fallen (von Süden bleibt es zu). Hinter dem Tor zieht ein **Sturm** auf (Regen, Blitze, fernes Grollen), ein **Rastfeuer** auf der Galgeninsel füllt Leben
   und Rum auf – wer im Prolog nicht durch die Spinne oder das Dorf stirbt, erwacht dort bzw. vorher wieder am Tresen.
   Am Südufer der Galgeninsel wartet **Der Gehenkte** (Zwischengegner; sein Strick war Spinnenseide).
   Am Steg setzt der Fährmann einen auf Wunsch über – und auch wieder zurück.
   Im Kokon im Hochland der Spinneninsel liegt **Lene**, tot, aber aufbewahrt, mit Perlen als Fährgeld in der Hand.
   Nach dem Sieg erzählt die Weberin (mit einer Seite über Lene und die Glocke) und bietet eine **Gabe** an: Lebensfaden (eine Rumflasche mehr),
   Seidenhaut (10 % weniger Schaden) oder Giftzahn (10 % mehr Waffenschaden); dann legt man sich selbst in den Sarg.
   Nach Überfahrt und Herausklettern zeigt ein Blitz **Kapitän Kielholer** oben auf seinem Plateau; drei Skelette kehren vom Kai zurück,
   und man schlägt sich zum Säbelfeuer des Sarghofs durch – erst dort endet der Prolog („Ende des Prologs – deine Fahrt beginnt“).
   Je näher man der Spinne kommt, desto lauter hört man ihre Schritte – erst ein Rascheln, dann das Klicken vieler Beine auf Fels –,
   und drei Vorahnungen ziehen durch den Kopf: „… ein leises Rascheln …“, „… was bewegt sich da …?“, „… Schritte.
   Viele Beine. Ganz nah …“.
   Mitten in der Spinneninsel klafft der Abgrund; zwei Wasserfälle stürzen hinein, ihr Rauschen verliert sich in der Tiefe.
   Hier lauert die **Riesige Meeresspinne**, der erste Boss – nicht schwer, besiegbar, aber nicht zwingend; andere Gegner gibt es dort nicht.
   Sie hängt von Anfang an in der Wand des Abgrunds westlich des Laufstegs, nur ihre Augen und Beine ragen über die Kante;
   betritt man ihr Revier vor dem Steg, krabbelt sie herauf und springt mit einem Aufschlag auf den Fels – der Kampf beginnt.
   Ist der Kampf entschieden, steigt auf der Plattform über dem Abgrund Nebel auf, der offene **Sarg** erscheint, links und rechts eine helle Piratenfackel.
   Wer die Spinne besiegt, sieht aus ihrem Leib einen Geist steigen: die **Weberin**, einst Fährfrau der Letzten Flut. Sie erzählt kurz ihre
   Geschichte und den Mondraub, schenkt eine Gabe und verblasst – auf der Plattform erscheint sie wieder und bittet in den Sarg;
   man legt sich hinein, die Weberin schiebt den Deckel zu und ruft die Arme der Tiefe, die den Sarg in den Abgrund ziehen.
   Wer gegen sie fällt, stirbt nicht einfach:
   die Spinne wickelt den Leichnam in einen weißen Kokon, zieht ihn an einem Faden hinter sich her bis zum Sarg,
   hebt ihn mit ihren Beinen hinein, schiebt den Deckel zu und krabbelt dann selbst kopfüber in den Abgrund, bis die Tiefe sie verschluckt.
   In beiden Fällen schlängeln sich erst dann langsam zwei riesige Arme aus dem Abgrund herauf,
   umschlingen den Sarg und ziehen ihn hinab ins Dunkel – und man erwacht im ursprünglichen Sarg am Galgenstrand; das reguläre Spiel beginnt.
1. **Überfahrt und Erwachen** (Galgenfeste): Draußen auf See legen Tentakel den Sarg von oben ins Wasser, die Augen des Kraken tauchen auf;
   die Strömung treibt ihn mit anderen Särgen an den Kai der alten Piratenfestung. Skelette werfen ihn auf den Sarghaufen, der Ertrunkene
   klettert nach vorn heraus und kämpft sich über Terrassen, Bastionen und Türme hinauf bis zu **Kapitän Kielholer** (zwei Säbel).
   Ab dem Auftauchen der Tentakel im Prolog spielt ein episches Shanty.
   Der Alte Galionsschnitzer erklärt die Lage.
2. **Glutwacht**: Die Festung in der Mitte der Welt ist der Knotenpunkt.
   Hier brennt das Säbelfeuer, hier stehen vier leere Throne, hier arbeiten Schmied, Händlerin, Laternenmagd und Schiffsmeister.
3. **Vier Könige** auf vier Inseln. Jeder hat zwei Gestalten. Besiegt hinterlässt er seine **Galionsfigur**, die auf seinen Thron in der Glutwacht gesetzt wird.
4. **Vier Seeungeheuer** in vier Seegebieten.
   Jedes verwandelt sich bei halber Kraft in ein Piratenschiff.
   Das versenkte Schiff brennt danach in Originalgröße im Ring um den See der Glutwacht.
5. **Crew**: In jedem Königsgebiet wartet jemand, der an Bord kommt (vier Crewmitglieder mit eigenem Lied und eigenem Geschütz).
6. **Der Strudel**: Sitzen alle vier Galionsfiguren auf den Thronen und sind alle vier Ungeheuer versenkt, öffnet sich im See der Glutwacht ein Strudel.
   Acht Krakenarme wiegen sich darum. Kommt das Schiff nahe, packen sie es und ziehen es hinab.
7. **Ende der Welt**: ein Meer in der Südost-Ecke der Karte, im Süden und Osten stürzt es als Wasserfall ins Nichts.
8. **Endkampf gegen Malakor** (siehe 5.4): Der Fliegende Holländer steigt aus der toten See, die Seeschlacht mit dem roten Kraken, der Holländer zerbricht,
   der gestohlene Mond taucht zum Grund und das Meer läuft über den Rand der Welt leer, am Meeresgrund Malakor zu Fuß vor dem gefesselten Mond,
   zuletzt Malakor im Mond – der Mondfresser.
9. **Die Letzte Flut** (Sieg-Sequenz, siehe 5.5): Die Ketten reißen, die Meeresspinne vom Anfang hängt den Mond zurück an den Himmel,
   das Meer kehrt zurück und trägt die Ertrunkenen heim.
10. **Nach dem Sieg**: Wo der Mond gefesselt lag, ragt der Mondfels aus dem Meer, darauf das Säbelfeuer „Ende der Welt“.
    Die Laternenmagd bietet die **neue Fahrt** an (Neues Spiel+).

**Der Mondraub (die Geschichte hinter allem).**
An seinem Spiegelbild zieht der Mond die Gezeiten.
Als Malakor ertrank, wollte er nicht hinüber: Er fischte das Spiegelbild des Mondes aus der See und kettete es in den Bauch seines Fliegenden Holländers.
Seitdem steht das Meer still – keine Ebbe, keine Flut.
Früher kam in jeder hundertsten Nacht die **Letzte Flut** und trug die Ertrunkenen hinüber; seit dem Mondraub kommt sie nie.
Darum spuckt die See ihre Toten immer wieder aus:
den Spieler, die Leute von Stillwasser, die nicht wissen, dass sie tot sind, die Kapitäne der Glutwacht, die am Säbelfeuer zurückkehren.
Davon erzählen der Galionsschnitzer, die Laternenmagd („Über die Letzte Flut“), Wirt Klaas in der Kneipe „Zur Letzten Flut“ („Die Flut kommt nie
– also schenkt er ewig“) und der Geisterkapitän.
Wer Malakor besiegt, gibt der See ihren Mond zurück.

---

## 3. Die Welt

### 3.1 Karte
- 1776 × 1328 Kacheln à 32 Pixel (56 832 × 42 496 Weltpixel) – zehnmal die Fläche der ersten Karte.
  **Strahlenförmig und ausgewogen**: die Glutwacht in der Mitte, der Galgenstrand gleich südlich davon,
  die vier Königsinseln in den vier Diagonalen (Frostgrotte im Nordwesten, Aschebucht im Nordosten, Rabenwacht im Südwesten, Fluchmangroven im Südosten),
  die vier Seegebiete weit draußen in den Himmelsrichtungen, dazwischen 64 große wilde Inseln.
  Das Ende der Welt liegt in der Südost-Ecke, die Prolog-Insel abseits in der Nordwest-Ecke.
- Jede Insel hat Höhenstufen – wie in A Link to the Past (8.11.):
  wenige große, klar umrissene Plateaus statt verstreuter Hügel (wilde Inseln höchstens zwei Stufen, Königsinseln drei), Strände flach.
  Jede Fläche ist vom Ufer aus über Treppen erreichbar; wo ein Aufgang fehlt, wird einer in die Felswand gehauen.
- Außerhalb der Festung sind Ebenenkanten **Erd- und Felswände** (nach Süden 96 px hoch, seitlich 22 px schmale Felswände mit Graskante,
  oben eine dünne Kante mit Lichtsaum): oben eine überhängende Graslippe mit Lichtkante und tiefem Unterschnitt, ein kurzer bewachsener Hang,
  darunter unregelmäßige Felsbrocken mit dunklen Fugen, Regenspuren, Moos (im Frost Eiszapfen, in der Aschebucht Glut in den Fugen), nach unten immer dunkler,
  am Fuß Geröll; die Wand wirft einen Schlagschatten auf die tiefere Ebene.
  So liest man jede Höhenstufe sofort als Kante (Nutzerwunsch 7.11.: der 3D-Effekt war zu schwach).
- **Treppen** (in der Natur Steinstufen in der Wand) gibt es nur dort, wo man wirklich hinauf oder hinunter will:
  Aufgänge ohne Ziel (zu leeren Plateaus) wurden entfernt, winzige Hochland-Inseln eingeebnet.
  In der Natur führen Wege im Gebietsstil über die Hänge (Schneepfad, Bohlen im Moor, Holz- und Steinstufen im Hang).
  Höhenunterschiede sind klar abgesetzt: helle Oberkanten, Schwellen und Stufennasen, Schlagschatten am Fuß der Hänge und Mauern.
- Herunterspringen geht genau eine Ebene tief.
- **Wasserfälle** sitzen an echten Hangkanten mit genug ebenem Land darüber:
  Ein Bach entspringt einem kleinen Quellteich mit Felsrand und Schilf, schlängelt sich zur Kante und stürzt erst dort als Kaskade mit Schaumstufen den Hang
  hinab; unten ein Becken mit Gischt.
- **Kollision**: Durch Büsche, Stauden, Farne und Schilf läuft man hindurch, über Kokons, sitzende Tote, Schädelhaufen und Knochensärge hinweg.
  Bäume halten nur ihren Stamm.

### 3.2 Inseln

| Insel (Schlüssel) | Gebiet | Stimmung | Siedlung / Laden | König |
|---|---|---|---|---|
| **Galgenstrand** (`kueste`) | Küste, fahl | Nebel, kalt, Friedhof | keine | – (Start) |
| **Glutwacht** (`hain`) | Festung | Glut, Basalt, Feuer | Händlerin Sabeth, Schmied Harrow | – (Hub) |
| **Aschebucht** (`asche`) | Glut | Asche, Lava, rotes Licht | Glutgrund – Schmiedin Ilka | Admiral Brandvogt |
| **Frostgrotte** (`frost`) | Frost | Schnee, Eis, Säulenbasalt | Reifstein – Pelzhändlerin Wendla | Königin Ysra Frostweh |
| **Hafen Rabenwacht** (`raben`) | Sturm | Fachwerk, Schiefer, Wind | Rabenwacht (Stadt) – Kartenhändler Orrin | Kapitän Rabensturm |
| **Fluchmangroven** (`mangroven`) | Tiefe | Moor, Kanäle, Pfahlbauten | Moorhain – Kräuterhexe Mabel | Morgrim Korallenhand |
| **Ende der Welt** (`ende`) | Ende | Gewitter, tote See | – | Malakor |
| **Wrackzwinger** (`prolog`) | Prolog | helles Dorf Stillwasser, Gezeitendamm, Galgeninsel, Spinneninsel mit schwarzem Abgrund | – | Riesige Meeresspinne |

Jede Siedlung hat Dorfbewohner, Hühner und Katzen, Rauch aus den Schornsteinen und einen Laden mit **begehbarem Innenraum**.
Die Häuser stehen ganz auf einer Ebene mit ebenem Vorplatz (keine Stützmauer läuft mehr durch ein Haus oder über den Markt) und haben plastische Walmdächer:
Vorder- und Rückseite geneigt, seitliche Walmflächen mit Licht- und Schattenseite, helle Grate,
Lichtsaum am First und der Schatten des Dachüberstands auf der Fassade. Gegner halten sich von Siedlungen fern.

**Wilde Inseln**: 64 große Eilande (mittel, groß und einige sehr große;
zu kleine gibt es nicht mehr), gleichmäßig zwischen Glutwacht, Königsinseln und Seegebieten verteilt, mit Namen wie „Reifholm“, „Glutzahn“, „Moderwerder“,
„Sturmklippe“ oder „Schädelriff“.
Ihr Biom richtet sich nach der nächsten Königsinsel bzw. dem nächsten Seegebiet.
Jede hat einen Anleger zur Kartenmitte, einen Landeplatz und ein Herzstück:
- **Piratenlager**: Zelte, Tafel, Kanonen, Fässer, Flagge, Truhe.
- **Ruine**: Marmorplatz, Säulenring, Bogen, Wächterstatue, Kerzen, Schwertgrab, Truhe.
- **Friedhof**: Galgen, Gräberreihen, Särge, Käfig, Fackeln, manchmal eine lebende Truhe.
- **Wrackstrand**: gestrandetes Schiff, Fracht, Anker, Netze, Ruderboot, Haiskelette, manchmal ein Mimic.
- **Wilder Hain**: dichter Wald, Leuchtblumen bzw. Kristalle, Seelenblume.
- **Schatzinsel**: zwei Truhen (Rumflasche, Seelenphiole oder Gezeitensplitter) mit starkem Wächter.

Je weiter draußen, desto höher die **Gefahrenstufe** (0–3): Gegner haben mehr Leben (+35 % je Stufe), mehr Schaden (+12 %) und geben mehr Perlen (+40 %).
Auf jeder vierten Insel brennt ein Säbelfeuer (Schnellreise).

**Schädelhorn, die PixelLab-Insel**: eine der wilden Inseln (Nr. 25, Gefahrenstufe 0, mit Säbelfeuer,
zwischen Galgenstrand und Glutwacht) ist mit Grafik aus PixelLab neu gebaut – ein Versuch, wie sich KI-Pixelkunst ins Spiel fügt.
Sie ist flach, ihr Boden besteht aus fertigen Kacheln (grauer, nasser Kiesstrand am Ufer, dunkles Moosgras, im Inneren Waldboden mit Wurzeln und Laub),
dazu Zypressen, tote Bäume, Palmen am Strandsaum, Farne, Dornbüsche mit roten Beeren, Findlinge, ein Wrackbug und ein Ruderboot am Strand,
Fässer und Kisten am Landeplatz und im Herzen ein überwucherter Ruinenbogen mit glimmender Feuerstelle, Truhe und Schädelpfählen mit roten Kopftüchern.

### 3.3 Glutwacht im Detail
Eine **kreisrunde Hafenfestung** nach dem Vorbild des Feuerband-Schreins, ganz im düsteren Piraten-Stil:
extrem hohe Ringmauern mit einer Zinnenbrüstung, die lückenlos dem Kreis folgt (jedes Segment im echten Winkel, Pfeiler an den Stößen, Türme darauf),
Fackeln und Bannern umschließen mehrere Ringterrassen, die übereinander liegen und durch Treppen verbunden sind.
In der Mitte ein See, über den sich eine **hohe, stützenlose Steinbrücke** in einem einzigen Bogen von West nach Ost spannt – 150 px über dem Strudel,
mit Brüstungen, Laternen, hängenden Ketten und Ranken, an beiden Enden Brückenköpfe mit Feuerschalen;
Schiffe fahren darunter durch, Strudel und Krakenarme liegen darunter.
Darum der Ring der brennenden Bossschiffe.
Am Nordkai kniet die Sündenstatue.
Darüber die Feuerterrasse mit Säbelfeuer, vier Thronen, Schmied und Händlerin, höher der Schrein mit Bergfried und Wachgängen auf den Mauern.
Im Süden schneidet der Seetor-Kanal durch die Ringmauer;
das **Seetor** steht in der Ebene der äußeren Mauerfront auf zwei Pfeilern im Wasser und reicht bis zur Mauerkrone,
ein Spitzbogen über die ganze Einfahrt mit hochgezogenem Fallgitter, Zinnen, Bannern und Fackeln.
Der Anleger liegt am Nordkai.
Auf dem Südostplatz liegt die **Werft**: Plankenkai, Helling mit Rumpf, Kran an der Kaikante (der Ausleger ragt übers Becken), Holzstapel, Taue, Fässer, Kisten,
Anker, Laternen, Flagge – und mittendrin, neben dem Rumpf auf der Helling, steht Schiffsmeister Brack.
Die Mauern bestehen aus Quadern, Ebenen sind hier echte Mauern mit Treppen.

**Leben im Hafenbecken**: Ab und zu blitzen tief unter dem Wasser die riesigen bernsteingelben Augen eines Kraken auf – erst nur ein Glimmen,
dann öffnen sich die Lider, die waagrechten Pupillen folgen dem Spieler, die Augen blinzeln und versinken wieder;
um sie ahnt man den dunklen Leib und die Arme, Blasen steigen auf.
Wer im Prolog die Riesige Meeresspinne verschont hat (also gegen sie verloren hat), findet sie hier wieder:
Sie hängt kopfüber unter der hohen Brücke und krabbelt friedlich über dem Wasser hin und her, hält inne, kehrt um; man hört das leise Klicken ihrer Beine.
Angreifen kann man sie nicht.

### 3.4 Seegebiete
| Gebiet | Element | Seeungeheuer → Schiff |
|---|---|---|
| Glutsee | Feuer | Tiamat, Mutter der Glut → Die Glutkrone |
| Eismeer | Frost | Krallgard, der Eishummer → Die Frostwitwe |
| Sturmsee | Sturm | Sturmzunge, die Seeschlange → Die Rabenbraut |
| Tiefengrund | Tiefe | Der Abgrundangler → Die Tiefenlaterne |

Die Seegebiete liegen weit draußen: Eismeer im Norden, Glutsee im Osten, Sturmsee im Westen, Tiefengrund im Süden (Radius 72 Kacheln,
das Kampfrevier des Seebosses 40).
Jedes hat eigene Stimmung, eigenes Licht und eigene Requisiten: Lavaspitzen und brennende Wracks, Eisberge, Felsnadeln, Korallen und Tang.
Auf hoher See springen Fische, Wale tauchen auf, 19 Geisterschiffe patrouillieren, 60 Knochenhaie rammen den Rumpf.

**Seeungeheuer** (über 400, je Seegebiet andere Arten):
Sie lauern als Schatten unter der Oberfläche, tauchen auf, wenn ein Schiff nahe kommt, und greifen nach ihrer Art an.

| Ungeheuer | Angriff | Häufig im |
|---|---|---|
| Seeschlange | taucht in Buckeln, rammt den Bug | überall, Eismeer |
| Muräne (zu dritt) | schnelle Bisse | überall, Tiefengrund |
| Riesenkalmar | acht Fangarme, angesagte Tentakelschläge | Sturmsee, Tiefengrund |
| Geisterqualle (im Schwarm) | leuchtet, sticht bei Berührung | Eismeer, Tiefengrund |
| Glutrochen | gleitet, spuckt Feuerbälle | Glutsee |
| Kanonen-Angler | Lockleuchte, Kanonenkugeln | Tiefengrund |
| Skelett-Kraken | vier Tentakelschläge | Tiefengrund, Eismeer |
| Panzerkröte | Salven aus drei Kugeln | Glutsee |
| Sturm-Wyvern | kreist, Sturzflug aufs Deck | Sturmsee |
| Riesenhai | rammt | überall, Sturmsee |

Ungeheuer zeigen eine Lebensleiste, sobald sie verwundet sind; die Crew zielt mit ihren Geschützen auch auf sie.

---

## 4. Figuren

- **Spieler**: der Ertrunkene oder die Ertrunkene.
  Im Editor Geschlecht (Frau/Mann), Statur, Hautton, Haare, Bart (nur Männer), Kopfbedeckung, Mantel, Augenklappe;
  der Knopf „Zufall“ würfelt Aussehen und einen Namen (Vorname nach Geschlecht, zusammengesetzter Nachname wie „Brida Rosthaken“).
  Herkunft und Geschenk zu Beginn.
- **Glutwacht**: Laternenmagd (Stufenaufstieg, Neues Spiel+), Schmied Harrow (Waffen härten und kaufen), Händlerin Sabeth (Waren),
  Schiffsmeister Brack (Ausbauten), Crew an der Tafel.
- **Start (Galgenfeste)**: Alter Galionsschnitzer im Sarghof; nach dem Boss gibt Kielholers Geist das Flaschenschiff, erst dann legt man am Steg ab.
- **Crew** (je mit Lied und Geschütz):

| Crew | Element | Lied | Geschütz |
|---|---|---|---|
| Kanonierin Asra | Glut | „Glutwind“ | Mörser |
| Navigatorin Lene | Frost | „Eisige Leine“ | Kettenkugeln |
| Bootsmann Kalo | Sturm | „Rabensturm“ | Flammenwerfer |
| Zimmermann Ode | Tiefe | „Tiefer Grund“ | Kraken-Begleiter (acht grüne Tentakel um das Ziel) |

Die Geschütze werden nach Anzahl der Crew freigeschaltet (1 Crew Mörser, 2 Kettenkugeln, 3 Flammenwerfer, 4 Kraken).

- **Händler und Dorfbewohner**: Schmiedin Ilka, Pelzhändlerin Wendla, Kartenhändler Orrin, Kräuterhexe Mabel, Dorfbewohner A–H mit eigenen Dialogen je Insel.

---

## 5. Gegner und Bosse

### 5.1 Gegner
Alle Gegner haben dieselbe Grafikqualität und dieselben Animationen wie Spieler und NPCs (Stehen, Gehen, Angriff, Treffer, Tod, teils Schießen).
Menschenähnliche Gegner zeichnet der Figuren-Maler, Tiere und Monster das 3D-Kreaturen-Rig.

| Gegner | Art |
|---|---|
| Ertrunkener Matrose, Ankerträger, Musketen-Gerippe, Aschegänger | Skelette |
| Tangertrunkener, Frostertrunkener, Sturmmatrose | Ertrunkene |
| Strandkrabbe, Krabbenkrieger, Muschelkriecher | Strand |
| Lebendiger Schatzrechner, Schatz-Mimic, Mimic-Kapitäns wahre Gestalt | Mimics (Truhen) |
| Skelett-Kraken, Kanonen-Angel-Fisch-Dämon, Kanonen-Fresser-Dämon | Monster |
| Küsten-Wyvern, Schild-Kröten-Festungs-Wurm | große Wesen |
| Sturm-Wind-Harpye-Konstrukt, Uhrwerk-Glocken-Matrosen-Konstrukt | Konstrukte |
| Ork-Schlachter-Kapitän, Tiefen-Abgrund-Pirat, Voodoo-Mutanten-Kapitän | Elitekapitäne |
| Haie, Geisterschiffe (Fleisch-Geist-Schiff, Geister-Galeere-Chimäre), See-Kraken | auf See |

Gegner können fernkämpfen, Flächenangriffe machen, anstürmen, brennen oder einfrieren. Elite-Varianten sind stärker. Gegner meiden Bossräume und Siedlungen.

### 5.1b Die Riesige Meeresspinne (Prolog)
Der erste Boss auf der Spinneninsel des Prologs: eine gewaltige (gut 30 % größer als zuerst), rostig gebänderte Meeresspinne mit borstig behaarten Beinen,
Stacheln und Tang, einem aufgeblähten Hinterleib voller dunkler Adern, nässender und geplatzter Eiterbeulen, Pilzbefall,
sich hineinbohrender Würmer und einem Eiersack, offenen Wunden am Kopfbruststück,
einer Traube aus fünfzehn leuchtenden und einem milchig-blinden Auge und Geifer, der von den Klauen tropft (3D-Rig).
Sie ist über und über mit Miesmuscheln und Seepocken bewachsen, Tangsträhnen hängen von Leib und Beinen, Moospolster sitzen auf dem Rücken,
und zwei ihrer acht Beine sind Holzbeine – Pflöcke aus Schiffsplanken mit Eisenringen und einem eisernen Schuh.
Sie lauert in der Klippenwand (eigene Kletterbilder:
Rücken zur Kamera, Kopf oben bzw. kopfüber), krabbelt herauf, wenn man sich dem Wasserfall nähert („Eingesponnen“ statt einer Kälte-Anzeige),
schleudert **Netze**: Sie bäumt sich auf und speit drei Netzklumpen im hohen Bogen – einen auf den Spieler, zwei daneben –,
ein Faden reicht noch zurück zu ihrem Maul, im Flug entfalten sie sich drehend zu runden Netzen, ihr Schatten zeigt, wo sie aufschlagen.
Ein Volltreffer spinnt den Spieler ein (festgehalten, Angreifen oder Ausweichen reißt die Fäden), sonst bleibt das Netz einige Sekunden am Boden kleben,
verlangsamt jeden, der hindurchgeht, und zerreißt, wenn man hindurchrollt.
Dazu lässt sie Säure einschlagen. Nicht schwer und nicht zwingend: Sieg und Niederlage führen beide zum Sarg am Wasserfall (siehe Prolog).

### 5.2 Die vier Könige (je zwei Gestalten)
| König | Insel | Zweite Gestalt | Leben |
|---|---|---|---|
| Admiral Brandvogt, der Glutkönig | Aschebucht | Dämonen-Kapitän-Mantikor (Rig) | 1300 |
| Königin Ysra Frostweh | Frostgrotte | Abgrund-Gorgonen-Königin (Schlangenleib und -haar) | 1250 |
| Kapitän Rabensturm, der Sturmkönig | Rabenwacht | Uhrwerk-Sturm-Monster (Uhrwerkflügel) | 1200 |
| Morgrim Korallenhand, König der Tiefe | Fluchmangroven | Kraken-Basilisk-Chimäre (Rig) | 1450 |

Der Kampf beginnt hinter einem goldgelben **Nebeltor**.
Angriffe mit Bodenmarkierungen: Kombo, Schwung, Sturmangriff, Einschlag, Atemkegel, Salve, Regen, Nova, Böe, Stachelreihe, Wirbel.
Jeder König lässt 4000 Perlen und seine Galionsfigur fallen.

### 5.3 Die vier Seeungeheuer
Phase 1: das Ungeheuer (Seitenansicht, sehr groß).
Bei 50 % Phase 2: ein eigenes Piratenschiff mit eigenem Entwurf.
Einschläge (`Slam`) mit Vorwarnung. Wer das Gebiet verlässt, setzt den Kampf zurück.
Belohnung: 5000 Perlen, das brennende Wrack in der Glutwacht.

### 5.4 Endkampf: Malakor, der Ertrunkene König (neu 9.11.)
1. **Die tote See**: Am Ende der Welt ist das Meer spiegelglatt, kein Wind, und im Wasser fehlt das Spiegelbild des Mondes („… kein Wind. Keine Welle.
   Und kein Mond im Wasser …“, „… die See atmet nicht …“).
   Dann grünes Licht unter dem Schiff: „Unter dir bewegt sich etwas Großes …“
2. **Aufstieg** (11 s): Ein Strudel aus Gischt dreht sich um ein grünes Leuchten in der Tiefe, Seelenlichter steigen im Ring auf, Blitze.
   Zuerst durchstoßen die Mastspitzen und zerfetzten Segel die Oberfläche, Wasser stürzt von den Segeln;
   dann bricht der Rumpf mit einer Reihe von Fontänen hervor, springt über die Wasserlinie und kracht zurück.
   Zwei Wellenringe laufen über das Meer und werfen das eigene Schiff zurück.
   Wasser läuft aus den Pforten, die grünen Pforten entzünden sich eine nach der anderen von Heck bis Bug, die Segellöcher glühen,
   und Malakor tritt in grünem Feuer aufs Achterdeck: **„Der Fliegende Holländer – Malakor, der Ertrunkene König“**.
3. **Seeschlacht**: Der Holländer (PixelLab-Grafik, Seitenansicht, schwarzer Rumpf mit grün glühenden Pforten und zerfetzten,
   grün leuchtenden Segeln) schwimmt auf dem Wasser – Wasserlinie, Gischtsaum, Bugwelle, Spiegelung, sachtes Schaukeln.
   XXL-Feuer aus dem Galion, Breitseiten aus allen zehn Pforten, Donnermörser mit Blitz.
   Unter 60 % taucht der **rote Kraken** auf; solange er lebt, treffen Schüsse nur ihn.
   Besiegt versinkt er in einem Strudel aus Blasen.
4. **Der Holländer zerbricht – das Meer läuft leer** (15 s): Grünes Feuer bricht aus dem Rumpf, silbernes Licht dringt durch die Planken, dann birst der Rumpf:
   der gestohlene Mond fliegt in einem Lichtbogen heraus und taucht zum Grund, Malakor springt ihm nach, der Holländer sinkt mit Schlagseite.
   **„Der Bann bricht – das Meer stürzt über den Rand der Welt.“**
   Die Wasserkante weicht sichtbar über den Meeresgrund zurück, dahinter nasser, glänzender Sand, Pfützen, Haiskelette, Wracks und Korallen tauchen auf,
   Fische zappeln im Schlick, Strömungsschlieren ziehen zum Rand, der Weltrand donnert.
   Die Strömung reißt das eigene Schiff mit, bis es aufläuft; man springt in den Schlick.
5. **Meeresgrund**: In der Mitte schwebt der **Spiegelmond**, an vier riesigen Ankern mit Ketten gefesselt, ein Lichtschein steigt von ihm in den Himmel.
   Darunter kniet Malakor betend.
   **Malakor zu Fuß** (2400 Leben, „Der den Mond stahl“): vier Schwerter und Tentakelbart; Viererkombo, Wirbel, Peitsche, Sprung, Geysire.
6. **Malakor flieht in den Mond – der Mondfresser** (2800 Leben): Bei 0 Leben schwebt er zum Mond hinauf und verschmilzt mit ihm.
   Der Mond verdunkelt sich blutrot, Malakors Schatten mit glühenden Augen steht darin, acht Knochenarme brechen aus dem Schlick.
   Stacheln, Feger, Knochensplitter rundum; beim Sprung steigt der Mond hoch auf und stürzt herab.
7. **Sieg**: Der Mondfresser bleibt nicht liegen – die Sieg-Sequenz beginnt.

### 5.5 Die Letzte Flut (Sieg-Sequenz, ca. 65 s)
1. **Zerfall**: Die Knochenarme zerbröckeln und versinken im Schlick, Malakor stürzt aus dem Mond, kniet und zerfließt zu schwarzem Wasser:
   „Ohne den Mond … holt mich die Flut …“
2. **Die Ketten reißen**, eine nach der anderen, mit Funken; zuletzt blendet der Mond silbern auf: „Der Spiegelmond ist frei“.
3. **Die Spinne vom Wrackzwinger**: „… Schritte.
   Viele Beine. Ganz nah …“ – die Riesige Meeresspinne aus dem Prolog krabbelt heran (wer sie verschont hat, sieht sie selbst;
   wer sie erschlagen hat, ihren bleichen Geist: „Sie trägt dir nichts nach“).
   Sie schießt Fäden in den Himmel, spinnt ein Netz um den Mond und klettert an ihrem Faden hinauf, den Mond im Netz unter sich;
   Tautropfen fliegen als Sterne davon. „Der Mond kehrt zurück – an seinem Spiegelbild zieht er die Gezeiten.“
4. **Die Flut**: Die Wasserfälle am Rand der Welt laufen rückwärts, die Wasserkante rollt vom Rand über den Meeresgrund zurück, Quellen springen auf,
   Wracks versinken, Seelenlichter steigen überall auf.
5. **Die Ertrunkenen ziehen heim**: Im steigenden Wasser stehen Wirt Klaas („Auf die Letzte Flut, Fremder!
   Die Runde geht auf mich.“), Leute aus Stillwasser, der Geisterkapitän („Mein Schiff … ich sehe es wieder.“) und die vier Geisterkönige („Endlich … ist es
   still.“), nicken und lösen sich in Licht auf.
6. **Das Wasser trägt dich**, das eigene Schiff steigt unter dir aus der Tiefe und nimmt dich an Bord; **Morgengrauen** über dem Ende der Welt:
   „Die Letzte Flut – die Ertrunkenen sind heimgekehrt“.
7. **Epilog** über dem Schwarz: „In dieser Nacht kam die Flut, auf die Stillwasser hundert Jahre gewartet hatte.“ – „Sie trug die Ertrunkenen hinüber:
   Klaas und seine Zecher, die Könige der See, den Kapitän ohne Schiff.
   In der Kneipe »Zur Letzten Flut« stehen die Krüge leer – diesmal mit Grund.“ – „Nur einer blieb zurück.
   Die See hatte noch nicht genug von dir.“
   Danach liegt das Schiff vor dem **Mondfels**, auf dem das Säbelfeuer „Ende der Welt“ brennt; das Meer am Ende der Welt atmet wieder, silbern unter dem Mond.
---

## 6. Spielsysteme

### 6.1 Charaktererstellung
**Herkunft** (Startwaffe, Nebenhand, Werte):

| Herkunft | Beschreibung | Waffe | Nebenhand |
|---|---|---|---|
| Deckmatrose | ausgewogen, empfohlen | Entermesser | Pistole |
| Kanonier | langsam, harte Treffer | Ankerhammer | – |
| Duellant | Parieren und Gegenschläge | Rapier | – |
| Schmuggler | schnell, mehr Perlen | Dolch | Pistole |
| Sumpfkind | Gezeitenzauber, wenig Leben | Muschelfetisch | Gezeitenstoß |
| Treibgut | Stufe 1, nur Lumpen und Knüppel – für Profis | Morscher Knüppel | – |

**Geschenk**: zusätzliche Rumflasche, Glücksdublone (mehr Perlen), Alte Seekarte (Karte aufgedeckt), Pulverbomben, Schwarze Perle oder nichts.

### 6.2 Werte und Stufen
Fünf Werte: **Vitalität** (Leben), **Ausdauer**, **Kraft** (Hammer, Säbel, Knüppel), **Geschick** (Rapier, Dolch, Pistole), **Tiefenglaube** (Geist und Zauber).
Stufen kauft man bei der Laternenmagd mit Perlen (Kosten steigen um 10 % je Stufe).

### 6.3 Kampf
- **Ausdauer** in vier Segmenten. Leichter und schwerer Hieb mit Kombos, Rolle mit Unverwundbarkeit, Parieren mit Gegenschlag, Zielerfassung.
- **Nebenhand**: Steinschlosspistole (Bleikugeln) oder Gezeitenstoß.
- **Zauber**: Kettenblitz (22 Geist), Feuerball (18 Geist, aus dem Folio der Glut).
- **Gürtel**: Bomben und weitere Verbrauchsgüter. **Rum** heilt Leben, **Seelenphiolen** füllen Geist. Beides füllt sich an jedem Feuer auf.

**Waffen**
| Waffe | Schaden | Wert | Tempo | Preis |
|---|---|---|---|---|
| Entermesser | 17 | Kraft | 1,0 | Start |
| Ankerhammer | 30 | Kraft | 0,66 | 2400 |
| Rapier | 13 | Geschick | 1,3 (Parieren ×1,6) | 1800 |
| Dolch | 11 | Geschick | 1,45 | 900 |
| Muschelfetisch | 9 | Tiefenglaube | 1,1 | 1500 |
| Morscher Knüppel | 10 | Kraft | 0,95 | Start |

Der Schmied härtet Waffen mit **Gezeitensplittern** (aus Seelenblumen).

**Kampfgefühl** (Runde 13): Jeder Treffer hat Gewicht – ein kurzer **Trefferstopp** (leicht 45 ms, schwer 85 ms),
ein **gerichteter Kamerastoß** in Hiebrichtung, **Rückstoß** (die Gegner gleiten aus),
Blutspritzer bzw. Knochenstaub am Boden und **Stofflichkeit** (Knochen splittern, Panzer und Stein sprühen Funken, Geister zerfließen).
**Paraden** werfen Funken, frieren das Bild für einen Augenblick ein (Aufprallbild) und gehen in eine kurze **Zeitlupe** über;
ein Treffer im ersten Augenblick der Rolle ist ein **perfektes Ausweichen** (Zeitlupe, Nachbilder, Ausdauer zurück).
Bosse haben eine **Haltung**, die sich mit Treffern füllt – voll, taumeln sie und der **Gegenstoß** wird zur **Hinrichtung** (Kamera nah heran, Zeitlupe).
Eingaben werden kurz **gepuffert**, der Nachschwung eines Hiebs lässt sich mit einer Rolle abbrechen, die Figur läuft mit kurzem **Schwung** an.
Gegner kündigen Hiebe mit einem **Ausholglanz** an und werden mit sinkendem Leben sichtbar verwundet.
Fässer und Kisten zerbrechen unter Hieben.
Bossauftritte und -tode haben Kinobalken, Kamerazoom und einen musikalischen Stinger;
in der zweiten Phase verwandelt sich die Arena mit dem Element des Bosses (Hitze und Asche, Schneesturm, Gewitter, Regen).
Wenig Leben färbt die Welt grau und lässt den Bildrand im Herzschlag rot pochen; die Laterne der Figur wird mit sinkendem Leben kleiner und rötlicher.

- **Sturzangriff** (15.11.): Wer beim Herabspringen von einer Kante angreift, stürzt mit der Klinge voran hinab –
  schwerer Schlag rundum mit Druckwelle; Gegner, die einen noch nicht bemerkt haben, nehmen doppelten Schaden („Hinterhalt!“).
- **Tode nach Schadensart** (15.11.): Feuer verkohlt (Stichflamme, Glut steigt auf), Frost und Blitz lassen Menschen
  gefroren zerspringen, Wucht (Sturzangriff, schwerer Hammer) zerschmettert mit Staub; sonst wie bisher.

### 6.4 Säbelfeuer, Tod und Perlen
- **Säbelfeuer** sind die Leuchtfeuer der Welt (11 Stück, zwei je Königsinsel).
  Entzünden, rasten (heilt, füllt Rum und Phiolen auf, belebt Gegner wieder), zwischen entzündeten Feuern reisen. Automatisches Speichern beim Rasten.
- **Tod** („DU BIST ERTRUNKEN“): Alle Perlen bleiben als **Perlenfleck** an der letzten sicheren Stelle zurück.
  Zurückholen geht nur, wenn man dort ankommt, ohne vorher noch einmal zu sterben.
- **Perlen** sind die einzige Währung: für Stufen, Waffen, Waren und Schiffsausbauten.
- **Versalzung** (15.11.): Jeder Tod lagert Salz in den Adern ein – je −5 % Leben, höchstens −25 %.
  Die Lebensleiste zeigt den verlorenen Teil als Salzkruste. Erst der Sieg über einen König oder ein Seeungeheuer spült das Salz fort.
- **Wiedergänger** (15.11.): Stirbt man, bevor man seinen Perlenfleck zurückgeholt hat, geht der alte Fleck nicht verloren –
  der alte Leichnam steht dort als eigenes, fahles Ebenbild wieder auf und hält dessen Perlen. Wer ihn erschlägt, bekommt sie zurück.
- **Die Stimme im Wasser** (15.11.): Nach jeder Rast flüstert das eigene Spiegelbild einen Gedanken – es kennt Tode, Salz,
  die Könige, die Weberin (verschont oder erschlagen), Blut an der Klinge und Neue Fahrten.

### 6.5 Gegenstände
| Gegenstand | Herkunft | Wirkung |
|---|---|---|
| Rumflasche / Glutrum | Truhe / Glutgrund | eine Rumflasche mehr |
| Seelenphiole | Händler | eine Phiole mehr |
| Bleikugeln, Pulverbomben | Händler | Munition |
| Seelenblume, Gezeitensplitter | Welt | Material für den Schmied |
| Folio der Glut | Welt | Zauber Feuerball |
| Sturmglas | Welt | +20 Geist |
| Ring der Ertrunkenen | Welt | 12 % weniger Schaden |
| Mantel des Lotsen | Welt | schnellere Ausdauer |
| Muschelhorn | Rabenwacht | +20 Ausdauer |
| Treibholz-Amulett | Rabenwacht | +15 % Perlen |
| Ascheherz | Glutgrund | +10 % Waffenschaden |
| Frostmantel | Reifstein | +30 Leben |
| Eisglas | Reifstein | +15 Geist, +10 % Zauberkraft |
| Sturmkompass | Rabenwacht | Schiff eine Stufe schneller |
| Rabenfeder | Rabenwacht | Ausdauer 20 % schneller |
| Moortinktur | Moorhain | 8 % weniger Schaden |
| Voodoopuppe | Moorhain | +10 Geist, +10 % Zauberkraft |
| Galionsfiguren (4) | Könige | auf die Throne setzen |

Gegenstände am Boden schweben mit einem Schimmer in ihrer Seltenheitsfarbe. Mit Alt erscheinen alle Namen.

**Überlieferung** (15.11.): Jede Waffe und jeder Gegenstand trägt zwei Zeilen Geschichte (`lore` in `data.rs`).
Sie stehen in den Läden unter der Wirkung und erscheinen nach dem Fund als leiser Gedanke.

**Die vier Eide** (15.11.): Setzt man eine Galionsfigur zum ersten Mal auf ihren Thron, erinnert sie sich an den Handel ihres Königs:
Brandvogt gab seine Flotte, Ysra Frostweh ihr Herz, Rabensturm seinen Namen, Morgrim seine Hand – jeweils um nicht zu ertrinken.
Bei der vierten Figur die Frage nach der Stimme, die die Handel anbot: einer, der selbst nicht hinüber wollte (Malakor).

**Die Laternenmagd** (15.11.): Im Thema „Über dich“ verrät sie mit jedem eingesetzten Thron mehr – sie ist Malakors ertrunkene Tochter.
Als die Letzte Flut sie holen wollte, fischte er das Spiegelbild des Mondes aus dem Wasser: kein Mond, keine Flut, kein Abschied.

**Die Weberin** (15.11.): Der Geisterkapitän erzählt („Über die Spinne“), dass die Meeresspinne des Prologs die Fährfrau der Letzten Flut war:
Sie wickelt die Toten ein, damit die Flut sie hinüberträgt, und legt sie in Särge, seit die Flut ausbleibt.

**Welt nach jedem König** (15.11.): Ist der König einer Insel besiegt, klart ihr Himmel auf – weniger Regen, Schnee und Asche,
dünnerer Nebel, mehr Licht.

**Logbuch des Geisterkapitäns** (15.11.): acht Seiten auf acht wilden Inseln (jede achte, ab Nr. 3). Der Kapitän war Malakors Maat:
Tochter, Krankheit, Tod, der Sprung mit dem Netz nach dem Mond, die Handel mit den Königen – und das Flaschenschiff, das er mitnahm.

### 6.6 Seefahrt
- **Das Flaschenschiff**: Der besiegte Kapitän Kielholer zerfällt zu seinem Geist (durchscheinend, schwebend, mit Geisterlaterne).
  Er übergibt sein Schiff, das er beim Untergang in eine Flasche gebannt hat, und löst sich danach in Nebel auf.
  Beim ersten Ablegen wirft man die Flasche vom Steg ins Meer:
  Sie fliegt im Bogen, das Glas zerspringt in einem Lichtblitz mit Scherben und Gischt, das Wasser brodelt, und das Schiff steigt zum ersten Mal vom Grund auf.
- **Rufe dein Schiff**: Danach ruht das Schiff in der Tiefe und kommt an jedem Steg, wenn man es ruft – als Schauspiel:
  Das Wasser rumpelt und beginnt zu kreisen, ein dunkler Schatten wächst, grünes Licht glimmt aus der Tiefe, Wellenringe laufen aus.
  Dann schießt eine Fontäne hoch, die Masten durchstoßen die Oberfläche, das Schiff springt über die Wasserlinie,
  krängt und kracht zurück ins Meer (Gischt rundum, drei Wellenringe, Gischtnebel, ganze Wasserfälle stürzen von Deck), schaukelt aus, und man geht an Bord.
  Beim Anlegen (E) ächzt es, legt sich zur Seite, ein Sog mit Licht aus der Tiefe zieht es hinab,
  und zuletzt schießt über den verschwindenden Mastspitzen eine Fontäne auf.
- **Das Schiff**: eine schwarze Galeone – schwarzer Lack mit Goldleisten und ochsenblutrotem Band, geflickte, zerfetzte schwarze Segel, rote Wimpel,
  Totenkopfflagge, Heckgalerie mit leuchtenden Fenstern, Hecklaternen, Wanten mit Webeleinen, Anker, ein geflügelter Totenengel als Galion.
- **Steuerung**: links/rechts wenden, hoch/runter Segelstufen (je Stufe 74 px/s).
  J/L feuern Breitseiten nach Backbord bzw. Steuerbord, C setzt das Crew-Geschütz ein, F stimmt das Shanty der Crew an (das Schiff wird schneller).
- **Seekarte** (M): gezeichnet wie auf vergilbtem Papier, deckt sich beim Erkunden auf (Felder à 16 × 16 Kacheln).
  Drei Zoomstufen (Ganze Welt, Umgebung, Nah), schieben mit den Richtungstasten.
  Namen der wilden Inseln erscheinen, sobald man dort war.
- **Ausbauten** beim Schiffsmeister, je bis Stufe 20:
  Tempo (bis 10 je +6 % Fahrt, darüber je +3 %), Verteidigung (bis 10 je +24 Rumpf und −4 % Schaden, darüber je +16 und −2 %), Angriff (bis 10 je +12 % Schaden,
  darüber je +8 %, mehr Kugeln je Breitseite).
  Kosten bis 10 wie früher (×1,45 je Stufe), darüber ×1,16 je Stufe.
  Die Stufen sind am Schiff sichtbar: mehr und größere Segel, Leesegel, Bramsegel, Besantoppsegel, weitere Klüver, auf 20 geisterhaft schimmernde Säume;
  Eisenbänder, Panzerplatten bis zur Wasserlinie, Goldkanten, Rammsporn, Eisenkappe am Bug, Dornen auf der Reling, gepanzertes Heck, Ketten,
  auf 20 leuchtende Runen; mehr Stückpforten, zweite Batterie, Drehbassen, Mörser, Jagd- und Heckgeschütze, Karronaden, zweiter Mörser, goldbeschlagene Rohre.
- Kapitän und Crew stehen an Deck und drehen sich mit dem Kurs.

### 6.6b Feindschaft und die Sündenstatue
Alle Figuren lassen sich angreifen, sind aber friedlich.
Wer in einer Siedlung (Glutgrund, Reifstein, Rabenwacht, Moorhain – und auch in der Glutwacht) eine Figur schlägt, bringt den ganzen Ort gegen sich auf:
Die Dorfbewohner greifen als bewaffneter Mob mit Knüppeln, Mistgabeln und Messern an, Händler, Schmied,
Schiffsmeister und Laternenmagd verweigern Gespräch und Handel („Mörder! Mit dir rede ich nicht.“), in der Glutwacht stehen Wachen bei ihnen.
Die Feindschaft bleibt gespeichert, der Mob kehrt nach jeder Rast zurück.
Außerhalb der Siedlungen zuckt eine geschlagene Figur nur zusammen.
Am Nordkai der Glutwacht kniet die **Sündenstatue** – ein riesiger Büßer in Ketten mit glühenden Augen und einer Opferschale voller Glut.
Dort kauft man für 1 500 Perlen (× 1,5 je Neues-Spiel+-Fahrt) den Frieden mit einem Ort: Der Mob verschwindet, alle kehren an ihre Plätze zurück.

### 6.7 Fortschritt, Neues Spiel+, Cheats
- **Fortschritt** (Taste I): Könige, Seeungeheuer, Crew, Strudel, Endkampf, aktuelle Fahrt.
- **Neues Spiel+**: Könige, Seeungeheuer, Throne und Endkampf werden zurückgesetzt.
  Stufe, Ausrüstung, Schiff, Crew, Feuer und Schätze bleiben.
  Gegner-Leben × (1 + 0,5 · Fahrt), Schaden × (1 + 0,3 · Fahrt), Bossperlen +25 % je Fahrt.
- **Pause-Menü**: Cheat „Unendlich Perlen“ (umschaltbar, der alte Stand bleibt erhalten).
  **Debug-Menü**: Trophäen der Könige und Seeungeheuer, ganze Crew, alle Säbelfeuer.

---

## 7. Grafik

Die vollständige Analyse mit allen Formeln, Farbwerten, Shadern und einer Schritt-für-Schritt-Anleitung zum Nachbau steht in
[`GRAFIK_ANLEITUNG.md`](GRAFIK_ANLEITUNG.md).

### 7.1 Vorgaben
- **HD-Pixelart** mit dem Detailgrad der Beispielbilder: Blütenbäume mit Glyzinien, Basaltklippen, türkises Wasser, Fachwerkhäuser, eine Rotnebel-Zone.
- **PixelLab-Stil überall** (Nutzerwunsch 7.11.): was nicht aus PixelLab stammt, wird nachgebildet – alle Sprites mit gestuften Tönen,
  geglätteten Pixelinseln und einem Umriss in einer Farbe, die Bodentexturen mit ruhigem Grund und kleiner Tonleiter wie die PixelLab-Kacheln.
- **Natürliche Vegetation**: Pflanzen wachsen dort, wo sie auch auf der Erde wüchsen – keine bunten Fantasiebäume und keine wahllos verstreute Deko.
- **Düster und abwechslungsreich** (Nutzerwunsch 7.11.):
  gedämpftes Nachtgrün, verdorrte und vereinzelt blutrote Kronen, knochenbleiche und bereifte Totbäume, Trauerweiden an stillen Ufern,
  Leuchtpilze als kalte Lichtinseln im Wald, Blut- und Geisterblumen; Blumen der Boden-Deko in knochenweiß, ocker, violett, geisterblau und blutrot.
- **Dark Fantasy**: gedämpftes Licht, Lichtinseln, Nebel, eigene Stimmung je Zone.
- **3D-Wirkung** an Hängen, Abgründen und Küsten (Normalen- und Höhenpuffer).
- Kürzere Bildseite zeigt 540 Weltpixel. FullHD-Modus verdoppelt die interne Auflösung.
- Alle Gegner in derselben Qualität und mit denselben Animationen wie Spieler und NPCs.
- Ausführliche Grafik-Spezifikation: https://claude.ai/artifact/V4yVVaGGr1YaLyLo4UUA19

### 7.2 Stil: HD-2D (wie Final Fantasy Resonance)
- **Diorama-Kippung**: Das Endbild ist leicht gekippt. Unten ist die Welt näher und größer, oben ferner.
- **Tilt-Shift-Tiefenschärfe** um den Fuß des Spielers, Bokeh-Staub.
- **Licht**: 3D-Punktlichter mit Höhe, Schlagschatten der acht nächsten Lichter, Sonnenschatten, Randlicht, Lichtstrahlen je Zone,
  Umgebungsverdeckung aus dem Höhenpuffer, Bloom, Farbkorrektur, Farbsaum.
- **Wasser** (Fotolook): Fresnel-Himmelsspiegelung, Wellenkämme, Sonnen- bzw. Mondglanz als wandernder Lichtpfad mit funkelnden Glitzerpunkten (statt flächig
  weißer See bei Gegenlicht), pixelgenauer Uferschaum, großflächige Tiefen und Strömungsbänder auf hoher See, Spiegelbilder von Schiffen und Figuren.
- **Wolkenschatten** ziehen langsam über Land und See.
- **Nebel** in Bänken, Funken, Glühwürmchen, Asche, Schnee, Regen und Blitze je Gebiet.
- **Effekte aus PixelFX** (<https://github.com/patch-gg/pixelfx>, MIT):
  Säbelhiebe in Stahl, Doppelhieb in Messing, Stöße, Klauenhiebe, Trefferfunken, kritische Treffer, Paraden, dumpfe Treffer mit Staub, Landungen, Bodenschläge,
  Mündungsfeuer, Kugeleinschläge, Explosionen, Flammensäulen, Feuerringe, Frostnovas, Eissplitter, Blitzschläge, Blitztreffer, Erdstacheln, Säure, Platschen,
  Geysire, Heilung, aufsteigende Seelen in der Gestalt der Figur, zersplitternde Skelette, die Wiedergeburt am Säbelfeuer, Aufsammeln,
  Beutestrahlen über Fundstücken, Fackel- und Feuerschalenflammen, brennende Wracks und die Geisterflamme der Säbelfeuer.
  Sie ersetzen die früheren eigenen Hiebbögen, Druckringe und Flammenbilder, werfen Licht und werden von Figuren und Mauern davor verdeckt.
- Option „Sparsam“ lässt nur die Kippung an (für schwache Geräte).

### 7.3 Prozedurale Kunst (alles aus Code)
Jedes Bild ist eine **Leinwand mit vier Kanälen**: Farbe, Normale, Höhe über Grund und Leuchten/Glanz.
So kann der Renderer jedes Pixel beleuchten und Schatten werfen lassen.

- **Figuren-Maler** (`chars.rs`): Figuren 64 × 72 Pixel, drei Richtungen (vorn, Seite gespiegelt, hinten), alle Animationen.
  Über 40 Vorlagen: Gegner, NPCs, Crew, Dorfbewohner, Könige, Malakor (vier Arme, Tentakelbart, Korallenkrone).
  Bausteine wie Hüte, Mäntel, Bärte, Flügel, Schlangenhaar, Uhrwerk, Leuchtaugen, Auren.
  Für alle Menschen gleich: Paspeln an der Mantelöffnung, Saum mit Umschlag, Taschenklappen mit Knopf, Bandelier mit Messingschnalle, Gürteltasche,
  helle Manschetten, Stiefelstulpen mit Schnalle, Glanz in den Augen;
  ein Feinschliff je Bild setzt Formlicht an die Kanten, Gewebe- und Faltenstruktur, Haarsträhnen, Metallglanz und Mikrorelief für die Beleuchtung.
- **Kreaturen-Rig** (`rig.rs`, `beasts.rs`): Wesen bestehen aus Ellipsoiden, Quadern, Röhren, Häuten und Dreiecken im Raum.
  Ein Strahlenwerfer rendert sie aus der 3/4-Kamera (Neigung 0,55) mit Mustern (Schuppen, Fell, Nieten …), Innenkonturen, Höhlenschatten in Ansätzen und Kehlen,
  Glanzlichtern auf Metall und Umriss. Er schreibt die Höhe je Pixel, damit Schatten der Grundfläche folgen.
- **Schiffe** (`ships.rs`): ebenfalls als Rig. 16 Kurse (9 gerendert, der Rest gespiegelt),
  das eigene Schiff als detailreiche schwarze Galeone im Pixelstil (`build_black`) mit sichtbaren Ausbauten bis Stufe 20,
  vier Bossschiffe mit eigenem Entwurf und der Fliegende Holländer (Maßstab 6,9).
- **Gelände** (`terrain.rs`): Der Boden wird in 256-Pixel-Stücken gebacken.
  Materialien wie Gras, Wiese, Sand, Erde, Pflaster, Marmor, Planken, Basalt, Asche, Schnee, Eis, Schlamm, Fels und Moos haben je Gebiet eigene Paletten.
  Dazu weiche Materialgrenzen, nasse Uferkanten, Ufersteine, Hänge, Festungsmauern aus Quadern und Naturwege.
- **Requisiten** (`props.rs`, `flora.rs`, `buildings.rs`, `structures.rs`, `grave.rs`):
  Bäume mit Kronen, die durchsichtig werden, wenn man dahinter steht (in der Natur die PixelLab-Arten:
  Eichen, Laubbäume, Kiefern, Schneefichten, Zypressen, tote und verkohlte Bäume, Palmen, dazu Mangroven), Büsche,
  düstere Fachwerkhäuser (Schieferdächer mit Moos, verrußter Putz, vernagelte Fenster, Schädel über der Tür), Bannpfähle mit Schädeln, Galgen mit Käfig,
  Festung, Werft, Galgen mit schwingenden Gehängten, Särge, Wracks, Eisberge, Korallen, hohe Mauern mit Zinnen, Spinnennetze und Kokons.
  Die **Truhe** ist ein 3D-Modell (Plankenkorpus, gewölbter Deckel, Eisenbänder mit Nieten, Eckbeschläge, Messingschloss;
  offen mit glimmenden Münzen und Edelsteinen).
- **Atlas**: alles auf Seiten à 2048² (aktuell gut 5) plus eine Effektseite für die PixelFX-Effekte,
  die beim Start in wenigen Sekunden Bild für Bild gezeichnet werden.
  Feste Streifen für Spieler, eigenes Schiff und den gerade aktiven Boss werden bei Bedarf neu gezeichnet.
- **Schrift und UI**: eigene Pixelschrift mit Umlauten und Sonderzeichen für Fließtext, dazu eine **Zierschrift** (Antiqua-Versalien wie gemeißelt,
  aus Breitfeder-Strichen mit Keilserifen) für Titel, Banner, Ortsnamen, Fenstertitel und Knöpfe. Rahmen, Symbole.
- **Natürlicher Bewuchs** (`world/nature.rs`): Wald wächst in Flecken und wird zum Rand hin lichter, mit Lichtungen und einzelnen Solitärbäumen im Offenland.
  Die Arten folgen dem Standort: Nadelbäume auf den Höhen, Auwald und Mangroven am Wasser, Palmen nur am Sandstrand,
  in der Frostgrotte eine Schneefichten-Taiga, in der Aschebucht verkohlte Bäume mit Glut in den Rissen.
  Unter den Kronen Farne, Pilze und umgestürzte Stämme, am Waldrand Sträucher, im Offenland Gras in Horsten und Blumenkolonien einer Art auf Wiesenflecken,
  Schilf am stillen Ufer, Strandgras auf der Düne, Treibholz am Flutsaum, Geröll am Hangfuß.
- **Boden-Deko** (Gras, Blumen, Klee, Farnsprossen, Steinchen, Zweige, Laub, Tang, Muscheln, Treibholz, Wurzeln, Pilze, Glut, Seerosen,
  Schilf) entsteht je 256-px-Eimer erst beim Zeichnen, ohne Speicher und Ladezeit – nach denselben Standortregeln:
  Laub, Zweige und Pilze nur im Schatten der Bäume, Tang und Muscheln am Flutsaum, Seerosen nur in Teichen und im Sumpf, Rumflaschen,
  Taue und Münzen nur auf Planken und in Siedlungen; keine verstreuten Schädel und Knochen mehr.

### 7.4 Zonenstimmung
Jede Zone hat eine eigene Licht- und Farbstimmung (`env.rs`), die weich eingeblendet wird:
Grundlicht, Sonne, Nebelfarbe, Wasserfarben, Belichtung, Lichtstrahlen und ein **Farbskript** (Farbtrennung in Schatten und Lichter,
z. B. violette Schatten und Glut-Lichter in der Glutwacht, grüne Schatten und fahles Gelb in den Fluchmangroven).
Stimmungen gibt es für Galgenstrand, Glutwacht, Aschebucht, Frostgrotte, Rabenwacht, Fluchmangroven, Ende der Welt, Innenräume, die Stille vor dem Endkampf,
das Gewitter beim Holländer, den Meeresgrund und jedes Seegebiet.

### 7.4b Wetter, Tageszeit und Leben (Runde 13)
- **Tageszeit**: ein Tag dauert eine halbe Stunde;
  in der zweiten Hälfte sinkt die **tiefe Nacht** über die Zonenstimmung – Mondlicht, dunklerer Nebel, hellere Laternen, Sterne spiegeln sich in der See.
  Prolog, Innenräume und der Endkampf behalten ihre feste Stimmung.
- **Wetterfronten** je Gebiet: Regen (Galgenstrand, Rabenwacht fast immer, Fluchmangroven, wilde Inseln, offene See), Schnee (Frostgrotte, Eismeer),
  Asche (Aschebucht, Glutwacht, Ende der Welt), dazu Wind.
  Fronten ziehen in 40–110 s auf und ab; mit ihnen zieht die Wolkendecke zu, Lichtstrahlen fallen nur durch Wolkenlücken.
  Regen fällt schräg im Wind und spritzt auf, die Welt wird **nass** (dunkler, glänzend, Pfützen mit Regenringen, Ringe auf dem Wasser) und trocknet langsam;
  Schnee und Asche legen sich auf Dächer, Felsen und Kronen; in der Kälte steht der Atem als Wolke vor dem Mund.
- **Wind** bewegt Laub, Halme, Nebel und Teilchen in seiner Richtung; Gras, Farne und Schilf biegen sich vor der Figur weg.
- **Wellen und Brandung** (Runde 14): Lange Dünungszüge laufen mit dem Wind über die See, mit schmalen hellen Kämmen und dunklen Tälern,
  bei auffrischendem Wind mit Schaumkronen; vor den Stränden laufen Brecher als helle Schaumlinien aufs Ufer zu.
  Wo die See gegen Fels, Basalt, Eis, Klippen oder Festungsmauern schlägt, schießt im eigenen Takt jeder Stelle Gischt hoch, ein Schleier verweht mit dem Wind,
  Schaum breitet sich aus und zerfließt, und aus der Nähe hört man die Brandung donnern.
- **Wasser**: Wolken spiegeln sich, Laternen werfen zitternde Lichtpfade, das Schiff rollt im Seegang und krängt in Kurven,
  hinter dem Heck läuft ein Kielwasser auseinander, bei voller Fahrt sprüht Gischt am Bug.
  Fischschwärme kreisen in Ufernähe und stieben vor dem Schiff auseinander, auf hoher See treibt Wrackgut.
  Am Fuß der Wasserfälle steht bei Sonne ein Regenbogen im Sprühnebel, der Strudel zieht drei Schaumarme in seinen Schlund.
- **Feuer**: Säbelfeuer knistern mit aufsteigender Glut und Funkenregen, über Feuer und Lava flimmert die Luft, leuchtende Flächen (Lava, Glut,
  Leuchtpilze) erhellen ihre Umgebung.
- **Lesbarkeit**: Die Spielfigur hat im Dunkeln einen kühlen Rand und bleibt hinter Bäumen, Mauern und Dächern als Silhouette sichtbar.
  Außerhalb von Kämpfen blendet sich die Anzeige nach einigen Sekunden aus; Ortsnamen erscheinen Buchstabe für Buchstabe.

### 7.5 Titelbild
**Hintergrundvideo** (21.11.): Im Hauptmenü läuft stumm in Schleife ein Video (brennendes Schiff vor der Galgenfeste, treibende Särge,
ein Arm aus der Tiefe holt einen Sarg; `public/menu.webm`/`.mp4`). Dazu läuft das Lied „Where Anchors Sleep“ (`public/menu-lied.mp3`, 3:01, Schleife) statt der Titelmusik. Video und Lied starten
zusammen, sobald die Ladeanzeige verschwindet (sperrt der Browser Ton bis zur ersten Eingabe, kommt das Lied mit dem ersten Klick).
Ohne Video zeigt der Titel das Shader-Bild:
**„Thron der Ertrunkenen“** (20.11., ohne Pixelgrafik): Der Titel ist ein animiertes Bild in voller Bildschirmauflösung (auch FullHD),
ganz aus Formeln im Shader gemalt. Regennacht, ziehende Wolken, Sterne in den Lücken, Blitze; rechts oben der bleiche Mond –
doch auf dem Wasser liegt kein Mondpfad, denn Malakor hält sein Spiegelbild gefangen.
Links die Galgenfeste auf ihrer Klippe: runde Türme mit Kegeldächern und Zinnen, erleuchtete Fenster, Fackeln, ein Galgen mit schwingendem Käfig.
In der Mitte auf einem Felsen der leere Knochenthron mit Zackenlehne, Ketten ins Wasser und einem Schwert im Fels; über dem Sitz schwebt
eine grün glühende Krone, zwei Arme aus der Tiefe steigen daneben auf. Rechts treibt der Holländer, grün wie ein Geist, im Bauch das
gefesselte Mondlicht mit zwei Ketten, darunter ein grüner Schein auf den Wellen; knapp über dem Wasser blinzeln zwei Krakenaugen.
Vorn treiben Särge mit Kreuz auf dem Deckel, Regen fällt, unten rollt ein dunkler Wellenkamm.
**Hauptmenü**: oben in der Mitte der goldene Schriftzug mit kaltem Schein und wanderndem Schimmer, darunter eine goldene Zierlinie mit Raute
und die Unterzeile; die Bildmitte bleibt frei. Die Menüpunkte stehen unten nebeneinander (hochkant untereinander), mit kleinen Rauten
dazwischen; der gewählte leuchtet golden mit Schein, Glanzlinie und Rauten. Wählen mit ←/→ oder ↑/↓, Bedienhinweis mittig, Fassung rechts.
**Titelmusik** „Thron der Ertrunkenen“ (2:56, d-Moll mit phrygischem Es-Dur, 60 Schläge), episch und düster:
Totenglocken und Orgelbordun, eine einsame Stimme – Aufbau mit skandierendem Männerchor, Tremolo-Streichern, Pauken wie Herzschlag und tiefem Blech –
Hauptthema im ganzen Chor mit Blech, Orgel und großen Trommeln – Einbruch (Cello allein, Glocken, Paukenwirbel) – Höhepunkt mit Blechfanfare
über skandierendem Chor – gewaltige Schlussakkorde, ein letzter Schlag, Stille – Ausklang mit Glocke und Stimme; großer Hall.
---

## 8. Klang

- **Synthesizer** im Code (`synth.rs`): Lieder werden als PCM gerendert (22 050 Hz, mono).
  Instrumente: Glocke, Harfe (Karplus-Strong), Cello, Geige, Blechflöte, Akkordeon, Flächenklang, Streicher, Chor (Formanten), Horn,
  Pauke, Becken, Männerchor, Orgel, tiefes Blech, große Trommel, Tremolo-Streicher, Bass, Trommel, Tick; die Titelmusik bekommt Hall (Schroeder) und einen sanften Begrenzer.
- **Musik** (alle in Moll, instrumental, melancholische Seemannsmusik):

| Stück | Wo |
|---|---|
| Titel | Hauptmenü |
| „Salz auf der Haut“ | an Land |
| „Hol die Leine“ | auf See |
| „Atem“ | am Feuer |
| „Lied der Laternen“ | Glutwacht |
| „Glutwind“ | Aschebucht / Shanty Asra |
| „Eisige Leine“ | Frostgrotte / Shanty Lene |
| „Rabensturm“ | Rabenwacht / Shanty Kalo |
| „Tiefer Grund“ | Fluchmangroven / Shanty Ode |
| „Weltschlund“ | Ende der Welt |
| Boss | Bosskämpfe |

- **Ambiente**: Wellen, Wind (stärker mit dem Wetter), Regen (eigene Lage, unter Dach gedämpft), Dröhnen (Tod) und eine **dunkle Spannungslage**,
  die mit Gegnern in der Nähe und im Bosskampf anschwillt, Feuerknistern nahe Feuern.
- **Bewusste Stille**: beim Bossauftritt schweigt die Musik einen Atemzug lang; im Prolog verstummt sie, sobald man die Spinne hört.
  **Stinger** beim Sieg über einen Boss, leise Glocken beim ersten Betreten eines Ortes.
- **Raumklang**: Treffer, Tode und Explosionen erklingen links/rechts nach ihrer Lage zur Kamera und leiser mit der Entfernung.
  Schwere Hiebe haben eine zweite, dumpfe Klanglage, die Figur stößt beim schweren Hieb einen Kampflaut aus (kein Wort).
- **Klangeffekte** (über 30): Hiebe, Treffer, Parieren, Rolle, Trinken, Kanonen, Pistole, Gebrüll, Glocke, Ketten, Feuer entzünden, Truhe,
  Stufenaufstieg und mehr.
- Wiedergabe über WebAudio mit Hall und Kompressor. Der Ton wird beim ersten Tippen oder Klick freigeschaltet.

---

## 9. Technik

### 9.1 Aufbau
- `crates/art` – Bibliothek für die prozedurale Kunst (Leinwand, Atlas, Gelände, Figuren, Rig, Schiffe, Requisiten, Schrift).
- `src/gfx` – eigener Renderer: Sofortmodus-Zeichenlisten (Boden, Abziehbilder, y-sortierte Welt, Overlays, UI, Lichter), G-Puffer, Licht-Pass, Bloom,
  Tiefenschärfe, Endbild mit Kippung.
- `src/world` – Weltgenerator (Inseln, Ebenen, Siedlungen, Requisiten, Kollision) und Weltdarstellung (Streaming).
- `src/game` – Spielablauf, Spieler und Gegner, Bosse, Endkampf, Schiff, Crew, Dialoge, Daten, Stimmung, Effekte.
- `src/ui` – HUD, Menüs, Titel, Pixelschrift, Touch-Steuerung, iPhone-Tastatur.
- `src/synth.rs`, `src/audio.rs` – Musik und Klang. `src/save.rs` – Spielstände.

### 9.2 Ablauf eines Bildes
Eingabe → Spiel-Update (nur Gegner und NPCs in Kameranähe) → Welt zeichnen (sichtbare Boden-Chunks, Requisiten und Deko aus 256-Pixel-Eimern) → Figuren,
Effekte, UI → Packen (Welt nach y sortiert, Lichter nach Nähe) → GPU.

### 9.3 Leistung und Laden
- **Streaming**: Nur Boden-Chunks im Bild und in einem Ring darum liegen auf der GPU (50 Plätze).
  Fehlende sichtbare Chunks werden sofort gebacken.
  Der Ring entsteht vorab in kleinen Schritten mit höchstens 5 ms je Bild, damit Laufen und Segeln nicht ruckeln. Offene See braucht keine Pixelarbeit.
- **Nahbereich**: Gegner, NPCs und Interaktionen werden nur um Kamera bzw. Spieler herum berechnet.
- **Musik** wird nach Zeitbudget vorberechnet und danach an den Browser übergeben.
- **Speicher**: Atlasseiten werden beim Start in den Upload verschoben statt kopiert (Wasm-Speicher etwa 270 MB mit der großen Welt).
- **Große Welt**: Die Wassermaske hat nur eine Kachel je Texel; die feinen Ufer stecken in den Boden-Chunks.
  Die Boden-Deko entsteht je Eimer beim Zeichnen.
  Seeungeheuer, Haie und Gegner rechnen nur nahe am Schiff bzw. an der Kamera. Die Welt entsteht in rund 0,65 s.
- **Messung**: `?debug&start=…&prof` gibt jede Sekunde Bildzeit und Anteile in die Konsole aus.
- Startzeit: rund 3–4 Sekunden für Grafik und Welt.

### 9.4 Spielstände
Profile nur mit Namen (kein Passwort), gespeichert im Browser (localStorage) als JSON.
Im Hauptmenü löscht „Spielstände löschen“ einzelne oder alle Spielstände (jeweils erst nach einem zweiten Klick zur Bestätigung).
Alte, noch verschlüsselte Profile (PBKDF2-SHA256 + AES-256-GCM) öffnet man ein einziges Mal mit dem früheren Passwort;
danach werden sie unverschlüsselt gespeichert.
Automatisches Speichern an Feuern.
Neue Felder bleiben abwärtskompatibel, alte Spielstände laden weiter: Version 5 verschiebt Perlenfleck und aufgehobene Gegenstände in die große Karte.

### 9.5 Steuerung
| Taste | Aktion |
|---|---|
| WASD / Pfeile | Laufen (auf See: lenken, ↑↓ Segel) |
| J · L | Hieb · schwerer Hieb (auf See: Breitseite links · rechts) |
| Leertaste | Rolle |
| Q | Parieren |
| R · 1 · 2 | Rum · Gürtel 1 · Gürtel 2 |
| K | Pistole bzw. Gezeitenstoß |
| C · X | Zauber wirken · wechseln (auf See: Crew-Geschütz) |
| Tab | Gegner fixieren |
| E | Interagieren, rasten, an Bord, anlegen |
| F | Shanty auf See |
| Alt | Namen aller Gegenstände |
| M · H · I · Esc | Seekarte · Steuerung · Fortschritt · Menü |

iPhone: Touch-Stick links, Knöpfe rechts, hochkant und quer. Am Computer Tastatur und Maus (Hover zeigt Umrisse, Klick in Menüs).

### 9.6 Bauen und Veröffentlichen
- Lokal: `cargo build --target wasm32-unknown-unknown --profile fast`, dann `./build.sh` → `dist/`.
- Veröffentlichen: Push auf `main` → GitHub Actions baut das Release (mit `wasm-opt`) und stellt es auf GitHub Pages (ca. 10–15 Minuten).
- Testspiele ohne Profil über URL-Parameter, z. B. `?debug&start=hain&sail&crew`, `&boss=fire`, `&seaboss=ice`, `&endphase=4`,
  `&intro` (alle Parameter in `CLAUDE.md`).

### 9.7 Wichtige technische Regeln
- Texturfelder nie mit einer durch 6 teilbaren Ebenenzahl anlegen. WebGL-wgpu hält sie für Würfel-Felder, dann fehlen Sprites bzw. der Boden ist schwarz.
- WebGL erlaubt nur einen Sampler je Textur. Weiche Normalen werden deshalb von Hand gemischt.
- Die Atlasstreifen für Spieler (208), eigenes Schiff (300) und Boss (1520) ergeben zusammen genau eine Seite.
- `cargo fmt` nie auf das ganze Repo anwenden.

---

## 10. Offene Punkte und Ideen
- Feinabstimmung auf echter GPU und iPhone (Helligkeit, Bloom, Leistung), Balancing der Bosse, Gegner und Seeungeheuer.
- Eigene NPCs, Geschichten und Nebenaufgaben für die wilden Inseln.
- Startzeit weiter senken (Figuren- und Kreaturen-Erzeugung machen den Großteil aus).
- Alte Profile der früheren JS-Version werden nicht übernommen.
