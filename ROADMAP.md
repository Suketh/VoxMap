# Roadmap för VoxMap

Målet är att en spelledare ska kunna börja med en egen karta, bygga en spelplats och knyta människor, berättelser och spelinformation till den. Borgfors utgör första gemensamma arbetsprov för terräng, bebyggelse, kamera och bildexport.

## Arbetsplan för 0.3.6+samverkan och framåt

**Första byggprovet är genomfört.** Alla sju huvudhus går att markera i en nyskapad Referensby. Editorprovet flyttar och vrider smedjan, ångrar, gör om och öppnar kartan igen. I baslinjen från den 1 december 2026 gick det att markera 0 av 7. Nästa arbetsgren gäller återställning av osparade projekt. Mätningen av Lindebys byggzoom kan pågå parallellt. [Baslinje och provbilder](AUDIT.md#prov-av-036samverkan-den-1-december-2026) · [Prova smedjan](USER_GUIDE.md#flytta-smedjan-i-referensbyn)

### De första arbetsgrenarna för dig och Björn

| Föreslagen arbetsgren | Avgränsning | Godkännande före sammanslagning |
| --- | --- | --- |
| **A · Genomförd i Referensbyn** | Använd den vanliga biblioteksplaceringen för de sju befintliga huvudhusen. Bevara deras positioner, material, höjder, gatunät och tillhörande mark. | Välj **7/7** i startvärlden. Flytta den blå smedjan, vrid den, ångra och gör om. Öppna den sparade kartan igen och kontrollera tomten, grannhusen och husens identiteter. Granska hur äldre sparade kopior av referensbyn ska hanteras innan en eventuell migrering införs. |
| **B · Du kan ta projektåterställningen** | Spara en separat återställningspunkt för både ett namngivet projekt och en ny osparad värld. Visa världens namn och tid när användaren får välja att återställa eller avstå. | Avsluta en testprocess efter en återställningspunkt. Återfå en flyttad byggnad, ett ortnamn och en linjeväg. Prova skadad senaste punkt och avbruten återställning. Den manuellt sparade originalfilen ska vara byteidentisk under hela provet. |
| **C · Gemensamt prestandaprov** | Instrumentera tät byggzoom i Lindeby. Dela upp bildtid i geometri, synliga byggnader/vegetation, uppladdning och ritning. Ange cacheträffar och byt en sak åt gången. | Förslag till första budget på samma RTX 4090 och samma rutt är **P95 högst 33,3 ms** vid zoom i tre körningar. Utgångsläget var 40,69–49,95 ms. Kontrollera samtidigt bildkvalitet och träfftest på tak vid roterad kamera. Kör därefter vid 1 920 × 1 080 på en namngiven dator med integrerad grafik innan ni sätter dess kvalitetsprofil. |

A och B kan göras parallellt. C kan börja med mätinstrumenteringen medan A pågår. Håll formatering och befintliga Clippy-fynd i en separat liten underhållsändring. Låt den andre granska varje arbetsgren med samma karta. Använd integrationen vid `64b9536` som bas tills den finns på `main`.

### Milstolpar efter den första leveransen

| Ordning | Det användaren ska kunna göra | Förutsättning och verifierbart slutprov |
| --- | --- | --- |
| **1. Bygg en hel spelplats själv** | Börja med tom mark och bygg en borg, by, flod, bro, skog, berg, odling och väg med synliga verktyg. Använd Borgfors som jämförelse. Lägg till de delar ur referensbyn som verkligen behövs och ange skala och fästpunkt per objekt. | Efter A. En andra byggare kan återskapa alla åtta inslag utan scenkod, flytta två hus och ett träd, ändra en strand, ångra, spara och öppna igen. Exportera samma plats som översikt, dal och gatunivå. Anteckna varje moment som kräver hjälp och rätta det i verktyg eller inspektör. |
| **2. Ge landskapet djup i tre skalor** | Dra en flod med redigerbar mittlinje, bredd och höjdprofil. Låt en biflod möta huvudfåran och prova ett fall. Måla ett skogsbryn med varierad täthet. Skapa två bergsryggar med tydliga silhuetter, ljusriktning och avståndsdis. | Återanvänd samma sparade plats och C:s mätning. Vatten ska mötas på rätt höjd, gläntan ligga kvar mellan vyerna och bron ha tydliga landfästen. Jämför bilder från identiska bokmärken i makro-, mellan- och byggzoom. Betygsätt läsbar geografi mot `world.png`, silhuetter mot `town.png`, bryn mot `forest.png` och djup mot `vox2.jpg`. |
| **3. Gör byn till en rollspelsplats** | Koppla beständiga plats-ID:n till orter och regioner. Ge Borgfors en länkad kultur, en ägare till smedjan, en historisk händelse och en SL-anteckning som kan sökas och öppnas från kartan. | Efter B och ett litet migrationsprov. Skapa två orter med samma namn. Byt namn, ångra, ta bort och återöppna. Artikeln måste följa rätt ort och en borttagen referens ska bli begriplig för användaren. Utöka därefter med tidslinje, relationer och fler faktamallar. |
| **4. Använd världen vid spelbordet** | Skapa skilda spelar- och SL-vyer, valbara lager, dimma, hex- eller kvadratrutnät och skala. Exportera spelar-PNG och skalriktig utskrift. | Bygg på plats-ID och synlighet från 3. Sätt en hemlig mötesplats vid bron. Kontrollera att dess symbol, namn och anteckning saknas i spelarbild och metadata men syns för SL. Prova även ett kartunderlag med redan inritad text. Skriv ut A4 i 100 % med en 25,4 mm testruta och mät den. Importera PNG i en överenskommen VTT och verifiera en sträcka på tio rutor. |
| **5. Utöka studion efter två avgränsade prototyper** | Första prototypen kopplar kontinent → region → ort → interiör → objekt och laddar en lokal vid behov. Andra prototypen sparar ett egenbyggt föremål som versionshanterat bibliotekspaket med miniatyr, material, fästpunkt och licens. | Första provet låter spelaren passera under en bro och redigera en separat våning på samma kartposition. Mät laddtid, RAM, VRAM och ritanrop medan platsen öppnas och stängs. I andra provet importeras samma föremål i två projekt. Äldre världar ska fortsätta öppna rätt version. Välj tekniken för strömning, instansiering och externa format efter dessa prov. |

### När grunden håller

- **Generation och teman.** Börja med två tydligt olika miljöer, ett nordiskt kustland och en ökenoas. Låt samma frö återskapa klimat, vatten och bosättningar. Förhandsvisa en lokal omgenerering och kontrollera att ett låst område, dess ortnamn och vägar bevaras. Lägg sedan till fler arkitektur- och materialteman.
- **Arbetsyta och presentation.** Börja med ett användarprov för att hitta, välja och ändra en byggnad via bibliotek, världsträd och inspektör. Inför sparbara arbetsytor, sedan ett rent presentationsläge med namngiven kamera, ljus och väder. Öppna scenen på nytt och jämför den exporterade bilden.
- **Produktion och frivillig AI.** Upprepa kärnflödet med och utan lokal modell. Kräv förhandsvisning, godkännande och ångring även för framtida loreförslag. Testa tangentbordsnavigering, läsbarhet vid olika skärmskalor och resurser på enklare grafik inför en bredare utgåva.

Varje milstolpe får en sparad provvärld, ett reproducerbart användarprov och ett överenskommet godkännandemått. Versionsnummer och kalenderdatum sätts när ni har valt vilka arbetsgrenar som ingår i nästa utgåva.

## Historisk plan efter 0.3.5

I texturuppdateringen av 0.3.5 kan byggaren bedöma en förlaga i biblioteket, vrida den, placera den och återöppna samma konstruktion i sitt projekt. Gårdsgatan och Skogsbrynet visar olika hussilhuetter, strandens materialövergång och skuggorna vid marken. Floddalen visar tre bergsryggar, ett skogspass och avståndsdis. [Floddalen](assets/Borgfors-floddalen.png) · [Gårdsgatan](assets/Borgfors-gardsgatan.png) · [Skogsbrynet](assets/Borgfors-skogen.png)

| Ordning och fas | Leverans | Godkännandeprov |
| --- | --- | --- |
| Genomförd etapp ur fas 0–3 och 5 | Teknisk granskning, lokal skulptering och biommålning, borg och valvbro, sökbart objektbibliotek, sparade kameror och PNG från världsvyn. Första lokala förbättring efter 0.3.5 återanvänder geometri vid panorering även i Floddalen. | Öppna Borgfors, ändra en strand eller ett hus, ångra, spara och öppna på nytt. Exportera de fyra namngivna vyerna. Jämför samma panorering och geometri med full ombyggnad. [Granskning](AUDIT.md) · [Mätning](PERFORMANCE.md) |
| 1a. Projektsäkerhet, fas 1 | Spara en separat lokal återställningsfil för ändrat arbete och erbjud återställning vid omstart. | Redigera ett namngivet och ett ännu osparat projekt. Avsluta processen efter en återställningspunkt, öppna igen och jämför världarna med senaste manuella sparning. |
| 1b. Stora världar, fas 1 och 6 | Begränsa ombyggnad efter terrängredigering till berörda block och deras grannar. Mät kvarvarande arbete på gränssnittstråden före beslut om bakgrundsjobb. | Dra en pensel över en blockgräns, ångra och jämför skuggor och geometri med full ombyggnad. Mät P95 för bildtid och maximal minnesanvändning på separat och integrerad grafik. |
| 2. Natur och bild, fas 2–3 | Utöka flodverktyget med redigerbar mittlinje, bredd, höjdprofil och sammanflöden. Inför variationsuppsättningar för trädkronor och en ljusprofil per scen. | Bygg en biflod som ansluter på rätt nivå. Skapa två tydligt olika skogsbryn och bedöm samma utsnitt i kartvy, voxelvy och export. |
| 3. Tillgångar och arkitektur, fas 2 och 4 | Utgå från de inbyggda förlagornas roterbara förhandsvisning och lägg till egna objektpaket med identitet och version. Flera höjdintervall och lokala interiörer behöver en separat prototyp före formatbyte. | Skapa en ny husvariant, spara i ett bibliotek och använd i två projekt. Placera en väg under ett brospann och redigera nivåerna var för sig. |
| 4. Regioner och civilisation, fas 4 | I 0.3.5 finns sökbara byar, städer och namngivna geografiska områden med egna gränser. Nästa steg är beständiga länkar mellan platser, kulturartiklar, relationer och historiska händelser. | Flytta och byt namn på en stad och följ fortfarande länken från samma kulturartikel. Öppna från både världsträd och karta. |
| 5. Spelbord och export, fas 5 | Behörighetsmärkta anteckningar, spelar- och spelledarvyer, rutnät, valbar upplösning och kalibrerad PDF för utskrift. | Lägg in en hemlig markering och kontrollera exporten pixelvis. Skriv ut en måttsatt provkarta och prova en VTT-bild med angiven rutstorlek. |
| 6. Presentation och distribution, fas 6 | Kvalitetsprofiler, atmosfär, fler kameror, tangentbordsåtkomst, återställningstester och paketerad Windowsutgåva. Lokal AI kan därefter få ett eget redigerbart förslagsflöde. | Prova samma projekt på integrerad och separat grafik. Mät full bildtid och granska sparning, manövrering och export på båda systemen. |

## Agentstödet i utvecklingsbygget

Första prototypen omfattar lokal språktolkning, sökning i en vald strandremsa, visuell förhandsgranskning och ett godkänt byggkommando. Sjöbod och vassrugge använder de procedurbyggda förlagorna. Strandstenen använder en konverterad VOX-modell. [Prova i Borgfors](USER_GUIDE.md#prova-strandassistenten)

Ett fiskeläge med fyra individuellt valbara delar har nu prov för platsanalys, placering i fyra väderstreck, skyddsområden, gemensam ångring och återöppning. Planeraren kan användas direkt eller genom lokal Ollama. [Användarguide](USER_GUIDE.md#planera-ett-fiskeläge)

Fiskebyn utökar nu fiskeläget med två bostäder. Varje vald bostad behåller en sammanhängande gångväg till bryggfästet även när andra delar väljs bort. De godkända stigarna kan redigeras med de vanliga byggverktygen. [Prova fiskebyn](USER_GUIDE.md#bygg-en-fiskeby)

Det första gemensamma specialistuppdraget är ett fiskeläge med strandbryn. Arkitekten och Naturvårdaren prövar samma strand och kan välja en ny hamntomt om planteringen saknar plats. Valda delar går att förhandsvisa och ångra tillsammans. [Prova samarbetet](USER_GUIDE.md#planera-ett-strandbryn)

1. Inför beständiga referenser för orter och områden innan historiska händelser och godkänd lore länkas till dem. Prova namnbyte, radering och återöppning med en länkad händelse.
2. Använd därefter ett nordiskt kustkungarike som sammanhängande prov för bosättningar, vägar och historia. Separata framtidsscenarier och egna agentarbetsflöden följer när den underliggande världsmodellen stöder dem.

## Historiskt utgångsläge i v0.3.3

| Område | Går att prova i utgåvan |
| --- | --- |
| Kontinent | Öppna Bellaria eller generera ett landskap från ett frö. Måla berg och sjöar, sätt ut byar och växla kartlager. |
| Kartimport | Öppna en PNG eller JPEG, jämför kartbilden med biomtolkningen och kalibrera färgerna. Biomön visar bland annat djungel, öken, kust och vulkanmark. |
| Landskap | Följ skogsån genom kröken och jämför strandprofilen vid skären på Bellaria. [Översikt och jämförelsebilder](README.md#bellaria-i-översikt-och-närbild) |
| Närbild | Markera en stuga i båda vyerna, dra den, finjustera en byggcell i taget, vrid runt tröskeln och byt takmaterial. Växla mellan byns kartbild och voxelvy med Tab. |
| Projektfiler | Nya bildimporter sparas i formatversion 6. Projekt i versionerna 1–5 kan öppnas med sin sparade terrängtolkning. |

En byggcell rymmer i dag en stapel med underkant och två materialskikt. Det påverkar vilka konstruktioner som går att beskriva, exempelvis ett gångbart brospann ovanför en separat byggd yta. [README och provkarta](README.md) · [Byggmodell](src/building.rs)

## Tidigare förslag från v0.3.3

| Prioritet | Vad användaren ska kunna göra | Så kan en medutvecklare visa att det fungerar |
| --- | --- | --- |
| 1. Korrigera tolkningen lokalt | Måla om en enstaka yta när två symboler på kartan delar färg. | Gör en enskild feltolkad åker till äng och behåll resten av åkrarna. Ångra, spara och jämför båda vyerna. |
| 2. Behålla flytet i stora världar | Zooma från en kontinent till en tät by och dra en lång väg med följsam förhandsvisning. | Mät bildtid och minnesanvändning vid samma kameraåkning i Bellaria, Lindeby och en tät skog. Jämför före och efter på samma dator. Välj vilka delar av renderingen som ska optimeras utifrån mätningen. |
| 3. Bevara smala floder och läs riktiga höjder | Låt en detaljerad karta behålla vattendrag som är smalare än en terrängruta. Komplettera färgkartan med en valfri höjdmodell. | Följ en biflod fram till mynningen i båda vyerna. Jämför bergspass och sjönivå med den inlästa höjdmodellen. |
| 4. Bygga över och under samma plats | Lägg ett brospann över en väg eller ett vattendrag och redigera de två nivåerna var för sig. | Prova en modell med flera höjdintervall per byggcell. Kontrollera träffyta, ångra och återöppning för både bron och en karta från v0.1.0 innan sparformatet ändras. |

## Idéer från Wonderdraft att prova i Lindeby

Wonderdraft låter användaren välja och finjustera placerade symboler, rita vägar med ett fåtal punkter och måla grupper av träd. Verktygspanelen visar inställningar för det aktuella verktyget. För VoxMap kan vi prova samma arbetsflöden med byggnader och terräng som går att redigera i båda vyerna. [Wonderdrafts snabbguide](https://github.com/Megasploot/Wonderdraft/wiki/Quick-Guide) · [Verktyg och genvägar](https://github.com/Megasploot/Wonderdraft/wiki/Shortcuts) · [Penslar och kartteman](https://wonderdraft.net/)

| Försök | Vad vi kan prova i VoxMap |
| --- | --- |
| Välj en stuga på kartan | Finns i v0.2.0. Kontur, tröskelmarkering och materialpanel går att prova i Lindeby. Flytta stugan en byggcell och ångra för att se hur bygatan återställs. |
| Rita vägen genom byn | Lägg tre punkter mellan byporten och torget. Dra mittpunkten åt sidan och prova två bredder. Kontrollera att kurvan går att följa både som linje på regionkartan och som grusväg mellan husen. |
| Måla en skog och öppna en glänta | Prova en visuell palett med exempel på granskog och blandad lövskog. Måla skogsbrynet i kartvyn och flytta sedan ett enskilt träd i voxelvyn. Spara och öppna kartan och kontrollera att gläntan finns kvar. |
| Känn igen samma skog från båda vyerna | Prova ett skogstema med mörkare barrskog och ljusare lövskog. Låt kartvyns ytfärg och voxelvyns trädkronor hämta sina färger från samma palett. Visa en miniatyr från VoxMaps egen rendering i penselväljaren. Jämför samma skogsbryn på tre zoomnivåer. |

Varje placerad stuga och varje långhus har nu en egen identitet. En ändring i husets befintliga byggceller följer med när det flyttas. Nästa försök är att låta användaren välja celler i en tillbyggnad eller i ett äldre handbygge, särskilt där hus och mur delar kant. [Husmodell](src/houses.rs) · [Sparformat](src/project.rs)

För vägförsöket kan vi spara vägens mittlinje, bredd och material. Regionkartan kan rita mittlinjen direkt. I byggvyn kan samma linje ge vägen dess bredd och grusyta i de byggceller som berörs. Då går det också att ändra en krök utan att lägga om hela sträckan för hand. [Dagens vägverktyg](src/building.rs) · [Kart- och voxelrendering](src/terrain.rs)

### Samma hus i två skalor

I ett Wonderdraft-paket förekommer samma hus i tre färgvarianter med gemensam placeringspunkt. I VoxMap 0.2.0 har Lindebys egen stuga motsvarande fästpunkt mitt på tröskeln. Miniatyren visar huset i den andra vyn med valt takmaterial. Ett jämförelseprov för kommande grafikändringar är att växla mellan tegel och skiffer, vrida stugan fyra kvartsvarv och sedan zooma ut till ortsmarkeringen. [Prova Lindeby](README.md#prova-lindeby-på-windows)

Skogspaketet Treeblock har separata bildvarianter för mitt och kanter. I en VoxMap-pensel kan avståndet till skogens kant styra trädens täthet och höjd. Prova med Lindebys egna träd runt en glänta. Brynet ska gå att urskilja redan i kartvyn och de glesare träden ska gå att flytta ett i taget i närbild.

## Tre avgränsade startuppgifter

- **Visa byggmaterial under pekaren.** Lägg till materialnamnet intill koordinaterna i byggläget. Prova genom att peka på ett skiffertak, en mur och tom mark i Lindeby. Börja i [editor.rs](src/editor.rs) och [build_ui.rs](src/editor/build_ui.rs).
- **Gör prestandamätningar jämförbara.** Beskriv en kort kameratur och byggsekvens i Lindeby. Anteckna fönsterstorlek, zoom, hårdvara, byggprofil och hur bildtiderna mättes, så att nästa person kan upprepa försöket. Börja med [exempelscenen](src/example.rs).
- **Kör projektkontroller på GitHub.** Lägg till en Windows-körning för formatering, Clippy och tester när en pull request öppnas. Verifiera att ett rent utcheckat repo kan bygga Bellaria och köra testerna med låsta beroenden. Kommandona finns i [README](README.md#bidra).

## Beslut inför kommande versioner

- Hur ska användaren lägga till och ta loss byggceller från en husgrupp när flera byggnader ligger vägg i vägg?
- Vilken importupplösning behövs för en regional karta där floder eller karttecken bara är några pixlar breda i originalet?
- Vilka licenser ska gälla för källkoden, Bellaria-kartan och övrig grafik? Projektägaren behöver ange villkoren för respektive del.

För att ta en uppgift, leta upp eller öppna ett ärende och beskriv vilket arbetsmoment du vill förbättra. Länka ärendet från din pull request så går det att följa förslaget från kartutsnitt till färdig ändring. [GitHub Issues](https://github.com/Suketh/VoxMap/issues)
