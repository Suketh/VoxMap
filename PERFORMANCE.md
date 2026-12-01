# Prestanda och provscener

## Skogsbrynet i byggzoom

Tre körningar per version i det vanliga Windowsfönstret på GeForce RTX 4090, med 1 920 × 860 pixlars rityta. Varje mätvärde är medianen av körningarnas P95 vid zoom in och ut. Alla versioner öppnade samma sparade Borgfors från materialgrenen. [Jämför skogsbrynet från samma kamera](assets/Borgfors-skogsbryn.jpg)

| Zoomrutt | Före skogsarbetet | Med redigerbar skog | Med redigerbar skog och återanvända skuggor |
| --- | ---: | ---: | ---: |
| Borgfors, Gårdsgatan | 17,28 ms | 17,12 ms | 16,98 ms |
| Lindeby, tät bebyggelse | 34,37 ms | 35,20 ms | 33,87 ms |

Lindebys tre slutvärden var 33,60, 34,04 och 33,87 ms. Riktmärket för Lindeby är 33,3 ms. I byggzoom sparar editorn skuggan vid marken och ovanpå objekt i ett utsnitt på högst 2 MiB. När vyn flyttas återanvänds värden från den överlappande ytan. Ett separat prov jämför hörn, färger, texturkoordinater och index mot en full omritning. PNG-exporterna från Borgfors gav samma filer med och utan denna återanvändning.

Windows upptäckte även Intel Graphics. När provprocessen startades med energisparande GPU-val rapporterade OpenGL fortfarande RTX 4090. Ett mätvärde från integrerad grafik återstår.

## Materialdjup i Borgfors och Lindeby

Tre körningar per version i Windowseditorn på GeForce RTX 4090, releaseprofil med låsta beroenden och 1 920 × 860 pixlars rityta. Tabellen visar medianen av körningarnas P95 för samma rörelse in och ut i byggzoom. [Bilder från samma kameravinklar](assets/Borgfors-materialdjup.jpg)

| Zoomrutt | Före | Med nya material och skuggor |
| --- | ---: | ---: |
| Borgfors, Gårdsgatan | 20,62 ms | 17,49 ms |
| Lindeby, tät bebyggelse | 41,13 ms | 33,30 ms |

Lindebys tre nya P95-värden var 33,30, 33,72 och 33,22 ms. Editorn återanvänder texturkoordinater längs kanterna på byggmaterialen och hoppar över materialberäkningen för mark som täcks helt av en byggnad. Kör om rutterna med `cargo test --release --locked build_zoom_native_routes -- --ignored --nocapture --test-threads=1`. Integrerad grafik återstår att mäta.

Gångläget läser samma material som voxelvyn ur en gemensam, förfiltrerad kopia på cirka 2,6 MiB. I Lindebys gångprov vid 480 × 270 pixlar tog en bild 20,01 ms före ändringen och 20,62 ms i slutbygget (median av fem mätningar per version på Core Ultra 9 285K). GPU-atlasen ligger kvar på 1 280 × 2 048 pixlar.

## Områdesanalys och fiskeläge

På samma Windowsdator lästes en konkav Borgforsregion på 64 × 64 terrängrutor med 128 hörn elva gånger i releasebygget. Räkningen av land, vatten och strandnära land tog 1,40 ms i median och högst 2,10 ms i den körningen. Panelen använder samma resultat tills markeringen eller världen ändras. Upprepa med `cargo test --release --locked full_size_concave_survey_with_128_vertices -- --nocapture`.

Fiskelägets sökning delar upp arbetet över bildrutor. Den kontrollerar tidsbudgeten på 3 ms mellan kandidater. En enskild kandidat kan ta längre tid. Det separata editorprovet mäter tiden från ett fritextuppdrag till färdig förhandsvisning, inklusive modellens svarstid. Kör det med `cargo test --release --locked shoreline_request_through_the_editor_with_ollama -- --ignored --nocapture` när lokal Ollama är igång. [Test av områdesanalysen](src/shore/survey.rs) · [Platsval för fiskeläget](src/shore/fishing.rs)

På den östra stranden i Borgfors tog uppdraget *Bygg en fiskeby med bostäder och gångvägar till bryggan* 2,98 s från knapptryckning till förhandsvisning i ett enskilt releaseprov. Markeringen var 30 × 20 terrängrutor. Den lokala modellen `qwen3.5:4b` var redan laddad efter fyra tidigare uppdrag. Mätningen omfattar modellsvaret, platssökningen och editorprovets bildrutor. [Editorprovet](src/editor/atlas_tests.rs)

## Panorering efter v0.3.5-texturer, 30 november 2026

På Windows 11 Pro (26300), Core i7-12700F, 31,8 GiB RAM och GeForce RTX 3070 kördes `borgfors_native_exports` växelvis tre gånger vardera på `5da14e4` och utvecklingsbygget. Båda byggdes med Rust 1.99.1, MSVC och `--release --locked`. I **Floddalen** flyttas kameran tio skärmpunkter per steg i skala 22,5. Världsvyn var 1 068 × 700 pixlar vid 100 % skärmskala.

| Mått | Publicerad källkod | Utvecklingsbygge |
| --- | ---: | ---: |
| Uppdateringar/s, tre körningar | 30,2 / 28,8 / 26,4 | 59,3 / 60,6 / 60,6 |
| Medianintervall mellan uppdateringar | 33,98 ms | 16,65 ms |
| P95 för intervallet | 39,37 ms | 17,01 ms |
| Processens maximala arbetsmängd under hela exportprovet | 187,1 MiB | 191,6 MiB |

Tidsmåtten sammanfattar 32 intervall per körning. Tabellen visar medianen av de tre körningarnas respektive median, P95 och minnestopp. Minnesprovet läste Windowsprocessens högsta arbetsmängd var 60:e ms. Det omfattar även projektläsning och PNG-export. GPU-minne och integrerad grafik återstår att mäta på denna version.

I det separata CPU-provet vid 1 920 × 1 080 tog Floddalens geometri i samma utvecklingsbygge 60,82 ms i median vid full ombyggnad och 14,22 ms med återanvändning. Båda vägarna gav i snitt 298 425 trianglar. Första bilden med tom cache tog 61,43 ms. Ett annat kvarvarande tungt moment är kontinuerlig zoom i Lindeby, där Windowsprovet gav 31,9 uppdateringar/s vid 1 688 × 860.

En ändring av avrundningen gör att geometrin kan jämföras exakt mellan nyberäknade och återanvända kolumner. I PNG-provet var alla 747 600 pixlar i Floddalen identiska efter återgång till samma vy. Vid jämförelse med den publicerade källkodens export skilde 6 pixlar mer än tre färgsteg i någon kanal. [Test av geometri och ångring](src/editor/pan_tests.rs) · [Kommandon för mätproven](#kör-om-proven)

## Tidigare mätmiljö

Mätningarna nedan gjordes lokalt på Windows 11 Home, bygge 26300, med Intel Core Ultra 9 285K, 63,4 GiB systemminne rapporterat av Windows och GeForce RTX 4090. OpenGL rapporterade NVIDIA GeForce RTX 4090/PCIe/SSE2. Rustprogrammet byggdes i releaseprofil med den låsta beroendefilen och MSVC för x86-64.

## Texturuppdateringen av 0.3.5

Ett Windowsprov följer en tomt på Gårdsgatan vid skalorna 0,85, 5,2, 20 och 165 i både kartvy och voxelvy. Två extra exporter vid 10,35 och 10,45 ligger på varsin sida om bytet av detaljnivå. Provet jämför medelfärgen i 12 × 8 fält i bildens centrala hälft och tar den största ändringen bland färgkanalerna i varje fält. Jämfört med `1670f1e` sjönk ändringen från 17,8 till 1,7 av 255 i kartvyn och från 12,3 till 3,1 i voxelvyn. [Exportsvitens fyra skalor](assets/Borgfors-materialskalor.jpg)

| Kamerarörelse i Windows | Före, uppdateringar/s | Texturuppdatering, uppdateringar/s |
| --- | ---: | ---: |
| Region, kartvy, 1 068 × 700 | 59,9 | 60,0 |
| Region, voxelvy, 1 068 × 700 | 60,0 | 60,0 |
| Floddalen, panorering, 1 068 × 700 | 37,6 | 35,9 |
| Gårdsgatan, panorering, 1 920 × 860 | 60,0 | 60,0 |
| Gårdsgatan, zoom, 1 920 × 860 | 59,0 | 58,7 |
| Lindeby, panorering, 1 920 × 860 | 56,1 | 54,1 |
| Lindeby, zoom, 1 920 × 860 | 32,7 | 31,7 |

Byggrutterna använder samma sparade Borgfors eller samma Lindeby-recept. Före-värdena för byggzoom är medianen av tre körningar, efter-värdena kommer från slutprovet. Regionerna och Floddalen mättes i en körning per version. För att begränsa mängden geometri i byggzoom utelämnas markytor helt täckta av slutna byggkolumner. Med de nya materialen gav Gårdsgatan 154 104 trianglar i CPU-provet jämfört med tidigare 163 964, och Lindeby gick från 296 239 till 288 637. Atlasen för närmaterial är fortfarande 1 280 × 2 048 pixlar. De filtrerade regionala tonerna använder cirka 853 KiB delat CPU-minne. Integrerad grafik har ännu inte mätts.

## Byggzoom före texturuppdateringen, 0.3.6-dev

Samma sparade Borgfors från `b56c46c` öppnades före och efter ändringen. Lindeby genererades med samma scenrecept. Provet flyttar kameran i den vanliga OpenGL-editorn med en världsyta på 1 920 × 860 pixlar och mäter 36 intervall per kamerarörelse efter uppvärmning. Gårdsgatan börjar i skala 165 och Lindeby i 98. Varje zoomrutt går in och ut under förflyttning.

| Rörelse | Uppdateringar/s före → efter | Median före → efter | P95 före → efter |
| --- | ---: | ---: | ---: |
| Gårdsgatan, panorering framåt | 28,8 → 60,0 | 34,81 → 16,66 ms | 36,86 → 16,94 ms |
| Gårdsgatan, zoom | 34,1 → 59,3 | 28,54 → 16,72 ms | 33,81 → 19,50 ms |
| Lindeby, panorering framåt | 19,3 → 55,3 | 51,51 → 16,82 ms | 53,50 → 20,43 ms |
| Lindeby, zoom | 22,6 → 33,0 | 44,24 → 30,58 ms | 50,96 → 36,00 ms |

Geometrin för synliga byggceller kan återanvändas mellan panoreringens steg. Kamerans skala avgör när ytorna behöver ritas om från terrängproverna. Ett separat prov längs samma rutter gav en maximal arbetsmängd i Windowsprocessen på 198,9 MiB före och 228,8 MiB efter ändringen. Prestandan på integrerad grafik och ändringen av VRAM-förbrukning är ännu omätta.

I den nya, bredare **Floddalen** med tre bergsryggar, solljus och dis gav 32 uppdateringsintervall i Windowseditorn **36,3 uppdateringar/s**, median **27,54 ms** och P95 **28,62 ms** vid 1 068 × 700 pixlar och skala 22,5. Bergsöversikten använder en grövre detaljnivå än byggzoomen.

I det separata CPU-provet vid 1 920 × 1 080 kostade en första vy av den nya Gårdsgatan 34,02 ms. Efter uppvärmning tog panoreringen 5,63 ms i median, jämfört med 33,84 ms för full ombyggnad av samma 163 964 trianglar. Motsvarande tider i Lindeby var 52,60 ms vid första vyn, därefter 13,06 respektive 51,83 ms för 296 239 trianglar. Ljuspass, uppladdning och fönsterhantering ingår i Windowsprovet ovan.

## Tidigare mätningar vid panorering

### Gårdsgatan före bergsuppdateringen

På datorn ovan gav den paketerade Borgfors-scenen följande resultat i CPU-provet. Varje rad omfattar 32 uppmätta ombyggnader av terrängens geometri efter uppvärmning.

| Kamera, 1 920 × 1 080 | Median | P95 | Trianglar per vy i medeltal |
| --- | ---: | ---: | ---: |
| Borgfors, Floddalen | 28,88 ms | 29,73 ms | 181 053 |
| Borgfors, Gårdsgatan | 33,64 ms | 34,50 ms | 158 368 |
| Kusthamn | 26,00 ms | 28,39 ms | 186 625 |
| Lindeby | 52,02 ms | 54,10 ms | 296 239 |
| Bellaria, hela kontinenten | 2,80 ms | 3,44 ms | 52 322 |

I det separata Windowsprovet vid 1 068 × 700, skala 30,5, gav panoreringen i Floddalen 59,5 uppdateringar/s i medeltal, median 16,69 ms och P95 18,02 ms. En isolerad jämförelse av skuggberäkningen längs samma sorts kamerarutt gav cirka 23 procent kortare tid för CPU-geometrin. Renderaren hämtar färre grannrutor och återanvänder strålstegen. Geometrins index, positioner, UV och färger var identiska i jämförelsen. VRAM och resultat på integrerad grafik har inte mätts för denna version.

### Tidigare mätning i terrängverkstaden

Provet flyttar kameran tio skärmpunkter per steg i en världsvy på 1 920 × 1 080. Efter tre uppvärmningssteg mäts 32 kompletta anrop till `terrain::mesh`. Tabellen anger CPU-tid samt genomsnittligt antal trianglar som skickas vidare per vy. Fönsterhantering, ljuspass, uppladdning och skärmens synkronisering ligger utanför det här provet.

| Scen | Median före → efter | P95 före → efter | Trianglar före → efter |
| --- | ---: | ---: | ---: |
| Kusthamn, tät närbild | 36,85 → 30,53 ms | 37,64 → 31,28 ms | 258 593 → 185 375 |
| Lindeby, tät bebyggelse | 74,70 → 61,16 ms | 76,63 → 62,63 ms | 420 760 → 294 013 |
| Bellaria, hela kontinenten | 2,61 → 2,67 ms | 3,18 → 2,78 ms | 52 322 → 52 322 |

Baslinjen är commit `6574223` med samma mätkod. Den lägre triangelsumman i byggvyerna erhålls genom att avgränsa geometri nedanför fönstret även när tak och trädkronor kan skjuta upp över marken. Takprofilen använder redan inlästa grannceller. Bellarias översikt har oförändrat triangelantal. Tid varierar mellan körningar, särskilt P95. I en tidigare körning under utvecklingen fick Kusthamn och Lindeby 43,80 respektive 94,50 ms i P95.

## Äldre mätning i Borgfors Windowsfönster

Ett separat prov öppnar [det sparade projektet](assets/Borgfors.voxmap) i den vanliga OpenGL-editorn med solljuset på. Det flyttar kameran genom Floddalen, återgår till den sparade kameran och exporterar alla tre vyer. Testet läser PNG-filerna och jämför också området för skalstocken med en vanlig redigeringsbild.

| Prov | Observation |
| --- | --- |
| 32 intervall mellan uppdateringar under kontinuerlig panorering | 61,5 uppdateringar/s i medeltal, median 16,36 ms och P95 16,80 ms. Världsvy 1 068 × 700 pixlar, skärmskala 100 %. |
| OpenGL-ritanrop i samma kamerarörelse, separat spårning | Samtliga 32 bildrutor gav 15 `glDrawElements` och 1 `glDrawArrays` mellan buffertbyten, inklusive gränssnitt och solljus. En ren exportbild krävde 3 ritanrop. |
| Minnesprov i den startade editorn efter export av Bron och byn | Arbetsmängd 195,4 MiB, maximal observerad arbetsmängd 212,4 MiB och privat allokering 218,7 MiB enligt Windowsprocessen. |
| GPU-minne vid samma stickprov | 49,2 MiB dedikerat GPU-minne rapporterat för processen av Windows prestandaräknare. Delat GPU-minne och maskinens totala grafikminne ingår inte. |

I den äldre versionen överskred en tät by i full HD en bildbudget på 16,7 ms redan när geometrin byggdes.

## Kör om proven

Kör i projektroten med Rust och Windows MSVC-verktyg installerade. De grafiska proven kräver ett tillgängligt Windows-skrivbord. Exportprovet bygger Borgfors, sparar och öppnar projektet och jämför samma vy med solljus och dis på och av i `target/visual-check/`. För jämförelser mellan versioner kan `VOXMAP_BENCH_BORGFORS` sättas till samma sparade projekt med bokmärket Gårdsgatan. Kör mätproven var för sig för att undvika konkurrens om processortid.

```powershell
cargo +stable-x86_64-pc-windows-msvc test --release --locked camera_route_1080p -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc test --release --locked borgfors_native_exports -- --ignored --nocapture
cargo +stable-x86_64-pc-windows-msvc test --release --locked build_zoom_native_routes -- --ignored --nocapture
```

Ritanropen räknades separat med apitrace 14.0 för Windows x64. Kör `apitrace trace --api gl -o Borgfors.trace` följt av testsökvägen som Cargo visar och argumenten `borgfors_native_exports --ignored`. I `apitrace dump --grep="glDraw|SwapBuffers" Borgfors.trace` räknas ritkommandona mellan varje par av `wglSwapBuffers`. Använd körningen utan spårning för tidmätning. [apitrace 14.0](https://github.com/apitrace/apitrace/releases/tag/14.0)
