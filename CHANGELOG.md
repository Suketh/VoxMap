# Changelog (Fork)

Alla ändringar i denna fork (`bjornkindstrom/VoxMap`) utöver uppströms `Suketh/VoxMap`.

## [0.3.3-fork] - 2026-11-29

### Ändrat
- Slog ihop uppströms `v0.3.2` och `v0.3.3` (biomer med egna material/träd/strandlinjer, mjukare voxelstränder och flodkrökar i Bellaria samt ambient-ljud) med forkens funktioner.
- Uppdaterade versionsnumret i `Cargo.toml` och appen till `0.3.3-fork`.
- Behöll forkens UI-fokus utan Bellaria-drapering på voxlar, Google Maps-zoom/vinkling samt rundade hörn och 95 % mjuk kustlutning.
- `Base::bellaria()` använder nu den nya import-tolkningen (`import::interpret`) så att inbyggda Bellaria ritas med biomer, träd, grödor, flodkrökar och strandlinjer i voxelvyn.

## [0.3.1-fork] - 2026-11-29

### Ändrat
- Slog ihop uppströms `v0.3.1` (bildimport för PNG/JPEG och synligt versionsnummer) med forkens funktioner.
- Versionsnumret i appen (fönstertitel och verktygsrad) visar nu `-fork`-suffix (`0.3.1-fork`).
- Tog bort Bellarias karttextur från voxelvyn så att voxelvyn enbart använder materialatlasen (UI-fokus i forken; texturer sköts separat).
- Google Maps-liknande navigering: grab/grabbing-muspekare vid panorering, rappare zoom, stöd för nypzoom (`pinch`), dubbelklick som zoomar in mot muspekaren samt sömlös kameravinkling från platt kartvy till 3D-voxelvy vid djupare inzoomning (`6.0..16.0`, och tillbaka vid utzoomning).
- Rundade strandlinjer och mjuk kustlutning i voxelvyn (`world.rs` och `terrain.rs`): hårda 90°-hörn mellan land och vatten rundas av bilinjärt på mikrovoxelnivå, och 95 % av allt vatten får en mjuk sluttning ner mot vattenytan i stället för tvära stup (både vid kartgenerering och i voxelvyn).

### Tillagt sedan tidigare i forken
- Gubbe med förstapersonsvy (`firstperson.rs`), kollision mot hus och kompass.
- Mjuk animerad växling mellan kartvy och voxelvy samt vridbar voxelvy (`Q`/`E` och `Sned`).
- Linux-avsnitt i `README.md`.
