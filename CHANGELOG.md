# Changelog (Fork)

Alla ändringar i denna fork (`bjornkindstrom/VoxMap`) utöver uppströms `Suketh/VoxMap`.

## [0.3.3-fork] - 2026-11-29

### Tillagt
- **Olika stilar & byggnadstyper på byar och hus (`VillageStyle`, `HouseKind`, `VillageSize`)**:
  - 6 byggnadstyper: `Stuga`, `Långhus`, `Hydda` (runda hyddor med koniskt tak / kupol / pålhydda), `Vinkelhus` (med liten trädgård/gård), `Tornhus` (tvåvånings torn/spira) och `Smedja` (öppen verkstad med glödande ässja).
  - 5 by- & borgstorlekar: `Liten (5)`, `Mellan (10)`, `Stor (18)` (med rundad oval form), `Ringborg` (rund ringmur, vallgrav och fallbroar) samt `Citadell` (hörnbastioner, vallgrav och fallbroar).
  - **Hamnbryggor för kustbyar (`coastal_pier`)**: `Kustby`-byar och hamnstäder nära vatten bygger automatiskt en träpir på pålar ut i vattnet med lastlådor och hamnlyktor.
  - **Borgflaggor & banderoller**: portvalven på `Ringborg` och `Citadell` pryds av höga flaggstänger med stilpassade banderoller.
  - Skogsröjning i byar och städer (`terrain.rs`): naturliga träd i skogsbiomer sticker inte längre upp mellan husen inne i en by.
  - Stilpassade inhägnader & befästningar (`Mur / staket / pålar`): stenmurar med tinnar och portvalv (medeltid/borg), spetsiga träpalissader (nordisk), bambupålar (djungel), sandstensmurar (öken) och hamnräcken (kustby).
  - 6 stilar (`Anpassad (Biom)`, `Medeltida`, `Nordisk`, `Kustby`, `Öken`, `Djungel`) med egen 3D-arkitektur samt stilpassade bytillbehör (brunn, marknadsstånd, lyktstolpar, härd & runsten, fyrbåk, oasfontän och tempelhelgedom).
- **Stads- & byförslag i utzoomat läge (`settlement.rs`)**: automatisk terränganalys som föreslår hamnstäder, flodbyar, jordbruksbyar och gruvbyar med namn och motivering i utzoomad kartvy (`scale < 6.0`). Nya genererade landskap befolkas automatiskt med föreslagna byar/städer, och i sidopanelen finns knappen `Bygg alla byförslag` för att bygga ut alla förslag på valfri karta med ett klick.
- **Tunt lager av drivande moln (`ambient::paint_clouds`)**: mjuka genomskinliga moln med svag markskugga i voxelvy som glider över kartan och tonar bort automatiskt vid djup närbild (`scale >= 42`), med kryssrutan `Moln` i sidopanelen.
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
