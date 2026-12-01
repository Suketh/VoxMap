# VoxMap

VoxMap är en lokal karteditor för rollspelsvärldar, skriven i Rust. Läs in en ritad karta som PNG eller JPG, kontrollera hur landskapet tolkas och öppna det som en redigerbar voxelvärld. Kartvyn och voxelvyn använder samma terräng.

**[Hämta VoxMap 0.3.6 för Windows x64](https://github.com/Suketh/VoxMap/releases/download/v0.3.6/VoxMap.exe)** · [Hämta Borgfors med fiskebyn](https://github.com/Suketh/VoxMap/releases/download/v0.3.6/Borgfors-fiskeby.voxmap) · [Hämta Borgfors i grundutförande](https://github.com/Suketh/VoxMap/releases/download/v0.3.6/Borgfors.voxmap) · [Öppna Bellaria som färdig voxelvärld](https://github.com/Suketh/VoxMap/releases/download/v0.3.3/Bellaria.voxmap) · [Roadmap](ROADMAP.md)

## Planera en strand i Borgfors

I den här grenen kan Arkitekten och Naturvårdaren planera ett fiskeläge tillsammans. Starta `cargo run --release --locked -- --naturhamn` för att se var sjöboden, bryggan och lastlådorna får plats och hur växtligheten kan följa samma strand. För enbart planteringen använder du `--strandbryn`. Båda uppdragen fungerar lokalt. I panelen **Agenter** kan du titta närmare på en del via fältkartan, jämföra **Före** med **Med förslag** och kryssa för det du vill bygga. [Prova strandbrynet och fiskeläget](USER_GUIDE.md#planera-ett-strandbryn)

Välj **Ny värld… → Prova agentuppdrag i Borgfors** för att öppna samma strand från programmet. [Öppna den färdigbyggda naturhamnen](assets/Borgfors-naturhamn.voxmap)

![De sex delarna vid Borgfors strand före godkännandet, med Arkitektens och Naturvårdarens förslag i sidopanelen.](assets/Borgfors-naturhamn.png)

## Prova Björns tillägg i integrationsgrenen

Bygg den här grenen med `cargo run --release --locked -- --borgfors`. Välj **Gubbe** med **7** och klicka på marken för att promenera i förstaperson. **Esc** öppnar kartan igen och **F** tar dig tillbaka till figuren. I voxelvyn vrider **Q** och **E** kameran. I sidopanelen finns bystilar, platsförslag och vägar mellan orterna. [Björns utvecklingsgren](https://github.com/bjornkindstrom/VoxMap/tree/vidare-v0.3)

Starta utan argument för att öppna **Referensby**. I **Ny värld…** finns även Borgfors och Bellaria. Välj ett objekt i byggbiblioteket, prova en fackla eller rita en bro över vattnet.

Editorn öppnar sparade världar från båda grenarna. Målade skogsbestånd med egna inställningar och individuellt flyttade skogsträd använder **projektformat 17**. Linjevägar, referensbyns mörkerzon och de senaste karttolkningarna använder format 16. Äldre världar behåller sitt tidigare format så länge deras innehåll tillåter det. Med **Spara som** kan du prova på en kopia.

### När ni bygger vidare tillsammans

Utgå från senaste `Suketh/VoxMap:main` för varje ny arbetsgren. Öppna en pull request mot `main` från arbetsgrenen i ditt repo eller din fork. Windows-jobbet bygger editorn, kör testerna och bifogar programmet med två provvärldar så att båda kan granska samma bygge.

## Från kontinent till byggzoom

Starta `VoxMap.exe` och öppna `Borgfors-fiskeby.voxmap` med **Ctrl+O** för att utforska den färdiga byn. Vill du själv välja vilka hus och stigar som byggs, starta med `.\VoxMap.exe --fiskeby` i PowerShell. För ett mindre fiskeläge använder du `--fiskelage`. Båda går även att planera i panelen **Agenter**. [Bygg en fiskeby](USER_GUIDE.md#bygg-en-fiskeby) · [Närbild från Borgfors](assets/Borgfors-fiskeby.png)

På avstånd visar kartan och voxelvyn skogar, åkrar, berg och vatten som sammanhängande ytor. När du zoomar in framträder gläntor, grödrader och stenskikt på samma platser. I byggzoom syns skiffrets överlapp, halmens riktning och fogarna mellan murstenarna. Välj **Ny värld → Borgfors**, öppna **Vyer → Gårdsgatan** och rulla ut över byn. **Tab** visar samma plats från den andra projektionen.

![Samma plats i Borgfors i kartvy och voxelvy vid fyra skalor](assets/Borgfors-materialskalor.jpg)

## Namnge din värld

Öppna **Atlas** i sidopanelen eller tryck **6**. Välj en by eller stad, skriv dess nya namn och välj **Spara ändring**. Du kan också ändra ortens typ. Under **Rita område** kan du ge ett landskap, ett land eller ett annat område en egen gräns och ett namn. **Ändra världens namn** gäller hela kartan. Spara projektet med **Ctrl+S**. [Atlasguiden](USER_GUIDE.md#namnge-världen-orter-och-områden)

## Bygg en floddal i Borgfors

Välj **Ny värld → Borgfors** och sedan **Vyer → Floddalen**. Tre bergsryggar ramar in borgen, floden och byn. Prova att slå av och på **Dis i fjärran** i voxelvyn och följ hur den bortre kammen framträder. Under **Vyer → Gårdsgatan** kommer du nära korsvirkesgården och smedjan. Exempelfilen använder projektformat 11. [Öppna det redigerbara Borgfors](assets/Borgfors.voxmap)

![Tre bergsryggar och ett skogspass bakom tornborgen och floden i editorns PNG-export](assets/Borgfors-floddalen.png)

![Gårdsgatan i VoxMaps PNG-export med halmtak, smedja och marknadsstånd](assets/Borgfors-gardsgatan.png)

- Dra med **Forma mark → Bergsrygg** för att skapa din egen kam med toppar och sadlar. Radie, styrka och branthet styr formen. **Måla biom** ändrar mark och vegetation lokalt, även på en importerad karta. **Sjö** kan dras som ett sammanhängande vattendrag.
- Under **Bygg → Objektbibliotek** kan du söka bland femton förlagor. Välj exempelvis **Bysmedja**, vrid med **R** och se modellen i biblioteket före placering. **Flätgärde** ramar in en odling och **Vassrugge** går att sätta på land vid stranden. **By / stad** kan sätta ut enbart ortnamnet på ett samhälle du har byggt själv.
- Med **Vyer → Exportera vy som PNG** får du ett utsnitt i världsvyns pixelstorlek. Här finns ytterligare två exporter från projektet. [Bron och byn](assets/Borgfors-byn.png) · [Skogsbrynet](assets/Borgfors-skogen.png)

För att bygga scenen själv, följ [användarguiden](USER_GUIDE.md). För utveckling finns [arkitektur och projektformat](ARCHITECTURE.md), [riktlinjer för objekt och material](ASSET_GUIDELINES.md), [teknisk granskning och referensanalys](AUDIT.md), [prestandamätningar](PERFORMANCE.md), [utvecklingsplan](ROADMAP.md) och [ändringshistorik](CHANGELOG.md).

## Bygg en kusthamn

Öppna **Ny värld → Kusthamn** för att utforska en redigerbar hamn med sjöbodar, en fyr och en brygga. Prova **Solljus** längst upp i voxelvyn för att växla mellan grundljuset och varmare högdagrar, svalare skuggor och en svag glöd. Effekten använder ett renderingspass på grafikkort som stöder GLSL 1.40 eller OpenGL ES 3.0.

![Kusthamn med sjöbodar, fyr och träbrygga i voxelvyn](assets/Kusthamn.jpg)

- Under **Bygg → Objektbibliotek** finns kustfyr, sjöbod, silverbjörk, vindpinad en, mossigt flyttblock, stenröse, tunngrupp, lastlådor och träbrygga. Välj en förlaga och klicka för att placera den. Fäst bryggan på stranden och vrid den ut över vattnet med **R**.
- Välj **Markera** för att flytta eller rotera ett placerat objekt. **Ctrl+Z** ångrar ändringen.
- Under **Bygg → Byggblock → Material** finns tio nya material, bland annat kalkstensmur, ärgad koppar, vasshalm, björknäver, havsis och bärnstensglas. Nio texturer kommer från det nya texturarket. [Visa kustmaterialen](assets/kustmaterial.png)
- **Ny värld → Skapa landskap** ger en kontinent omgiven av hav, med en iskalott i norr och en i söder. Samma världsfrö ger samma kustlinje och poler. Äldre sparade världar använder sin ursprungliga generator. [Se en genererad kontinent i kartvyn](assets/Polarkontinent.jpg)

## Från kartbild till voxelvärld

1. Välj **Ny värld → Importera kartbild…** och öppna en PNG eller JPEG. I förhandsvisningen ser du kartbilden och den tolkade terrängen sida vid sida.
2. Jämför kust, sjöar och floder. Vattnets bredd och kontakt med bildkanten hjälper importen att skilja hav från inlandsvatten. Berg och kullar får höjd, skog får trädkronor och åkrar får odlingsrader i närbild.
3. Om exempelvis en åker har blivit en kulle, välj **Åker** i listan och klicka mitt i fältets färg i den vänstra bilden. Närliggande färgnyanser på hela kartan får samma tolkning. **Ångra färgprov** tar tillbaka senaste provet.
4. Klicka på **Skapa voxelkarta**. Rulla för att zooma. **Tab** byter vy och **Kartbild** i kartvyn visar bildförlagan i samma utsnitt.
5. Spara med **Ctrl+S**. Projektet innehåller kartbilden i importupplösning, dina färgprov och efterföljande redigeringar. Det går att öppna på en annan dator även om källbilden har flyttats.

### Bellaria i översikt och närbild

Öppna **Bellaria.voxmap** i VoxMap för att gå direkt till kontinenten i voxelvyn. Provprojektet kommer från **Bellaria-sammansatt.png** (8 192 × 7 832 pixlar) och använder 2 048 × 1 958 terrängrutor. Rulla över en plats för att zooma in och tryck **Tab** för att jämföra med kartvyn.

![Bellarias originalkarta och samma kontinent i voxelvyn. Tre platser är markerade på kartbilden.](assets/Bellaria-oversikt.jpg)

Bilderna nedan visar kartbilden och samma kameraposition i två versioner av VoxMap. Vid skogsån behåller floden sin vattenyta genom kröken. I snöpasset sluttar marken ner mot vattnet. Runt skären övergår grunt vatten i djupt hav. Höjderna är uppskattningar från den målade kartan.

![Skogsån, snöpasset och skären i kartbilden, i 0.3.2 och i 0.3.3](assets/Bellaria-narbilder.jpg)

Förhandsvisningen visar kartans färger och en teckenförklaring för de terrängtyper som importen hittade. [Se exempel från importen av Bellaria](assets/Bellaria-bildimport.jpg)

Importen uppskattar terräng från färger och sammanhängande ytor. En tryckt bergssymbol, en textetikett och en åker kan använda samma tryckfärg. Färgprov hjälper när kartans palett avviker, men kan inte skilja två symboler med identisk färg. Transparenta områden blir hav. Bilder behåller proportionerna och får högst 2 048 terrängrutor på längsta sidan. Mycket tunna vattendrag kan försvinna vid förminskning.

### Prova biomer och material med Biomön

Öppna **Biomon.png** via **Ny värld → Importera kartbild…**. Kartan har djungel i väster, barrskog i norr, ett odlat fält söder om sjön och sanddyner i öster. Följ öknens kant ut mot vattnet för att se var den smala sandstranden tar vid. I voxelvyn syns trädens olika kronor, sandens räfflor och strandens vågskum när du zoomar in.

| Karttecken | Hur det fungerar |
| --- | --- |
| Vegetation | Tätt mättat grönt kan bli djungel med breda trädkronor och palmer. Dämpat blågrönt kan bli barrskog med spetsiga kronor. Små isolerade gröna tecken kan bli enskilda träd. |
| Sand och åker | Ljust sandfärgade ytor blir öken inåt land och sandstrand vid vatten. Gyllengula åkrar får odlingsrader. Välj ett färgprov om din karta har en annan palett. |
| Vulkanmark och eld | Heta röda och orange fält intill mörk sten kan bli lava med basaltskorpa. Välj **Eld** för kartans eldtecken. Lava får glödpartiklar, eld får lågor och rök i närbild. |
| Berg och fyndigheter | Välj **Granit**, **Sandsten**, **Basalt**, **Järnmalm**, **Kopparmalm** eller **Kol** och klicka på färgen i kartans teckenförklaring eller på fyndigheten. Enbart bergens tryckfärg ger sällan tillräcklig information om deras sammansättning. |

De två nya texturarken är framtagna med ImageGen och ingår i Windows-programmet. De innehåller tillsammans 18 ytor för bland annat berg, mineral, växtlighet, mark, vatten och lava. Markens detaljtexturer och partikeleffekter visas efter zoomnivå. [Berg, sand och vegetation](assets/biommaterial.png) · [Strand, vatten och markytor](assets/biomytor.png)

## Prova Lindeby på Windows

### Marknaden i Lindeby

Öppna **Ny värld → Byggexempel**. Vid grusvägen i södra Lindeby finns ett krapprött och ett indigoblått marknadsstånd med äpplen och spannmål på diskarna. Klicka på ett stånd med **Markera**, byt tygfärg och tryck **Tab** för att se samma plats uppifrån. Dra ståndet åt sidan för att frilägga vägen under det.

![Lindeby med två randiga marknadsstånd längs grusvägen](assets/Lindeby-marknad.png)

### Stugan i version 0.3.3

![Lindeby i voxelvyn. Stugan längst fram har skiffertak och en guldpunkt vid dörren.](assets/Lindeby-stuga-voxel.png)

1. Hämta och starta **VoxMap.exe**. Programmet öppnar Bellarias kontinentkarta. Kartunderlag och material ingår i programfilen.
2. Välj **Ny värld → Byggexempel**. Stugan med skiffertak längst fram i Lindeby är redan markerad. Guldpunkten visar mitten av tröskeln. Tryck **R** för att vrida huset ett kvarts varv och se att tröskeln ligger kvar.
3. Dra stugan till en ledig tomt, eller välj **Flytta tröskeln** och klicka där dörren ska stå. Finjustera med piltangenterna. Varje tryck flyttar huset en byggcell, en sextondels terrängruta. En röd markering vid flytt betyder att huset inte ryms där.
4. Välj **Tegel** eller **Skiffer**. Tryck **Tab** eller klicka på miniatyren för att se huset i den andra vyn. Använd **Markera** för att välja ett annat hus. [Se samma stuga i kartvyn](assets/Lindeby-stuga-karta.jpg)
5. Välj **Hela kartan** för att se var byn ligger på kontinenten och **Visa huset** för att återvända till markeringen. **Ctrl+Z** ångrar en husändring. **Ctrl+S** sparar kartan med husets läge, riktning och material.

Vill du börja med en egen kontinent, välj **Ny värld → Skapa landskap** och ange ett världsfrö. Den medföljande provkartan kan också öppnas i editorn. [Hämta Provkarta.voxmap](https://raw.githubusercontent.com/Suketh/VoxMap/main/assets/Provkarta.voxmap)

## Bygg i voxelvyn

Välj **Bygg** i sidopanelen. Från kontinentvyn klickar du på platsen du vill arbeta med. Kameran går då till byggzoom. I närbild visar den ljusgröna förhandsvisningen var nästa placering hamnar. En röd cirkel visar att placeringen går utanför byggbar mark.

| Verktyg | Användning |
| --- | --- |
| Väg och mur | Klicka på startpunkten och på nästa punkt. Fortsätt för att lägga fler sammanhängande sträckor. Esc avslutar. Bredden styrs i byggceller. |
| Hus och by | Välj stuga eller långhus, välj takmaterial och tryck R för att vrida förhandsvisningen. Klicka där tröskeln ska stå. Byverktyget anlägger fem markerbara hus och en bygata som kan redigeras ruta för ruta. |
| Marknadsstånd | Välj tygfärg och klicka där diskens framkant ska stå. Med **Markera** kan du flytta ståndet, vrida det runt disken och färga om de vävda ränderna. |
| Träd och skog | Placera enstaka träd med byggverktyget eller välj **Terräng → Måla biom → Skog**. Ställ in täthet och trädslag, måla en glänta och flytta enskilda kronor med **Markera**. [Se skogsbrynet före och efter](assets/Borgfors-skogsbryn.jpg) |
| Byggblock och sudd | Forma egna detaljer med vald bredd, höjd, underkant och material. Sudd tar bort byggceller. Ett penseldrag motsvarar ett ångrasteg. |

**Fäststeg** växlar mellan en sextondels, en fjärdedels och en hel terrängruta. **Visa lokalt byggnät** visar steget runt pekaren. Byggblockens höjd och underkant anges i sextondelar av terrängens höjdenhet. En byggcell kan innehålla en stapel med underkant och två materialskikt.

## Testa från kontinent till by

![Bellaria i kartvyn med kust, höjdrelief och minikarta](assets/Bellaria-kartlager.png)

1. Välj **Panorera** och dubbelklicka på en plats på kontinenten. Rulla för att finjustera zoomen runt pekaren.
2. Växla mellan **Kartvy** och **Voxelvy** med knapparna ovanför kartan eller med **Tab**. Båda vyerna redigerar samma värld.
3. Välj **Berg**, ställ in radie och höjd och dra ut en bergsrygg. Ett nytt drag på samma plats höjer marken igen. Höjd och sluttning styr bergets skuggning. **Sjö** använder startpunktens höjd för hela draget. Börja i en befintlig sjö för att förlänga den på samma nivå.
4. Välj **By**, skriv ett namn och klicka på torr mark. Klicka senare på bynamnet i sidopanelen för att återvända dit.
5. Välj **Spara** och ge kartan ett namn. **Öppna** återställer berg, sjöar, byar, vy och kameraposition från en `.voxmap`-fil.

Minikartan visar det synliga utsnittet. Klicka eller dra där för att förflytta dig. **Hela kartan** ramar in kontinenten. I markeringsläget tar **Byggzoom** dig till en närbild kring mitten. I kartöversikten får namngivna byar en ortsmarkör och grupper av friliggande hus en hussymbol. I närbild framträder enskilda tak, skorstenar och vägar. Höger musknapp eller mittenknappen panorerar även medan ett målarverktyg är valt.

Under **Kartlager** ovanför kartvyn kan du växla kustvatten, höjdrelief, ortsmarkörer och havsrutnät. I voxelvyn syns material som tegel, skiffer, timmer och grus när du zoomar in. Ljuset visar takens lutning och var träd och byggnader skuggar marken. Texturerna är framtagna för VoxMap och ingår i programmet.

| Tangent | Funktion |
| --- | --- |
| 1 / 2 / 3 / 4 | Panorera / berg / sjö / by |
| Tab / Home | Växla vy / hela kartan |
| V / piltangenter | Markera hus / flytta markerat hus en byggcell |
| B / R / Esc | Växla byggläge / rotera hus eller by 90° / avsluta väg, mur eller pågående husflytt |
| Ctrl+Z / Ctrl+Y | Ångra / gör om |
| Ctrl+S / Ctrl+Skift+S / Ctrl+O | Spara / spara som / öppna |

## Kartunderlag

Bellarias originalbild är 8 192 × 7 832 pixlar. Terrängen har 2 048 × 1 958 rutor. Kusten kommer från bildens genomskinlighet. Grundhöjder och vatten uppskattas från färgerna. Det frögenererade landskapet har 1 024 × 768 terrängrutor och fungerar oberoende av Bellaria.

Varje terrängruta rymmer 16 × 16 byggceller. Voxelvyn väljer detaljnivå efter zoom och bygger geometrin för kartutsnittet på skärmen. Bygglagret använder minne för placerade detaljer och deras översiktsnivåer. Kartvyn visar samma bygglager ovanpå kartunderlaget.

En `.voxmap` är en JSON-fil. VoxMap 0.3.3 öppnar formatversion 1–6. Nya bildimporter sparas i version 6. Kartor med äldre terrängtolkning sparas i version 5. Importerade projekt innehåller bildunderlag, färgprov och uppgift om vilken terrängtolkning som användes. En äldre bildimport behåller därför sina terrängtyper och höjder även efter att du sparat om den. Importera originalbilden på nytt om du vill prova den nya biomtolkningen. **Spara som** låter dig behålla den äldre filen.

Integrationsbygget 0.3.6 öppnar projektformat 1–17. Skogsbeståndens täthet, trädslag och flyttade skogsträd kräver format 17. Fiskarstugan kräver format 14, skyddsområden minst 13 och strandstenen minst 12. Korsvirkesgården, bysmedjan, de nya landskapsobjekten och pilflätning använder format 11. Ett eget världsnamn, en stad eller ett namngivet område kräver format 10. Ett namnbyte på en vanlig by fungerar med tidigare format. Lokal biommålning, namngivna vyer, tornborg och valvbro kräver minst format 9. En kontinent med poler eller de äldre kustobjekten använder minst format 8. Kartor där marknadsstånd är det senaste tillägget använder format 7. **Spara som** bevarar den tidigare projektfilen.

## Bygga från källkod

Utgåvan är provad på Windows x64 med Rust 1.99.1 och MSVC. Installera Git, Rust via rustup och Visual Studio Build Tools med arbetsbelastningen **Desktop development with C++** och Windows SDK. [Installera Rust](https://rust-lang.org/tools/install/) · [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)

```powershell
git clone https://github.com/Suketh/VoxMap.git
cd VoxMap
cargo run --release --locked -- --byggexempel
```

Utelämna `-- --byggexempel` för att starta på Bellaria. För att bygga en fristående programfil, kör `cargo build --release --locked`. På Windows hamnar den i `target/release/voxmap.exe`.

För att prova panoreringen i utvecklingsbygget, kör `cargo run --release --locked -- --borgfors` och välj **Vyer → Floddalen**. Granskningen beskriver vilka arbetsmoment som har verifierats och mätprotokollet visar hur samma kamerarörelse kan upprepas. [Teknisk granskning](AUDIT.md) · [Prestandaprov](PERFORMANCE.md)

### Linux

Björns fork har provats på Arch Linux under Wayland (Hyprland). Bygget har stöd för Wayland och X11. Du behöver Git, Rust via rustup och en C-kompilator för att bygga. För att köra behövs libxkbcommon, OpenGL (Mesa eller grafikkortets drivrutin) och xdg-desktop-portal, som visar dialogerna för **Öppna** och **Spara**. På Arch installeras de med:

```bash
sudo pacman -S --needed git base-devel libxkbcommon mesa xdg-desktop-portal
```

Andra distributioner har paket med motsvarande namn. Bygg och starta sedan som på Windows:

```bash
git clone https://github.com/Suketh/VoxMap.git
cd VoxMap
cargo run --release --locked -- --byggexempel
```

Programfilen hamnar i `target/release/voxmap`. Kartunderlag och material är inbyggda i den, så den kan startas från vilken mapp som helst. Efter en ändring i koden bygger `cargo build --release --locked` bara om det som har ändrats.

### Hitta i koden

| För att ändra | Börja här |
| --- | --- |
| Grundterräng, berg, sjöar och frögenerering | [world.rs](src/world.rs) |
| Bildimport, färgprov och klassning av vatten och vegetation | [import.rs](src/import.rs) och [import_ui.rs](src/editor/import_ui.rs) |
| Husens trösklar, flytt, rotation och äldre husmallar | [houses.rs](src/houses.rs). [house_ui.rs](src/editor/house_ui.rs) hanterar markering och förhandsvisning. |
| Husmallar, byar, vägar, skog och byggcellernas detaljnivåer | [building.rs](src/building.rs). [example.rs](src/example.rs) bygger Lindeby med samma verktyg som editorn. |
| Voxelgrafik och hur pekaren träffar mark och tak | [terrain.rs](src/terrain.rs), [materials.rs](src/materials.rs) och kameran i [view.rs](src/view.rs) |
| Kartlager och Bellarias högupplösta bildrutor | [cartography.rs](src/cartography.rs), [detail.rs](src/detail.rs) och [build.rs](build.rs) |
| Gränssnitt, inmatning och ångra | [editor.rs](src/editor.rs) och [build_ui.rs](src/editor/build_ui.rs) |
| Sparformat och kompatibilitet | [project.rs](src/project.rs), [tests.rs](src/tests.rs) och [provkartan i version 1](assets/Provkarta.voxmap) |

Gränssnittet använder eframe/egui med OpenGL. Vid bygget delar `build.rs` upp Bellarias PNG i bildrutor för närbild och skapar ett mindre kartunderlag för terrängen. Alla indata till byggsteget finns i repot.

## Bidra

Välj gärna en av startuppgifterna i roadmapen. För en felrapport, ange VoxMap-version, kartunderlag och hur felet går att upprepa. Ange gärna världsfrö eller bifoga en liten provkarta om felet gäller terräng eller höjder. [Roadmap och startuppgifter](ROADMAP.md) · [GitHub Issues](https://github.com/Suketh/VoxMap/issues)

Gör ändringen i en egen gren, i en fork om du saknar skrivrättighet. Öppna en pull request mot `main`. Beskriv hur ändringen kan provas och bifoga gärna samma kartutsnitt före och efter om den påverkar grafiken. [Pull requests](https://github.com/Suketh/VoxMap/pulls)

Kör projektets kontroller från repots rot före en pull request.

```powershell
cargo fmt --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked
```
