# Teknisk granskning av VoxMap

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
