# Teknisk granskning av VoxMap

## Prov av 0.3.6+samverkan den 1 december 2026

**VoxMap fungerar som lokal voxel- och karteditor. Det första hindret för en ny byggare finns i programmets startvärld.** Referensbyn visar sju huvudbyggnader. Husverktygets träfftest kunde välja **0 av 7** som enskilda byggnader. Samma blå smedja blev valbar direkt när provet placerade den från biblioteket. En andra begränsning är byggzoomen i täta Lindeby. Den tredje gäller användningen vid spelbordet, där dagens PNG saknar separata spelar- och spelledaruppgifter. [Prioriterad utvecklingsplan](ROADMAP.md)

### Vad som faktiskt kördes

Provobjektet var den integrerade revisionen `64b9536` och dess Windows-release `0.3.6+samverkan`. Vi använde Master Prompt – Next Generation World Building Studio, alla fyra filerna i katalogen `worldbuilding_reference/` i zip-paketet samt `vox1.jpg` och `vox2.jpg`. Provvärldarna sparades i separata kopior.

| Prov | Resultat | Vad resultatet visar |
| --- | --- | --- |
| Låst releasebygge och ordinarie Rust-tester | Bygget lyckades. 142 av 142 ordinarie tester godkändes. | Bland annat kartimport från PNG/JPEG, två poler och hav, ortnamn, byrecept, vägar runt hinder, ångra/gör om och öppning av äldre projekt från båda grenarna. |
| Specialtester i Windows | 6 av 7 kördes och godkändes. Totalt 148 av 149 tester i Windows-binären. | Fyra riktiga fönsterprov för Naturhamn, Strandbryn, Borgfors-export och byggzoom. Två ytterligare prov mätte CPU-geometri. Det kvarvarande provet behöver en aktiv lokal Ollama med `qwen3.5:4b`; tjänsten och modellen var otillgängliga. De lokala strandverktygen fungerade. |
| Alla sex distribuerade kartor i `assets/` | 6 av 6 öppnades, sparades i ny fil och öppnades igen. | Jämförelse per terrängcell samt av byggceller, husposter, vägar, orter, regioner, ändringar, bokmärken och kamera. De sex äldre exemplaren har inga separata linjevägsposter. Forkens polarkarta med linjeväg och fackla ingår därför också i ordinarie kompatibilitetstest. |
| Husval i startvärlden med en positiv kontroll | 0 av 7 förplacerade hus gav objektträff. Bibliotekets nyplacerade blå smedja gav träff. | Vi körde editorns faktiska träfftest på skärmprojektioner av husens byggceller. Båda smedjorna hade 536 undersökta celler. Bara biblioteksexemplaret hade ett hus-ID. Detta begränsar val, flytt och kopiering av exemplen som hela objekt. |
| Projektets kodkontroller | Formateringskontrollen hittade avvikelser i 5 filer. Strikt Clippy underkände produktbinären med 8 diagnoser. | Bland annat oanvänd kod och funktioner med många parametrar. Windows-jobbet bygger och testar. Formatering och strikt Clippy behöver en egen kontroll innan de används som sammanslagningsvillkor. |

De två extra proven av exempelfiler och husval kördes i en separat kopia av källträdet och ingår inte i siffran 148. För att upprepa husprovet i programmet, starta Referensby, gå till den blå smedjan och använd **Markera** i byggzoom. Placera sedan en blå smedja från biblioteket på ledig mark och försök markera och flytta båda. [Scenbygge](src/reference_map.rs) · [Husverktygets träfftest](src/editor/house_ui.rs) · [Kompatibilitetsprov](src/project/compatibility.rs)

### Vad bilderna visar

| Referens | I den nya exporten från VoxMap | Nästa visuella prov |
| --- | --- | --- |
| `world.png` och `vox2.jpg` | I Floddalen hittar man bron via floden och borgen via bergsryggen. Bergen har tydliga skuggsidor. Den ljusa bergsmassan fyller stora delar av vyn och floden har nästan parallella stränder. I `vox2.jpg` ger den avlägsna ljusa toppen, den mörkare förgrunden och vattenfallet flera läsbara djup. | Bygg en andra bergskam, en böjd biflod och en höjdskillnad för vatten. Jämför samma kamera med och utan dis. [Floddalen i provbygget](docs/provbilder/2026-12-01/Borgfors-floddalen.png) |
| `town.png` och `vox1.jpg` | Gårdsgatan visar läsbart korsvirke, tre tydliga takmaterial och ett marknadsstånd. Den varma kustbyn i `vox1.jpg` får mer variation av tomter, föremål längs vägen och ljus mellan byggnader. | Låt en byggare själv skapa en gatukrök, en marknadsplats och två olikformade gårdar. Verifiera att varje hus går att flytta och att gården går att spara. [Gårdsgatan i provbygget](docs/provbilder/2026-12-01/Borgfors-gardsgatan.png) |
| `forest.png` | Skogsbrynet visar både ljusa lövträd, mörka barrträd och en synlig strand. Likartade avstånd och återkommande kronprofiler ger regelbundna rader i delar av sluttningen. | Bygg ett tätt parti, en glänta och ett glesare bryn med samma pensel. Följ samma glänta från kartvy till trädhöjd. [Skogsbrynet i provbygget](docs/provbilder/2026-12-01/Borgfors-skogen.png) |

### Byggzoom och resursförbrukning

Windows, Intel Core Ultra 9 285K, 63,4 GiB användbart RAM och GeForce RTX 4090. OpenGL använde RTX-kortet. Tre separata releasekörningar mätte 36 uppdateringar per rutt vid 1 920 × 860 px. P95 är bildintervallet som 95 procent av mätvärdena låg på eller under. Intervallen i tabellen visar spannet mellan de tre körningarna. [Fönsterprov](src/editor/native_pan.rs)

| Scen och rörelse | Uppdateringar/s | P95, ms |
| --- | ---: | ---: |
| Borgfors, panorering framåt från skala 165 | 60,0 | 16,94–16,99 |
| Borgfors, zoom in och ut från skala 165 | 45,0–56,7 | 20,70–33,58 |
| Lindeby, panorering framåt från skala 98 | 30,0–49,8 | 24,52–33,69 |
| Lindeby, zoom in och ut från skala 98 | 29,5–30,2 | 40,69–49,95 |

Ett fjärde pass mätte fönsterprocessens högsta observerade arbetsmängd till **230,4 MiB**. I ett separat CPU-prov vid 1 920 × 1 080 tog geometrin för Lindeby **59,69 ms P95** med full ombyggnad och **19,46 ms P95** när cachen återanvändes vid panorering. Zoomens kostnad behöver mätas per delmoment. GPU-tid, VRAM, antal ritanrop och resultat på integrerad grafik återstår. [CPU-prov](src/benchmarks.rs)

### Avstånd till masterpromptens produktmål

| System | Bedömning på denna revision | Underlag och viktigaste lucka |
| --- | --- | --- |
| Terräng, import och generering | Funktionellt men behöver förbättras | Sex höjdverktyg, sjöar, lokala biomer och frökontinenter. Borgfors flod formas genom sjöpenseldrag. Redigerbara bifloder, avrinningsprofil och klimatstyrd omgenerering återstår. [Terräng](src/sculpt.rs) · [Borgfors](src/example.rs) |
| Objekt och bosättningar | Funktionellt men behöver förbättras | 106 val i 6 bibliotekskategorier, byrecept, husflytt och vägverktyg. Referensbyns sju exempelhus och flera rekvisitaföremål behöver kopplas till samma redigeringsflöde. Egna versionshanterade paket återstår. [Förlagor](src/presets.rs) |
| Rendering, kamera och arbetsyta | Funktionellt men behöver förbättras | Kartvy, voxelvy, förstaperson, sparade vyer, sol och dis. Bildproven visar att en plats går att följa mellan skalorna. Kontextinspektör, sparbara arbetsytor och fristående presentation återstår. [Editor](src/editor.rs) |
| Hierarki, interiörer och storvärldar | Kräver arkitekturarbete | Terrängen har flera detaljnivåer. Fröbasen är 1 024 × 768 och importer begränsas till längsta sidan 2 048. Projektet och terrängnivåerna läses till minnet. En byggkolumn har ett sammanhängande höjdintervall. Separat laddade lokaler och oberoende våningar behöver prototyper. [Värld](src/world.rs) · [Kolumner](src/building.rs) · [Import](src/import.rs) |
| Projektsäkerhet | Funktionellt men behöver förbättras | Manuellt sparande skriver till temporär fil och byter sedan målfil. Ångrahistorik och dialog vid vanlig stängning finns. Automatisk återställning efter avbrott är en lucka i koden. [Sparning](src/project.rs) · [Editor](src/editor.rs) |
| Atlas, civilisation och lore | Ofullständigt | Land, region och ort kan namnges. Beständiga orts-/region-ID:n, kulturartiklar, interna länkar och tidslinje återstår. [Atlasmodell](src/atlas.rs) |
| Rollspel och export | Ofullständigt | Ren PNG från den synliga världsvyn med valbara atlasnamn. Spelar-/SL-behörighet per lager, taktiskt rutnät, skalriktig utskrift och verifierad VTT-import återstår. [PNG-export](src/editor/views_ui.rs) |
| Valfri AI | Avgränsad funktion, delvis provad | Förhandsvisning, delgodkännande och ångring av strandförslag fungerade i fönsterproven. Modellstödet har inget nytt godkänt liveprov från denna körning. [Agentprov](src/editor/atlas_tests.rs) |

Bildjämförelsen är en visuell bedömning. En fullständig återuppbyggnad av provscenen från tom karta med en ny användare, en längre arbetssession, verklig kraschåterställning, utskrift och en extern VTT-klient ingick inte i körningen. Dessa prov har egna beslutspunkter i planen.

### Upprepa körningen

På Windows användes Rust 1.100.0 med MSVC. Kör fönsterproven i tur och ordning för att undvika att de konkurrerar om GPU:n. Den rena Windows-exporten skriver till `target/visual-check/`. De daterade körloggarna, bilderna och extraproven finns lokalt i `target/qa-roadmap-20261201/`.

```powershell
cargo +stable-x86_64-pc-windows-msvc build --release --locked
cargo +stable-x86_64-pc-windows-msvc test --release --locked
cargo +stable-x86_64-pc-windows-msvc test --release --locked native_workflow -- --ignored --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --release --locked borgfors_native_exports -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc test --release --locked build_zoom_native_routes -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc test --release --locked camera_route_1080p -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc test --release --locked mesh_timing -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
cargo +stable-x86_64-pc-windows-msvc clippy --release --locked --all-targets -- -D warnings
```

## Tidigare granskning av agentstödet

Strandassistentens arbetsprov omfattar terränganalys i en användarvald polygon, lokal språktolkning med Ollama och godkännande per del. Fiskebyn har två bostäder med gångvägar till bryggfästet. Ett tillkommet skyddsområde eller en blockerad passage kan stoppa hela bygget före första skrivningen. Tester täcker delgodkännande, handredigering av vägar, ångring och sparning. Beständiga länkar till berättelser och ett register för fler specialister återstår. [Arkitektur](ARCHITECTURE.md#strandassistentens-ändringsförslag) · [Prov i Borgfors](USER_GUIDE.md#bygg-en-fiskeby)

## Nuläge vid v0.3.5-texturer, 30 november 2026

Granskningen utgår från `5da14e4`. Arbetsprovet går från import eller frö till redigering, sparad värld och exporterad bild. På Windows gick de 58 ordinarie testerna igenom på denna revision. Det separata OpenGL-provet skapade Borgfors, sparade och öppnade världen och kontrollerade PNG-bilder från båda projektionerna. Tabellen anger vad som går att belägga i dagens editor och vilket steg som saknas för produktvisionen.

| System | Bedömning | Verifierat underlag och återstående gap |
| --- | --- | --- |
| Kartimport och världsgenerering | Funktionellt men behöver förbättras | PNG/JPEG, färgprov, inbäddad bild och äldre generatorvarianter täcks av återläsningsprov. Importen begränsas till 2 048 rutor på längsta sidan. Styrbart klimat och låsta områden för omgenerering återstår. |
| Terräng och vatten | Funktionellt men behöver förbättras | Tester täcker höjning, sänkning, utjämning, terrassering, lokala biomer, sjöar och dragna bergsryggar med ångra. Floddalen har en tydligt rak flodfåra. En redigerbar mittlinje, tillflöden och varierad strandbredd skulle ge större formfrihet. |
| Rendering och visuell identitet | Funktionellt men behöver förbättras | De exporterade närbilderna visar takmaterial, trästomme och skuggor. I översikten skiljer diset bergsryggarna åt, medan lika breda skogsband och återkommande trädsilhuetter gör dalen regelbunden. Voxelgeometri byggs fortfarande på gränssnittstråden. Tema- och kvalitetsprofiler återstår. |
| Kamera och arbetsyta | Funktionellt men behöver förbättras | Kartvy, isometrisk voxelvy, fokus och sparade kameror delar geografiskt läge. Tester driver pekarhändelser för hus, vägar, terräng och atlas. Fri orbit, användardefinierad paneluppsättning och fristående presentationsläge återstår. |
| Hierarki och interiörer | Kräver arkitektonisk förändring | Atlaspolygoner och bokmärken ger geografisk kontext inom samma värld. En byggcell har en sammanhängande kolumn. Separat laddade lokaler och oberoende redigerbara våningar kräver nya representationer och länkar. |
| Bosättningar och byggande | Funktionellt men behöver förbättras | Tester placerar, flyttar och roterar objekt, återställer underlaget och öppnar dem igen. Fri gruppering och terrängstyrd stadsplanering återstår. |
| Asset Studio | Ofullständigt | Biblioteket har namnsökning och roterbar miniatyr från förlagans geometri. Modellerna definieras i Rust. Egna återanvändbara objektpaket, modellimport och versionshantering av användarobjekt saknas. [Tillgångarnas ursprung](ASSET_GUIDELINES.md#ursprung) |
| Atlas, lore och civilisation | Ofullständigt | Ett gränssnittsprov namnger en ort och ritar ett land. Formatet bevarar orter och polygoner. Encyklopedi, tidslinje och beständiga relationer mellan artiklar och platser saknas. |
| Projekt och historik | Funktionellt men behöver förbättras | Atomisk manuell sparning, inbäddat underlag och sessionsbunden ångra/gör om har återläsningsprov. Läsaren hanterar format 1–11. Återställning av osparat arbete efter krasch och strömmad projektläsning återstår. |
| Spelledarläge | Saknas | Kartlager och atlasnamn kan visas i PNG. Spelarkopia, hemliga markörer och fog of war behöver en modell för synlighet som även används vid export. |
| Export | Ofullständigt | Windowsprovet avkodar exporterad PNG och kontrollerar att redigeringsöverlägg försvinner. Bildstorleken följer världsvyn. Valfri upplösning, utskriftsskala och 3D-utbyte återstår. |
| Test, distribution och skalbarhet | Funktionellt men behöver förbättras | Låsta Rustberoenden, Windowsprogram och separata CPU- och OpenGL-prov finns. Grundterräng och översiktsnivåer ligger i RAM. Uppmätt bildtid och minne på integrerad grafik återstår. |
| Lokal AI och plugin-API | Saknas | Kärnan och exemplen kan köras lokalt. Tillägg och redigerbara AI-förslag ligger senare i planen. |

Första åtgärden gäller kamerarörelsen i Floddalen. Den första baslinjekörningen gav 31 uppdateringar/s. Återanvändning av detaljgeometri gav sedan omkring 60 uppdateringar/s i tre jämförande körningar. Båda Windowsprogrammen startade med den spårade Borgfors-filen och stängdes via sina fönster. Alla 58 ordinarie tester och de tre separata mät- och exportproven gick igenom i utvecklingsbygget. Nästa etapp gäller återställning av osparat arbete. [Mätprotokoll](PERFORMANCE.md) · [Fortsatt utveckling](ROADMAP.md)

## Historisk granskning före och under terrängverkstaden

I utvecklingsversion 0.3.6-dev har Borgfors jämförts med referenspaketets dal-, by- och skogsmotiv. Den tidigare rombformade åkertexturen har riktats längs grödornas geometri. Två nya husmodeller ger byn en halmtäckt korsgavel och ett öppet arbetsbås. En genomlysning under takutsprången som syntes i den första Windows-exporten fångas nu av ett regressionstest. Bergens skiktning och atmosfäriska djup är fortfarande en synlig skillnad mot landskapsreferensen. [Närbild](assets/Borgfors-gardsgatan.png) · [Floddalen](assets/Borgfors-floddalen.png)

Utgångspunkten är Windowsversion 0.4.1-dev, commit `6574223`. Granskningen omfattar de spårade källfilerna, byggskriptet, tillgångarna, projektformatet, exempelkartorna och de tidigare användarinstruktionerna. De 32 befintliga testerna passerade i releaseprofil före ändringarna. Bedömningen gäller den lokala editorn och skiljer mellan fungerande arbetsmoment och produktområden som återstår.

| System | Bedömning före terrängverkstaden | Belägg och viktigaste gap |
| --- | --- | --- |
| Import och kartunderlag | Funktionellt men behöver förbättras | Tester öppnar PNG/JPEG, kalibrerar färgprov, sparar, tar bort källbilden och öppnar projektet igen. Högst 2 048 rutor på längsta sidan. Ett färgprov påverkar samma färg över hela bilden. |
| Terräng och vatten | Ofullständigt | Berg och sjöar kan målas, ångras och återställas. Importerade strandprofiler och inlandsvatten testas. Lokal biommålning, sänkning, utjämning och terrassering saknades. |
| Världsgenerator | Funktionellt men behöver förbättras | Olika frön och återläsning av både äldre generator och kontinent med poler täcks av tester. Klimatreglage, hydrologisk generering och låsning av regioner saknas. |
| Grafik och kamera | Funktionellt men behöver förbättras | Två projektioner delar terräng, träfftest och kamerafokus. Kusthamn visar texturer, skuggor och valbar ljusshader. Zoom och panorering bygger om den synliga geometrin. Fri kamera, djupbuffrad scen och kvalitetsprofiler återstår. |
| Flernivåvärld och interiörer | Kräver arkitektonisk förändring | Zoom och detaljnivåer fungerar inom en karta. En byggcell rymmer en sammanhängande stapel. Ett rum under ett redigerbart brospann kräver oberoende höjdintervall, träffytor och ägarskap. Namngivna regioner och inre scener saknas. |
| Objekt och bosättningar | Funktionellt men behöver förbättras | Tester flyttar och vrider byggnader, återställer väg under stånd och sparar bibliotekets nio kustobjekt. Moduler kan målas för hand. Duplicering, egna grupper, stadsdelar och stadsplanering återstår. |
| Asset Studio | Ofullständigt | Inbyggd katalog, materialprover och placeringsförhandsvisning finns. Modellerna skapas i Rust. Import av användarmodeller, egna paket och sökbart bibliotek saknas. |
| Redaktionell arbetsyta | Funktionellt men behöver förbättras | Verktyg, inspektör, minikarta, kortkommandon och kartlager finns. Eguis pekarhändelser används i regressionstester. Outliner, sparade paneluppsättningar och presentation i helskärm återstår. |
| Projekt och historik | Funktionellt men behöver förbättras | Atomisk ersättning, inbäddad kartbild, validering och läsning av v1–8. Ångra/gör om gäller för sessionen. Automatisk återställning, säkerhetskopior och strömmad laddning återstår. |
| Lore och civilisation | Saknas | En by har namn och koordinater. Kulturer, relationer, tidslinjer och geografiskt länkade artiklar kräver egna identiteter och en datamodell. Som funktionell referens kopplar World Anvil samman kartor, artiklar och tidslinjer. [World Anvil](https://www.worldanvil.com/) |
| Spelledarläge och export | Saknas | Projekt kan delas som redigerbara världar. En separat spelarvy, hemliga markörer, utskriftsunderlag och en filtrerad bildexport återstår. |
| Lokal AI och plugin-API | Saknas | Programmet arbetar lokalt. Tilläggsgränssnitt kan utformas när de första konkreta integrationerna behöver dem. |
| Prestandaverifiering och distribution | Ofullständigt | En vy använder ett texturat terrängmesh och Bellarias detaljbilder laddas per synlig ruta. En ombyggnad blockerar gränssnittstråden. Tidigare tester av synlig geometri täcker inte bildtid eller GPU-minne. En Windowsbyggnad finns, men bred hårdvaru- och tillgänglighetstestning återstår. |

## Referensbilder och konstnärliga beslut

I den första referensen ger den böjda vägen, låga staketen, varma taken och avbrotten mellan stånden en läsbar handelsplats även på avstånd. Kusthamns objekt ger silhuetter men lämnar stora enhetliga markytor. En lokal pensel gör det möjligt att rama in byggnader med vegetation och öppna siktlinjer mellan dem.

I den andra referensen leder floden blicken från bron förbi borgen och upp mot vattenfallet. Den ljusa fjärrterrängen skiljer bergskedjan från den mörka förgrunden. VoxMap kan visa terrängrelief och skog, men en fast projektion, en stapel per cell och avsaknaden av fjärrdis begränsar motsvarande komposition. Bildreferenserna har använts för analys. Inga referenspixlar ingår bland programmets material.

### Referenspaketet och arbetsprovet

Jag gick igenom hela katalogen `worldbuilding_reference/`, dess README och de tre PNG-bilderna på 1 400 × 900. Paketet kom in när arbetet med terrängpenseln redan hade börjat. Utvecklingen pausades under genomgången. Bilderna är schematiska studier av ett isometriskt landskap på mörk bakgrund. De delar vattenstråk och färgfamiljer, med olika tyngdpunkt på berg, bebyggelse och vegetation.

| Underlag | Iakttagelse och beslut | Var det kan bedömas |
| --- | --- | --- |
| `images/world.png` | Höjdryggen, skogen och floden delar in landskapet i läsbara områden. En sammanhängande flod i förgrunden och en borg vid korsningen gör det möjligt att hitta samma plats i närbild. | Öppna vyn Floddalen och byt till kartvy. Berg, vatten och byggnader tillhör samma koordinatsystem. |
| `images/town.png` | De varma taken samlar bosättningen på ena stranden. Husens avstånd till vattnet och varandra ger byn sin form. En väg över vattnet behöver synliga landfästen. | Gå till Bron och byn. Fem stugor i två takmaterial, stånd, last, odling och bro går att undersöka i byggzoom. |
| `images/forest.png` | Trädgrupper och öppningar längs sluttningen ger djup. En heldragen grön yta skulle dölja övergången till vatten. | I Skogsbrynet blandas lövkronor, mörk barrskog, strandsten och ljusare grunt vatten. Måla en glänta och gå tillbaka till översikten. |
| `README.md` | Förslaget om en gemensam provscen går att verifiera i den befintliga editorn. Instansierad vegetation, strömning, dockning och autosparande kräver separata arkitektur- och användningsprov. | Borgfors byggs av samma penslar och objekt som användarens kartor. Tre exporter kommer från samma sparade projekt i Windows. |

Ljus och material kommer från den vanliga renderingen med texturatlas, riktad belysning, lokala skuggor och det valbara solljuspasset. Den fasta kameravinkeln och upprepningen i trädkronor och fasader är fortfarande synliga. Vattenfall, dynamiskt ljus, valbara arkitekturstilar och olika årstider återstår. Paketets originalbilder ingår inte i distributionen. [Översikt och exporter](README.md#bygg-en-floddal-i-borgfors)

## Prioritering

Första leveransen förenar lokal biommålning och höjdskulptering. Den löser ett återkommande problem på importerade och genererade kartor och kan använda befintlig ångrahistorik, terrängpyramid och materialrendering. Parallella dataformat för varje verktyg skulle försvåra återläsning och ångra. Fortsatta investeringar i större terrängscener behöver en reproducerbar mätning, medan egna objektpaket och spelledarinnehåll behöver stabila identiteter och tydliga ägargränser. [Prioriterade etapper](ROADMAP.md) · [Prestandaprov](PERFORMANCE.md)
