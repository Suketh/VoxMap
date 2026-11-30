# Ändringshistorik

## Strandbrynet · utvecklingsbygge

- Naturvårdaren planerar vass, silverbjörk och vindpinad en utifrån avståndet till vatten. I uppdraget **Fiskeläge med strandbryn** samordnas planteringen med Arkitektens hamn.
- Fältkartan visar var varje föreslagen del hamnar. I kart- och voxelvyn kan du jämföra samma utsnitt före och efter och bygga de delar du väljer. [Prova uppdragen i Borgfors](USER_GUIDE.md#planera-ett-strandbryn)

## Integrationsbygget med Björns fork

- Den lokala integrationsgrenen kombinerar strandassistenten och Borgfors med förstapersonsvy, kameravridning, bystilar, vägförslag och djurliv. [Björns utvecklingsgren](https://github.com/bjornkindstrom/VoxMap/tree/vidare-v0.3)

## 0.3.6 · Fiskebyn och strandassistenten

- Strandassistenten kan placera en fiskeby med sex valbara objekt. Fiskarstugan och korsvirkesgården får varsin stig till bryggfästet. Varje vald bostad tar med sig sin stig vid godkännandet. Fiskarstugan finns även i objektbiblioteket och kräver projektformat 14. [Bygg en fiskeby](USER_GUIDE.md#bygg-en-fiskeby)

- Ett fiskeläge kan förhandsvisas med sjöbod, träbrygga, lastlådor och vassrugge. Varje del går att välja före godkännande, och hela bygget ångras i ett steg. **Atlas → Skyddsområde** låter användaren reservera mark för handredigering. Skyddsområden kräver minst format 13. [Prova fiskeläget](USER_GUIDE.md#planera-ett-fiskeläge)

- Strandassistenten föreslår en sjöbod, en vassrugge eller en strandsten inom en markerad strandremsa. Uppdraget tolkas med lokal Ollama. Förslaget kan granskas i båda vyerna, godkännas som ett redigerbart objekt och ångras i ett steg. [Prova strandassistenten](USER_GUIDE.md#prova-strandassistenten)

- I voxelvyn återanvänds nu den synliga terrängen under panorering även på avståndet där hela Borgfors floddal syns. Välj **Ny värld → Borgfors** och öppna sedan **Vyer → Floddalen**. [Mätningar och provscener](PERFORMANCE.md)

## 0.3.5 · Texturer från kontinent till byggzoom

- Kartvyn, minikartan och voxelvyn använder samma regionala materialfamiljer. Målning och ångring uppdaterar materialfördelningen genom kartans detaljnivåer. Fröbaserade höjder övergår gradvis från gräs till berg och snö.
- I närbild följer tegel, skiffer och halm takfallet. Trä, murverk, blyinfattat glas, vegetation och vatten har egen detaljstruktur. Materialen och exempelkartan ingår i Windowsbygget. [Jämför fyra zoomnivåer i båda projektionerna](assets/Borgfors-materialskalor.jpg)

### Floddalen, Gårdsgatan och skogsbrynet

- **Forma mark → Bergsrygg** bygger sammanhängande kammar. Tre redigerbara ryggar i Borgfors visar hur snöhyllor, klippband, terrängskuggor och valbart dis ger djup i samma voxelvy. [Floddalen](assets/Borgfors-floddalen.png)
- Byggzoomen återanvänder geometri under panorering och terrängprover under zoomning. I Windowsprovet ökade uppdateringstakten vid panorering på Gårdsgatan från 29 till 60 per sekund. [Provscener och mätvillkor](PERFORMANCE.md)
- Korsvirkesgård, bysmedja, flätgärde och vassrugge kan placeras från biblioteket. Alla femton förlagor har en roterbar miniatyr. Pilflätning kan också väljas för enskilda byggblock.
- Åkern behåller fårornas riktning i översikt. Målade och importerade skogar får olika trädkronor och sammanhängande gläntor. Stranddetaljer följer vattenlinjen och kontaktskuggor förankrar hus och växtlighet i marken.
- Gavelväggar fortsätter upp bakom takutsprång. Borgfors har fyra sparade vyer, däribland en närbild av gården och smedjan. [Gårdsgatan i editorns PNG-export](assets/Borgfors-gardsgatan.png)
- Projektformat 11 används när de nya förlagorna eller pilflätningen sparas. Läsningen omfattar version 1–11. När äldre projekt öppnas visas skog, stränder och ljus med den nya renderingen.

## 0.3.5 · Atlas och geografiska namn

- Namnge världen och redigera byar och städer från en sökbar atlas. En ort kan byta namn och typ med sina koordinater och hus bevarade.
- Rita, namnge och ändra gränser för länder, landskap och andra områden. Ändringarna har stöd för ångra, gör om och återöppning. Kartnamn och gränser kan tas med i PNG-exporten.
- Projektformat 10 införs för de nya atlasuppgifterna. Versionerna 1–9 kan öppnas. Ett namnbyte på en äldre by kräver i sig ingen uppgradering till format 10.
- Windowsutgåvan samlar också arbetet från de lokala utvecklingsversionerna nedan, däribland Borgfors, kustbiblioteket och terrängverkstaden. [Användarguide](USER_GUIDE.md)

39 automatiska tester passerade, däribland ett namnbyte på provkartan i format 1 och ett gränssnittstest som ritar ett land, döper om det och återöppnar projektet. Windowsprovet exporterade Borgfors både med och utan atlasnamn. Det separata CPU-provet, formateringskontrollen och Clippy passerade också.

## 0.5.0-dev · Borgfors och terrängverkstaden

Den första etappen går från en lokal terrängändring till en sparad spelplats och en bild att dela. Borgfors binder ihop borg, bro, by, vägar, åker och skog i ett projekt på 1024 × 768 terrängrutor. Det sparade exemplet innehåller 1 316 förändrade terrängrutor, 12 markerbara objekt och tre vyer.

| Arbete i etappen | Berörda filer | Kontroll och utfall |
| --- | --- | --- |
| Fas 0, granskning | `AUDIT.md`, `ROADMAP.md` | 32 befintliga tester passerade på utgångsversionen. Systemen klassificerades och de tre schematiska illustrationerna samt båda tidigare bildreferenserna analyserades. |
| Fas 1, grund | `src/world.rs`, `src/view.rs`, `src/project.rs`, `src/editor.rs`, `Cargo.toml`, `Cargo.lock` | Projektet sparar bokmärken och glesa lokala biomändringar. Version 9 avvisas när nytt innehåll märks om till äldre formatnummer. Gamla format kan fortfarande öppnas. |
| Fas 2, redigering och bibliotek | `src/sculpt.rs`, `src/editor/terrain_ui.rs`, `src/editor/build_ui.rs`, `src/building.rs`, `src/houses.rs`, `src/presets.rs` | Fem höjdlägen, tio lokala biomer, sökbart bibliotek, flyttbar borg och valvbro. Bynamn kan placeras på egen bebyggelse. Tester följer penseldrag, skydd av vatten, flytt av objekt och återställning av vägar. |
| Fas 3, miljö | `src/example.rs`, `src/ambient.rs`, `src/detail.rs`, `src/import.rs`, `src/landscape.rs`, `src/terrain.rs`, `assets/Borgfors.voxmap` | Målade stränder interpoleras mellan terrängrutor och skog får deterministiska gläntor. Samma terräng och förlagor bygger såväl exemplet som användarens karta. Test jämför den medföljande filen med ett nybyggt Borgfors. |
| Fas 5, första bildexport | `src/editor/views_ui.rs`, `src/editor/visual_tests.rs`, `src/main.rs`, `assets/Borgfors-*.png` | Native Windows sparade, öppnade och exporterade projektet. En tidigare infångning tog med skalstocken. Regressionstestet jämför nu den vanliga vyn med världsexporten. |
| Fas 6, mätning och dokumentation | `src/benchmarks.rs`, `src/tests.rs`, README samt arkitektur-, användar-, asset- och prestandaguider | Geometrin under kamerarörelse minskade med cirka 28 % i Kusthamn och 30 % i Lindeby. Kamerarörelse, minnesstickprov och hårdvara är dokumenterade. [Mätningar och kvarvarande mätluckor](PERFORMANCE.md) |

De 36 automatiska regressionstesterna passerade i releaseprofil. CPU-provet och det grafiska exportprovet kördes separat och passerade båda. I Borgfors gav en separat OpenGL-spårning 16 ritanrop per redigeringsbild under kamerarörelsen och 3 per ren exportbild.

Det största kvarvarande redigeringsproblemet är väntan vid ombyggnad av tät geometri i stor viewport. Fullständiga interiörer, lore, återställning efter krasch och separata spelarvyer återstår. Se [prioriterade etapper](ROADMAP.md) och [arkitekturbeslut](ARCHITECTURE.md).

## 0.4.1-dev · Kustvärldar

Nio kustförlagor, tio byggmaterial, valbart solljus, ön Kusthamn samt en fröbaserad kontinent med hav och två poler. Projektformat 8 infördes för polarvärldar och kustobjekt. [Arbetsprov och bild](README.md#bygg-en-kusthamn)

## 0.4.0-dev och 0.3.3

Lindeby fick markerbara marknadsstånd och tygfärger i 0.4.0-dev. Version 0.3.3 förbättrade tolkningen av stränder och vatten i importerade kartor. [Tidigare exempel och utgåvor](README.md)

## Björns tidigare ändringshistorik

Alla ändringar i denna fork (`bjornkindstrom/VoxMap`) utöver uppströms `Suketh/VoxMap`.

## [0.3.3-fork] - 2026-11-29

### Tillagt
- **Olika stilar & byggnadstyper på byar och hus (`VillageStyle`, `HouseKind`, `VillageSize`)**:
  - 6 byggnadstyper: `Stuga`, `Långhus`, `Hydda` (runda hyddor med koniskt tak / kupol / pålhydda), `Vinkelhus` (med liten trädgård/gård), `Tornhus` (tvåvånings torn/spira) och `Smedja` (öppen verkstad med glödande ässja).
  - 5 by- & borgstorlekar: `Liten (5)`, `Mellan (10)`, `Stor (18)` (med rundad oval form), `Ringborg` (rund ringmur, vallgrav och fallbroar) samt `Citadell` (hörnbastioner, vallgrav och fallbroar).
  - **Hamnbryggor för kustbyar (`coastal_pier`)**: `Kustby`-byar och hamnstäder nära vatten bygger automatiskt en träpir på pålar ut i vattnet med lastlådor och hamnlyktor.
  - **Borgflaggor & banderoller**: portvalven på `Ringborg` och `Citadell` pryds av höga flaggstänger med stilpassade banderoller.
  - **Hela träd röjs vid vägbygge**: när en väg dras genom skog (`Brush::Road`, landsvägar mellan byar eller biomvegetation i `terrain.rs`) tas hela det berörda trädet bort i stället för att lämna halverade trädkronor längs vägkanten.
  - Skogsröjning i byar och städer (`terrain.rs`): naturliga träd i skogsbiomer sticker inte längre upp mellan husen inne i en by.
  - Stilpassade inhägnader & befästningar (`Mur / staket / pålar`): stenmurar med tinnar och portvalv (medeltid/borg), spetsiga träpalissader (nordisk), bambupålar (djungel), sandstensmurar (öken) och hamnräcken (kustby).
  - 6 stilar (`Anpassad (Biom)`, `Medeltida`, `Nordisk`, `Kustby`, `Öken`, `Djungel`) med egen 3D-arkitektur samt stilpassade bytillbehör (brunn, marknadsstånd, lyktstolpar, härd & runsten, fyrbåk, oasfontän och tempelhelgedom).
- **Stads- & byförslag i utzoomat läge (`settlement.rs`)**: automatisk terränganalys som föreslår hamnstäder, flodbyar, jordbruksbyar och gruvbyar med namn och motivering i utzoomad kartvy (`scale < 6.0`). Nya genererade landskap befolkas automatiskt med föreslagna byar/städer, och i sidopanelen finns knappen `Bygg alla byförslag` för att bygga ut alla förslag på valfri karta med ett klick.
- **Naturliga landsvägar mellan byar (`settlement::build_road_network`)**: ny knapp `Bygg vägar mellan byar` i sidopanelen som kopplar samman alla byar via ett minimalt spännträd (MST) och terränganpassad A\*-ruttning (undviker branta stup, vatten och byggnader, med fullt stöd för `Ångra`).
- **Rörligt djurliv (`ambient.rs`)**: hoppande fiskar i sjöar/floder, valar med vattenblås i djuphavet, isbjörnar på snö/kall kust, hjortar/får på ängar samt kretsande fåglar/måsar med markskugga — med kryssrutan `Djurliv` i sidopanelen och utan påverkan på sparformatet.
- Inbyggd visning av `CHANGELOG.md` direkt i appen (klicka på versionsnumret `0.3.3-fork` i verktygsraden).
- Forkens egen utvecklingsplan i `ROADMAP-FORK.md` (bystilar, stadsförslag i kartvy, nya byggnader/brunnar och rörligt djurliv).
- `Base::bellaria()` använder nu den nya import-tolkningen (`import::interpret`) så att inbyggda Bellaria ritas med biomer, träd, grödor, flodkrökar och strandlinjer i voxelvyn.
- Rundade strandhörn och mjuk kustlutning i voxelvyn (`world.rs`, `terrain.rs`): hårda 90°-hörn mellan land och vatten rundas av bilinjärt på mikrovoxelnivå, och 95 % av allt vatten får en mjuk sluttning ner mot vattenytan i stället för tvära stup.

### Ändrat
- Slog ihop uppströms `v0.3.2` och `v0.3.3` (biomer med egna material/träd/strandlinjer, mjukare voxelstränder, flodkrökar i Bellaria och ambient-effekter) med forkens funktioner.
- Versionsnumret i `Cargo.toml`, fönstertiteln och verktygsraden visar `-fork`-suffix (`0.3.3-fork`).
- Behöll forkens UI-fokus utan Bellaria-drapering på voxlar, så att voxelvyn enbart använder materialatlasen.
- Google Maps-liknande navigering: `Grab`/`Grabbing`-muspekare vid panorering, rappare zoom, stöd för nypzoom (`pinch`), dubbelklick som zoomar in mot muspekaren samt sömlös kameravinkling från platt kartvy till 3D-voxelvy vid djupare inzoomning (`6.0..16.0`, och tillbaka vid utzoomning).

## [0.3.1-fork] - 2026-11-29

### Ändrat
- Slog ihop uppströms `v0.3.1` (bildimport för PNG/JPEG och synligt versionsnummer) med forkens tidigare grenar.

## [Tidigare i forken]
- Gubbe med förstapersonsvy (`firstperson.rs`), kollision mot hus och kompass.
- Mjuk animerad växling mellan kartvy och voxelvy (`Tab`) samt vridbar voxelvy (`Q`/`E` och `Sned`).
- Linux-avsnitt i `README.md`.
