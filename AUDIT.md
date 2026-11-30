# Teknisk granskning av VoxMap

## Agentstödet i utvecklingsbygget

Strandassistentens sammanhängande arbetsprov omfattar terränganalys i en användarvald polygon, lokal språktolkning med Ollama, förslag med flera objekt och godkännande per del. Ett tillkommet skyddsområde eller en blockerad passage kan stoppa hela bygget före första skrivningen. Tester täcker även handredigering, undo/redo och sparning. Nästa lucka för fiskebyn är att kunna planera vägar och nåbara bostäder tillsammans med hamnen. Beständiga länkar till berättelser och ett register för fler specialister återstår. [Arkitektur](ARCHITECTURE.md#strandassistentens-ändringsförslag) · [Prov i Borgfors](USER_GUIDE.md#planera-ett-fiskeläge)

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
