# Ändringshistorik

## Strandbryn och Björns byggbibliotek · integrationsbygge 0.3.6

- I byggzoom och gångläge syns nu ängens böjda strån och klöverblad. Under björkar och ekar övergår ängen i mossig skogsmark med löv. Måla en egen äng med **Terräng → Måla biom → Öppen gräsmark**. [Se gräset före och efter i Borgfors](assets/Borgfors-grasmark.jpg)

- I Borgfors växer nu björk längs stranden och gran och ek högre upp på sluttningen. Med biompenseln ställer du in trädslag och täthet eller öppnar en glänta. **Markera → Flytta objekt** flyttar ett enskilt träd med dess krona. Skogsinställningar och flyttade skogsträd sparas i projektformat 17. [Öppna skogsbrynet i Borgfors](USER_GUIDE.md#börja-i-den-färdiga-världen)

- Berg visar nu sammanhängande lager och sprickor i dalvyn. Vid husen framträder grästuvor, stråknippen, enskilda takpannor och skiftningen från strandbotten till djupare vatten. Gångläget använder samma materialatlas för bland annat blyglas, bark och grus. [Jämför samma tre utsikter före och efter](assets/Borgfors-materialdjup.jpg)
- Ändringar i både nya och tidigare sparade kartor får lokala återställningskopior. Efter ett avbrott kan du öppna en kopia, fortsätta bygga och välja var du vill spara världen. [Återställ osparat arbete](USER_GUIDE.md#återställ-osparat-arbete)
- I nya Referensbyar kan du markera, flytta och vrida alla sju huvudhus. Husen följer med vid ångring och sparning. [Prova den blå smedjan](USER_GUIDE.md#flytta-smedjan-i-referensbyn)
- I samma värld går det att planera ett strandbryn, bygga byar efter lokala stilrecept och placera Björns nya träd, byggnader, båtar och facklor.
- Projektformat 16 sparar linjevägar och identifierar de nya karttolkningarna så att samma terräng återskapas när kartan öppnas igen.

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

## Björns ändringshistorik

## [Unreleased]

### Tillagt
### Ändrat
- **Mjukare zoomövergång mellan karta och voxelvy (`editor.rs`)**: breddade lutningsintervallet (`ZOOM_TILT_START = 4.5` till `ZOOM_TILT_END = 22.0`), lät kartdraperingen tona ut mjukt över `scale = 12..34` och inkluderade `lod = 1` (`1..=4`) så att draperingen inte längre slår av tvärt vid `scale ≈ 20.8`.
- **Ritbara och flyttbara facklor samt 52 nya assets (`more_assets.rs`, `building.rs`, `presets.rs`, `reference_caves.rs`)**:
  - Nytt penselverktyg **`Fackla` (`Brush::Torch`)** för att rita/måla ut rader av facklor direkt på kartan, samt `Preset::Torch` och `Preset::Brazier` som flyttbara, kopierbara och raderbara objekt (gränsfacklorna på startkartan använder nu `Preset::Torch`).
  - 52 nya assets fördelade över samtliga 6 kategorier (t.ex. vattenkvarn, klockstapel, timmerlada, härbre, stadsport, rådhus, apotek, gruvhiss, stenbrott, isgrotta, gran, tall, tårpil, höstlönn, bärbuske, pumpaland, runaltare, domarring, rauk, fiskebåt, eka, hamnkran och liten hamnfyr).
- **4 varianter av stentorn & borttagning av assets (`presets.rs`, `houses.rs`, `house_ui.rs`, `build_ui.rs`, `editor.rs`)**:
  - Nya `Preset`-varianter: *Runt vakttorn*, *Fyrkantigt stentorn* (med fyrfat), *Tornruin* och *Klock- & stentorn*.
  - Borttagning av markerade byggnader/assets (`World::delete_house`) via `Delete`/`Backspace`, knappen **"🗑 Ta bort"** i inspektorn eller högerklicksmenyn (med fullt ångrastöd).
- **Ritbara broar med start och mål (`Brush::Bridge`, `building::bridge_line`)**: nytt byggverktyg *Bro* (både i byggpanelen och via *"🌉 Rita bro härifrån"* i högerklicksmenyn) där man klickar ut start- och slutpunkt för att spänna en välvd träbro med räcken och bropelare över vatten eller dalar.
- **Klickbara Presets, högerklicksmeny med slumpning/ångra och automatisk kartbefolkning (`presets.rs`, `build_ui.rs`, `editor.rs`, `settlement.rs`)**:
  - 32 nya klickbara `Preset`-objekt i byggmenyn (referenshusen, bageri, värdshus, stubbkvarn, växthus, kapell, gruvor med vagnar, grottöppningar, passfästning, lägereld, vårdkase samt torg-/gårdsdetaljer).
  - **Högerklicksmeny** på kartan (och knappar i byggpanelen) med **🎲 Slumpa byggnad/grotta/detalj här**, **🎲 Slumpa stil på senaste**, **↩ Ångra senaste** samt **✨ Befolka hela kartan** (`settlement::populate_map`).
- **Testkarta med 45+ mysiga byggnader, berg, grottor, gruvor, bergsslott & ljus/mörker-zon (`reference_map.rs`, `reference_assets.rs`, `reference_caves.rs`, `Scene::ReferenceMap`, `--referens`)**: en `48×32`-karta där vänstra halvan har dagsljus (de 7 referenshusen, 28 by-assets, soligt bergsslott och skogsgrotta) och högra halvan har nattmörker (`World::night_after_x`, `Sunlight`) med skulpterade berg, bergsslott byggt in i klippan, passfästning, gruvor med räls och malmvagnar, tre typer av grottöppningar, lägereldar och vårdkase. Appen startar med denna karta som standard när inget argument anges.
- **Naturlig eld med värme och ljus (`ambient.rs`, `sunlight.rs`)**: ersätter de stela trianglarna och hårda ljuscirklarna med en mjuk partikelsvärm av stigande glöd- och gnistpartiklar samt äkta mjukt GLSL-eldljus (`exp(-d²)`) som belyser omgivande 3D-terräng och byggnader i mörkerzonen. Mörkerzonen och fackelljuset fungerar nu även vid hög inzoomning (`cam.scale >= 90`) så att det förblir mörkt och enbart facklor/eldar lyser upp sin omgivning.

- **Byarnas gator som väglinjer**: när en by placeras blir huvudgatan, tvärgatorna och stigarna till husen väglinjer (`building::village_streets`). Byarna syns därför som rena gatunät på kartan, precis som landsvägarna. Ett ångrasteg tar bort både hus och gator (`Command::Batch`).

- **Stilpaket per biom (`style.rs`, `BiomeStyle`)**: husens palett, byns träd och "värmen" samlas i ett paket per bystil. Den tempererade stilen är den först utformade och fungerar som mall för de andra. `house_with_kind` och byarnas grönska läser nu sina material ur paketet.
- **Liv i byarna (`ambient::village_life`)**, styrt av stilpaketet och synligt i byzoom:
  - Rök ur skorstenarna. Skorstenen hittas som den högsta murade pelaren som sticker upp över taket, och den fungerar både för forkens hus och för upstreams förlagor.
  - Varmt sken kring lyktor och ässjor. Enskilda lågor syntes tidigare inte alls, eftersom de försvann i den sammanslagna detaljnivån.
  - Bybor som promenerar på gatorna, med klädfärger efter byns stil. De går bara där det ligger grus och bara där hela promenaden syns, så de hamnar aldrig på tak eller bakom hus.

- **Fasader finare än byggcellen (`Prism::face_part`)**: husväggar kan nu delas upp i sidled och inte bara i höjdled. Fönster får karm där de slutar, mittspröjs och ljust fönsterbleck. Dörrar får plankfogar och karm. Putsväggar intill ett fönster får målade fönsterluckor i en kulör per hus. Takutsprång räknas inte som något som skymmer, så detaljerna syns även under upstreams halmtak. Syns tydligast från gatuzoom upp till maxzoom (lekplatsbild `4b-gata-max.png`).

- **Byar efter recept: ingen by är den andra lik (`village.rs`)**. Små, mellanstora och stora byar byggs av ett recept som ett frö från byns läge styr. Att vrida verktyget ger en ny variant på samma plats, och statusraden visar vad som byggdes, till exempel "Korsby med kyrka · 212°".
  - Form: gatby längs en lätt böjd huvudgata, korsby, ängby runt en grön plan, eller en oregelbunden klunga.
  - Fri vinkel: gatorna är väglinjer i godtycklig riktning, och husen vänds mot sin gata i närmaste kvartsvarv.
  - Landmärke efter stilpaketet: kyrka med torn och kyrkogård, kapell med klockgavel, brunn, fontän, torg med stånd, majstång, staty, damm med vass, stor ek med bänkar, härd, runsten, fyrbåk eller helgedom.
  - Hus: forkens hustyper blandas med upstreams korsvirkeshall och smedja, med varierande avstånd och tak.
  - Gårdar: kålgård med flätat staket, vedtrave, höstack, kärra, tunnor, bänk, lykta och blomrabatt.
  - Stigar från varje dörr till närmaste gata, och broar med räcken där en gata korsar vatten.
  - Inhägnaden följer byns faktiska form, med grindar där gatorna går ut: stenmur, palissad, sandstensmur, bamburör eller flätat staket efter stil. Utkantsträden står utanför.
  - Hus och gårdar hamnar bara på torr mark som inte redan är bebyggd. Borgarna och de enkla byarna behåller sina mallar.
- Lekplatsen har nya scener: `byar` (sex byar sida vid sida) och `forlagor` (alla landmärken och all gårdsrekvisita).

### Ändrat
- **Inget hack vid panorering**: det fina kartlagret och den draperade voxelmarken byggs om i bakgrunden (`fine::Builder`). Gränssnittstråden läser bara världen, parallellt, på 0,4–3 ms i vanlig mellanzoom och högst ~22 ms långt ut. Tidigare tog det 35–120 ms. Städning och texlar görs i en egen tråd medan det förra fönstret visas. Det första fönstret och PNG-exporter byggs direkt, så att bilderna blir deterministiska.

## [0.3.6-fork] - 2026-11-30

Första steget i forkens egen väg: valfri 2D-karta ska bli en levande 3D-värld, med rena vägar som på en vägkarta utzoomat och mer detalj ju närmare man kommer. Forken följer inte längre uppströms automatiskt, och ändringar därifrån plockas in selektivt.

### Tillagt
### Ändrat
- **Mjukare zoomövergång mellan karta och voxelvy (`editor.rs`)**: breddade lutningsintervallet (`ZOOM_TILT_START = 4.5` till `ZOOM_TILT_END = 22.0`), lät kartdraperingen tona ut mjukt över `scale = 12..34` och inkluderade `lod = 1` (`1..=4`) så att draperingen inte längre slår av tvärt vid `scale ≈ 20.8`.
- **Ritbara och flyttbara facklor samt 52 nya assets (`more_assets.rs`, `building.rs`, `presets.rs`, `reference_caves.rs`)**:
  - Nytt penselverktyg **`Fackla` (`Brush::Torch`)** för att rita/måla ut rader av facklor direkt på kartan, samt `Preset::Torch` och `Preset::Brazier` som flyttbara, kopierbara och raderbara objekt (gränsfacklorna på startkartan använder nu `Preset::Torch`).
  - 52 nya assets fördelade över samtliga 6 kategorier (t.ex. vattenkvarn, klockstapel, timmerlada, härbre, stadsport, rådhus, apotek, gruvhiss, stenbrott, isgrotta, gran, tall, tårpil, höstlönn, bärbuske, pumpaland, runaltare, domarring, rauk, fiskebåt, eka, hamnkran och liten hamnfyr).
- **4 varianter av stentorn & borttagning av assets (`presets.rs`, `houses.rs`, `house_ui.rs`, `build_ui.rs`, `editor.rs`)**:
  - Nya `Preset`-varianter: *Runt vakttorn*, *Fyrkantigt stentorn* (med fyrfat), *Tornruin* och *Klock- & stentorn*.
  - Borttagning av markerade byggnader/assets (`World::delete_house`) via `Delete`/`Backspace`, knappen **"🗑 Ta bort"** i inspektorn eller högerklicksmenyn (med fullt ångrastöd).
- **Ritbara broar med start och mål (`Brush::Bridge`, `building::bridge_line`)**: nytt byggverktyg *Bro* (både i byggpanelen och via *"🌉 Rita bro härifrån"* i högerklicksmenyn) där man klickar ut start- och slutpunkt för att spänna en välvd träbro med räcken och bropelare över vatten eller dalar.
- **Klickbara Presets, högerklicksmeny med slumpning/ångra och automatisk kartbefolkning (`presets.rs`, `build_ui.rs`, `editor.rs`, `settlement.rs`)**:
  - 32 nya klickbara `Preset`-objekt i byggmenyn (referenshusen, bageri, värdshus, stubbkvarn, växthus, kapell, gruvor med vagnar, grottöppningar, passfästning, lägereld, vårdkase samt torg-/gårdsdetaljer).
  - **Högerklicksmeny** på kartan (och knappar i byggpanelen) med **🎲 Slumpa byggnad/grotta/detalj här**, **🎲 Slumpa stil på senaste**, **↩ Ångra senaste** samt **✨ Befolka hela kartan** (`settlement::populate_map`).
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

### Tillagt
### Ändrat
- **Mjukare zoomövergång mellan karta och voxelvy (`editor.rs`)**: breddade lutningsintervallet (`ZOOM_TILT_START = 4.5` till `ZOOM_TILT_END = 22.0`), lät kartdraperingen tona ut mjukt över `scale = 12..34` och inkluderade `lod = 1` (`1..=4`) så att draperingen inte längre slår av tvärt vid `scale ≈ 20.8`.
- **Ritbara och flyttbara facklor samt 52 nya assets (`more_assets.rs`, `building.rs`, `presets.rs`, `reference_caves.rs`)**:
  - Nytt penselverktyg **`Fackla` (`Brush::Torch`)** för att rita/måla ut rader av facklor direkt på kartan, samt `Preset::Torch` och `Preset::Brazier` som flyttbara, kopierbara och raderbara objekt (gränsfacklorna på startkartan använder nu `Preset::Torch`).
  - 52 nya assets fördelade över samtliga 6 kategorier (t.ex. vattenkvarn, klockstapel, timmerlada, härbre, stadsport, rådhus, apotek, gruvhiss, stenbrott, isgrotta, gran, tall, tårpil, höstlönn, bärbuske, pumpaland, runaltare, domarring, rauk, fiskebåt, eka, hamnkran och liten hamnfyr).
- **4 varianter av stentorn & borttagning av assets (`presets.rs`, `houses.rs`, `house_ui.rs`, `build_ui.rs`, `editor.rs`)**:
  - Nya `Preset`-varianter: *Runt vakttorn*, *Fyrkantigt stentorn* (med fyrfat), *Tornruin* och *Klock- & stentorn*.
  - Borttagning av markerade byggnader/assets (`World::delete_house`) via `Delete`/`Backspace`, knappen **"🗑 Ta bort"** i inspektorn eller högerklicksmenyn (med fullt ångrastöd).
- **Ritbara broar med start och mål (`Brush::Bridge`, `building::bridge_line`)**: nytt byggverktyg *Bro* (både i byggpanelen och via *"🌉 Rita bro härifrån"* i högerklicksmenyn) där man klickar ut start- och slutpunkt för att spänna en välvd träbro med räcken och bropelare över vatten eller dalar.
- **Klickbara Presets, högerklicksmeny med slumpning/ångra och automatisk kartbefolkning (`presets.rs`, `build_ui.rs`, `editor.rs`, `settlement.rs`)**:
  - 32 nya klickbara `Preset`-objekt i byggmenyn (referenshusen, bageri, värdshus, stubbkvarn, växthus, kapell, gruvor med vagnar, grottöppningar, passfästning, lägereld, vårdkase samt torg-/gårdsdetaljer).
  - **Högerklicksmeny** på kartan (och knappar i byggpanelen) med **🎲 Slumpa byggnad/grotta/detalj här**, **🎲 Slumpa stil på senaste**, **↩ Ångra senaste** samt **✨ Befolka hela kartan** (`settlement::populate_map`). & Ändrat
- Slog ihop uppströms `v0.3.5` och `v0.3.5-texturer` (`Texturer från kontinent till byggzoom`, `Atlas och geografiska namn`, `Borgfors`, `Kustvärldar` m.m.) med forkens funktioner:
  - Regionala materialfamiljer och mikrotexturer från kontinentvy till byggzoom, bergsryggar (`Forma mark → Bergsrygg`), solljus, dis i fjärran och snabbare panorering i byggzoom (`PanCache`).
  - Sökbar `Atlas` för namn på värld, orter och geografiska områden samt utökat objektbibliotek (15 förlagor med roterbar miniatyr, marknadsstånd med tygtak, pilflätning).
  - Behöll forkens egna funktioner: Google Maps-liknande zoom/panorering, sömlös kameravinkling, vridbar voxelvy (`Q`/`E` och `Snett`), `Gubbe` med förstapersonsvy, bystilar/byggnadstyper/borgstorlekar (`Ringborg`, `Citadell` med borgflaggor & hamnbryggor), byförslag, landsvägar mellan byar, rörligt djurliv, inbyggda exempelkartor (`assets/maps/`) och skogsröjning i byar/vid vägbygge.
- Versionsnumret i `Cargo.toml`, fönstertiteln och verktygsraden uppdaterat till `0.3.5-fork`.

## [0.3.3-fork] - 2026-11-29

### Tillagt
### Ändrat
- **Mjukare zoomövergång mellan karta och voxelvy (`editor.rs`)**: breddade lutningsintervallet (`ZOOM_TILT_START = 4.5` till `ZOOM_TILT_END = 22.0`), lät kartdraperingen tona ut mjukt över `scale = 12..34` och inkluderade `lod = 1` (`1..=4`) så att draperingen inte längre slår av tvärt vid `scale ≈ 20.8`.
- **Ritbara och flyttbara facklor samt 52 nya assets (`more_assets.rs`, `building.rs`, `presets.rs`, `reference_caves.rs`)**:
  - Nytt penselverktyg **`Fackla` (`Brush::Torch`)** för att rita/måla ut rader av facklor direkt på kartan, samt `Preset::Torch` och `Preset::Brazier` som flyttbara, kopierbara och raderbara objekt (gränsfacklorna på startkartan använder nu `Preset::Torch`).
  - 52 nya assets fördelade över samtliga 6 kategorier (t.ex. vattenkvarn, klockstapel, timmerlada, härbre, stadsport, rådhus, apotek, gruvhiss, stenbrott, isgrotta, gran, tall, tårpil, höstlönn, bärbuske, pumpaland, runaltare, domarring, rauk, fiskebåt, eka, hamnkran och liten hamnfyr).
- **4 varianter av stentorn & borttagning av assets (`presets.rs`, `houses.rs`, `house_ui.rs`, `build_ui.rs`, `editor.rs`)**:
  - Nya `Preset`-varianter: *Runt vakttorn*, *Fyrkantigt stentorn* (med fyrfat), *Tornruin* och *Klock- & stentorn*.
  - Borttagning av markerade byggnader/assets (`World::delete_house`) via `Delete`/`Backspace`, knappen **"🗑 Ta bort"** i inspektorn eller högerklicksmenyn (med fullt ångrastöd).
- **Ritbara broar med start och mål (`Brush::Bridge`, `building::bridge_line`)**: nytt byggverktyg *Bro* (både i byggpanelen och via *"🌉 Rita bro härifrån"* i högerklicksmenyn) där man klickar ut start- och slutpunkt för att spänna en välvd träbro med räcken och bropelare över vatten eller dalar.
- **Klickbara Presets, högerklicksmeny med slumpning/ångra och automatisk kartbefolkning (`presets.rs`, `build_ui.rs`, `editor.rs`, `settlement.rs`)**:
  - 32 nya klickbara `Preset`-objekt i byggmenyn (referenshusen, bageri, värdshus, stubbkvarn, växthus, kapell, gruvor med vagnar, grottöppningar, passfästning, lägereld, vårdkase samt torg-/gårdsdetaljer).
  - **Högerklicksmeny** på kartan (och knappar i byggpanelen) med **🎲 Slumpa byggnad/grotta/detalj här**, **🎲 Slumpa stil på senaste**, **↩ Ångra senaste** samt **✨ Befolka hela kartan** (`settlement::populate_map`).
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
