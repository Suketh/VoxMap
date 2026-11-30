# Changelog (Fork)

Alla ändringar i denna fork (`bjornkindstrom/VoxMap`) utöver uppströms `Suketh/VoxMap`.

## [0.3.6-fork] - 2026-11-30

Första steget i forkens egen väg: valfri 2D-karta ska bli en levande 3D-värld, med rena vägar som på en vägkarta utzoomat och mer detalj ju närmare man kommer. Forken följer inte längre uppströms automatiskt, och ändringar därifrån plockas in selektivt.

### Tillagt
- **Vägar som linjer (`roads.rs`)**: en väg sparas nu som en polylinje (`World::roads`, projektformat v12) och inte bara som grusceller. Utzoomat ritas vägarna som mjuka band med kontur, som på en vägkarta. Landsvägar visas från kontinentvy, bygator från skala 1,5 och stigar från skala 3. Banden tonas ut mellan skala 24 och 40, där gruset självt blir läsbart, och går över i jordfärg i voxelvyn. Bandet ritas bara där det fortfarande ligger grus, så hus som byggs på vägen och suddade sträckor bryter det.
- **Mjuka landsvägar mellan byar**: `Bygg vägar mellan byar` rätar ut A\*-ruttens trappsteg (Ramer–Douglas–Peucker), rundar kurvorna (Chaikin) och lägger gruset längs samma kurva som kartan ritar.
- Vägverktyget fortsätter samma väglinje när en ny sträcka börjar där den förra slutade. Ångra och gör om gäller både grus och väglinje.
- **Fint kartlager för mellanzoomen (`cartography/fine.rs`)**: från skala ~2,2 ritas det synliga området med 2–16 texlar per kartruta. Gränser mellan marktyper blir mjuka, organiska kurvor i stället för pixeltrappor, med en tunn kontur som på en målad karta. Små brusfläckar i tolkningen tar den omgivande marktypen. Ensamma träd står kvar, medan små öppna fläckar och vattenpölar försvinner.
- **Draperad mark i voxelvyn (`drape.rs`, `terrain::mesh_draped`)**: när kartan tippar in i 3D, upp till skala ~28, hämtar markens ovansidor sin färg ur det fina kartlagret, från texlar med 2–16 per ruta. Gränserna mellan åker, äng och skog blir därför lika mjuka och skarpa som i kartvyn, hur grovt voxelrutnätet än är. Draperingen tonas ut mellan skala 18 och 28, där voxelmaterialen med grässtrån och plattor tar över. Ett svagt korn i två skalor håller stora ytor levande. Den gamla, oanvända Bellaria-draperingen är borttagen.
- **Renare tolkning av importerade kartor (`import::tidy_regions`)**: målningens textur blir inte längre egen marktyp. Små fläckar av öppen mark tar den omgivande marktypen, och gränsen skalar med bildens storlek. Ljusare penseldrag inne i en åker blir åker, och mörkblå skuggning i trädsymboler blir skog i stället för dammar. Skog, ensamma träd och kalibrerade färgprov rörs inte, och land tas aldrig upp av vatten, så små öar står kvar.
- **Vägband bakom hus**: i voxelvyn döljs vägbandet där ett hus eller träd närmare kameran står i vägen.
- **Lekplatsen** (`editor/playground_tests.rs`): Borgfors, ett genererat vägnät och den importerade kartan `painted_kingdom` fotograferas på flera zoomnivåer under Xvfb på Linux, med `cargo test --release lekplats -- --ignored`. `VOXMAP_LEKPLATS_SCEN` väljer en scen.

### Rättat
- **Splittrade och dubbla vägar**: `Bygg vägar mellan byar` kände inte igen befintliga vägar, eftersom en 5 celler bred väg aldrig täcker halva kartrutan i den sammanslagna detaljnivån. Nya vägar lades därför parallellt bredvid gamla, och där kurvan genade blev det öglor. Nu räknas varje ruta med grus som väg. Rutten följer befintliga vägar, och bara nya sträckor byggs, anslutna till närmaste gruscell.

### Ändrat
- Projektformatet är version 12 när en värld har väglinjer. Äldre versioner av programmet kan inte öppna sådana filer.
- Importerade projekt tolkas om med städningen när de öppnas, så små fläckar kan byta marktyp. Målade ändringar och byggnader ligger kvar.
- Den oanvända draperingen av Bellarias originalkonst (`Drape::ensure`/`compose`, `detail::art_tiles`) är ersatt av det fina kartlagret.
- Versionsnumret i `Cargo.toml`, fönstertiteln och verktygsraden är `0.3.6-fork`.

## [0.3.5-fork] - 2026-11-30

### Tillagt & Ändrat
- Slog ihop uppströms `v0.3.5` och `v0.3.5-texturer` (`Texturer från kontinent till byggzoom`, `Atlas och geografiska namn`, `Borgfors`, `Kustvärldar` m.m.) med forkens funktioner:
  - Regionala materialfamiljer och mikrotexturer från kontinentvy till byggzoom, bergsryggar (`Forma mark → Bergsrygg`), solljus, dis i fjärran och snabbare panorering i byggzoom (`PanCache`).
  - Sökbar `Atlas` för namn på värld, orter och geografiska områden samt utökat objektbibliotek (15 förlagor med roterbar miniatyr, marknadsstånd med tygtak, pilflätning).
  - Behöll forkens egna funktioner: Google Maps-liknande zoom/panorering, sömlös kameravinkling, vridbar voxelvy (`Q`/`E` och `Snett`), `Gubbe` med förstapersonsvy, bystilar/byggnadstyper/borgstorlekar (`Ringborg`, `Citadell` med borgflaggor & hamnbryggor), byförslag, landsvägar mellan byar, rörligt djurliv, inbyggda exempelkartor (`assets/maps/`) och skogsröjning i byar/vid vägbygge.
- Versionsnumret i `Cargo.toml`, fönstertiteln och verktygsraden uppdaterat till `0.3.5-fork`.

## [0.3.3-fork] - 2026-11-29

### Tillagt
- **Olika stilar & byggnadstyper på byar och hus (`VillageStyle`, `HouseKind`, `VillageSize`)**:
  - 6 byggnadstyper: `Stuga`, `Långhus`, `Hydda` (runda hyddor med koniskt tak / kupol / pålhydda), `Vinkelhus` (med liten trädgård/gård), `Tornhus` (tvåvånings torn/spira) och `Smedja` (öppen verkstad med glödande ässja).
  - 5 by- & borgstorlekar: `Liten (5)`, `Mellan (10)`, `Stor (18)` (med rundad oval form), `Ringborg` (rund ringmur, vallgrav och fallbroar) samt `Citadell` (hörnbastioner, vallgrav och fallbroar).
  - **Hamnbryggor för kustbyar (`coastal_pier`)**: `Kustby`-byar och hamnstäder nära vatten bygger automatiskt en träpir på pålar ut i vattnet med lastlådor och hamnlyktor.
  - **Borgflaggor & banderoller**: portvalven på `Ringborg` och `Citadell` pryds av höga flaggstänger med stilpassade banderoller.
- **Färgmatchat vatten & uppdaterade kanter (`World::flush`, `Atlas::update`)**: när du ritar vatten (`Sjö`) intill befintligt vatten hämtar det nya vattnet sin grundfärg från det anslutna vattnet, och kustvattenlagret (`Atlas::coast`) ritas om så att alla strandkanter blir rena igen.
- **Inbyggda exempelkartor i "Ny värld" (`assets/maps/`)**: 4 textfria exempelkartor genererade med lokal ComfyUI (`Nordisk Fjord`, `Öken & Oas`, `Djungel & Vulkan`, `Målat Kungarike`) kan öppnas med ett klick i importdialogen för att testa olika stilar.
- **Hela träd röjs vid vägbygge**: när en väg dras genom skog (`Brush::Road`, landsvägar mellan byar eller biomvegetation i `terrain.rs`) tas hela det berörda trädet bort i stället för att lämna halverade trädkronor längs vägkanten.
  - Skogsröjning i byar och städer (`terrain.rs`): naturliga träd i skogsbiomer sticker inte längre upp mellan husen inne i en by.
  - Stilpassade inhägnader & befästningar (`Mur / staket / pålar`): stenmurar med tinnar och portvalv (medeltid/borg), spetsiga träpalissader (nordisk), bambupålar (djungel), sandstensmurar (öken) och hamnräcken (kustby).
  - 6 stilar (`Anpassad (Biom)`, `Medeltida`, `Nordisk`, `Kustby`, `Öken`, `Djungel`) med egen 3D-arkitektur samt stilpassade bytillbehör (brunn, marknadsstånd, lyktstolpar, härd & runsten, fyrbåk, oasfontän och tempelhelgedom).
- **Stads- & byförslag i utzoomat läge (`settlement.rs`)**: automatisk terränganalys som föreslår hamnstäder, flodbyar, jordbruksbyar och gruvbyar med namn och motivering i utzoomad kartvy (`scale < 6.0`). Nya genererade landskap befolkas automatiskt med föreslagna byar/städer, och i sidopanelen finns knappen `Bygg alla byförslag` för att bygga ut alla förslag på valfri karta med ett klick.
- **Förbättrad förstapersonsvy (`firstperson.rs`)**: äkta väggnormal-belysning mellan fram- och sidoväggar, skuggning under takfot, sten-/tegel-/gräsdetaljer på ytorna samt mjukare horisontdimma.
- **Naturliga landsvägar mellan byar (`settlement::build_road_network`)**: ny knapp `Bygg vägar mellan byar` i sidopanelen som kopplar samman alla byar via ett minimalt spännträd (MST) och terränganpassad A\*-ruttning från respektive bys befintliga vägutfart/port i rätt riktning (undviker branta stup, vatten och byggnader, med fullt stöd för `Ångra`).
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
