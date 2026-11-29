# Roadmap för VoxMap Fork (`bjornkindstrom/VoxMap`)

Denna roadmap beskriver forkens UI-, navigerings- och innehållsplaner utöver uppströms [ROADMAP.md](ROADMAP.md).  
Fokus i forken ligger på **UI, kamera, platsanalys och levande världskänsla** (materialtexturer sköts uppströms).

---

## Nuläge i `0.3.3-fork`
- Google Maps-liknande panorering/zoom med sömlös övergång från 2D-kartvy till 3D-voxelvy (`6.0..16.0`).
- Avrundade strandlinjer på mikrovoxelnivå och mjuk sluttning mot 95 % av allt vatten.
- Bellaria tolkas med den nya biom- och vegetationsmotorn (träd, skogar, åkrar, flodkrökar, stenar).
- Förstapersonsvy med gubbe, mjuk `Tab`-växling, vridbar voxelvy (`Q`/`E`) och inbyggd `CHANGELOG.md` i appen.

---

## Planerade steg

### 1. Olika stilar på byar och hus
**Mål:** Byar och enskilda byggnader ska kunna ha olika arkitekturstilar och automatiskt anpassa sig till sin biom eller användarens val.

- **Stilmodell i `houses.rs` & `building.rs`:**
  - Definiera `VillageStyle` (t.ex. `Nordisk` / trä & torv/skiffer, `Medeltida` / sten & tegel, `Kustby` / ljusa plankor & bryggor, `Öken` / sandsten & platta tak, `Djungel` / trä på pålar).
  - Koppla varje stil till en palett av vägg-, tak- och detaljmaterial från `Material` utan att ändra atlasens texturformat.
- **UI i `editor.rs` / `house_ui.rs`:**
  - Lägg till en stilväljare i by- och huspanelen samt förvald stil utifrån omgivande `import::Terrain` (t.ex. öken -> `Öken`, kust -> `Kustby`, snö/taiga -> `Nordisk`).
  - Vid placering av en ny by i byverktyget kan användaren välja att placera en komplett liten bykärna (torg/brunn + 3–6 hus i vald stil längs markens lutning) i stället för bara en ensam markör.

### 2. Stads- & byförslag i utzoomat läge
**Mål:** När användaren tittar på kartan i utzoomat läge ska VoxMap föreslå lämpliga platser för byar och städer.

- **Platsanalys (`settlement.rs` / bakgrundsberäkning):**
  - Analysera terrängen i grov skala (`levels[2]` / `levels[3]`):
    - **Hamnstad:** skyddad bukt eller flodmynning nära slätt.
    - **Flodby:** krök eller vadställe längs `Terrain::River` / sjökant.
    - **Jordbruksby:** sammanhängande flack `Crops`/`Plain`-yta.
    - **Gruv-/Bergsby:** foten av `Mountain` eller nära `IronOre`/`CopperOre`/`Coal`.
  - Filtrera så att förslag inte hamnar för nära redan placerade byar (`world.villages`) och rangordna topp 10–15 platser per karta.
- **UI i utzoomad `Kartvy` (`scale < 6.0`):**
  - Visa diskreta, halvgenomskinliga förslagsmarkörer (med ikon/tooltip t.ex. *"Förslag: Hamnstad – skyddad vik"*) som kan slås av/på i kartlager-menyn.
  - Ett klick på ett förslag placerar en by/stad på platsen med passande `VillageStyle` och namnförslag, med fullt stöd för `Ångra`.

### 3. Mer levande bebyggelse: nya hus, brunnar och rekvisita
**Mål:** Göra byar och städer mer varierade och levande i både kartvy och voxelvy.

- **Nya byggnadsmallar i `houses.rs`:**
  - **Husvarianter:** Liten stuga, vinkelhus (L-form), långhus/värdshus med skorsten, smedja med ässja/glöd (kopplas till `ambient.rs`), väderkvarn/torn och marknadsstånd med markis.
  - **By-rekvisita (småobjekt):**
    - **Brunn** (rund/kvadratisk stenkant, vattenspegel och litet tak).
    - **Brygga / pir** som automatiskt sträcker sig ut över vattenkanten.
    - **Torgsten / staty**, **lyktstolpar** och **staket/gärdesgårdar** längs vägar.
- **Procedural byutläggning:**
  - En enkel "Fyll by med hus"-knapp på markerad ort som lägger ut en brunn i mitten, korta grusvägar och 4–8 blandade hus/rekvisita med hänsyn till höjdskillnader och vatten.

### 4. Levande djurliv & natur i rörelse
**Mål:** Lätta, animerade djur som rör sig i världen utan att påverka sparformatet (`.voxmap`) eller göra terrängmeshen tung.

- **Arkitektur i `ambient.rs` (utbyggnad av befintliga `Emitter`):**
  - `ambient.rs` skapar redan tillfälliga effekter (eld, glöd, bränningar) i synliga rutor utan att spara dem. Samma mönster passar perfekt för djur:
  - **Vattenlevande:**
    - **Hoppande fiskar:** små glittrande bågar upp ur sjöar, floder och grunt kustvatten med liten vattenring/plask.
    - **Valar:** långsamma silhuetter och vattenkaskader (blås) i djupt `OpenWater` / hav.
  - **Landlevande per biom:**
    - **Isbjörnar** som vandrar långsamt på `Snow` och nära kall kust.
    - **Hjortar / får** som betar och flyttar sig i små flockar på `Plain` / `Meadow` / skogsbryn.
    - **Fåglar / måsar** som kretsar över skog och kustlinjer (rita som enkla v-formade voxel-/vektorsilhuetter med skugga på marken).
- **Prestanda & UI:**
  - Växla av/på med en enkel kryssruta (*"Djurliv"*) i visningsmenyn.
  - Animera bara djur inom nuvarande synfält (`r`) och pausa/göm dem automatiskt i platt översikt där de blir för små.
