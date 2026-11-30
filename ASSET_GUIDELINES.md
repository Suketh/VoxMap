# Objekt och material för VoxMap

En förlaga ska gå att hitta, förhandsvisa, placera, markera och flytta på användarens egen karta. Använd Borgfors för att bedöma läsbarheten från dalens översikt och i byggzoom. Kusthamn passar för objekt som ska möta havsytan.

## Skala, ankare och material

- Rita i byggceller. En terrängruta är 16 × 16 byggceller. En höjdenhet i en byggkolumn är 1/16 av en terränghöjdenhet. Jämför proportioner med dörr, tunna och stuga i samma vy.
- Välj ankare efter hur objektet används. Huset vrids runt tröskeln, tornborgen runt sitt placeringsankare och bron runt det första landfästet. Fyra riktningar med 90° mellanrum stöds. Valvbrons andra landfäste ligger 64 byggceller bort.
- Sätt `floor` till vald grundhöjd för styva konstruktioner. `FOLLOW` låter en kolumn följa terrängen. Håll `bottom ≤ eave ≤ top` med positiv tjocklek. Ett mellanrum under ett valv behöver en uttrycklig underkant.
- Ge objektet en tydlig silhuett först. I Borgfors visar ljus kalksten och skiffer borgen, tegel och trä binder samman byhusen och tunnornas mörka band skiljer dem från lådorna. Bedöm också objektet med solljus avstängt.
- Använd materialpaletten och dess gemensamma atlas. Atlasen har 5 × 8 platser om 256 × 256 pixlar med 8 pixlars marginal på varje sida. Prova texturens kantsöm, upprepning och detaljläsbarhet i flera zoomlägen. [Materialkod](src/materials.rs)

## Material i flera skalor

Terrängmaterial har en regional struktur i världsrutor och en lokal textur i byggskala. Den regionala variationen filtreras över ytan som varje prov täcker. Kartvy och voxelvy hämtar den från samma koordinater. Ett riktningsbundet material behöver en tydlig riktning i båda skalorna. Åkern är ett exempel där stråk i kartan övergår i modellerade rader.

Skiffer, tegel, halm, trä och murverk får sin lokala struktur när atlasen byggs. För riktade ytor måste fogar och överlapp fortsätta över plattgränser och byggceller. Kontrollera takfallet i två vridningar, fogarnas storlek mot en dörr och materialet under en sammanhängande zoomrörelse. [Regionalt material](src/cartography/regional.rs) · [Mikromaterial](src/materials/micro.rs)

## Lägg till en inbyggd förlaga

1. Beskriv namn, kategori, fotavtryck och pivot i `presets.rs`. Namn och kategori används av sökningen i biblioteket. Bygg formen i samma lokala koordinatsystem för alla riktningar.
2. Använd `building::design` och objektets markkontroll för förhandsvisning och placering. Prova torr mark, otillåten kollision och en lutande tomt. För broar ska båda landfästena kunna bäras av land.
3. Prova markering, flytt, rotation och återställning av marken under objektet. Testa vid vatten och längs en väg. Öppna ett sparat projekt och kontrollera identitet och material.
4. Lägg till versionsvillkor när äldre program saknar den nya representationen. Ta en referensbild med editorns PNG-export från en värld där förlagan kan väljas igen.

Bibliotekets miniatyr använder förlagans byggkolumner, samma takprofil och samma materialatlas som voxelvyn. Granska en ny förlaga i alla fyra lägen. Vid ett takutsprång ska gaveln möta takets undersida, medan ett öppet arbetsbås behöver synligt mellanrum under taket. Kontrollera också riktade markmaterial i översikt. Åkerns jordtextur ska löpa längs de modellerade fårorna när den upprepas över flera rutor.

## Ursprung

Strandsten bygger på ZaddyFis `VOX/rock_small.vox` från `nature-kit-free.zip`. I originallicensen anges upphovsnamnet zaddy99999 och CC0 1.0. Byggsteget läser originalets geometri och palett. Efter att tomma ytterkanter tagits bort ryms 326 voxlar i 72 byggkolumner på en yta om 9 × 9 byggceller, med en högsta punkt på 6 höjdsteg. Kolumnerna behåller underkant och överkant. De tre gråtonerna behåller originalets RGB-värden och använder VoxMaps granittextur. På sidorna sammanfattas färgskikten till högst två material per kolumn. [Originalmodell](assets/zaddyfi-nature/rock_small.vox) · [Medföljande licens](assets/zaddyfi-nature/LICENSE.txt) · [Konvertering](build/shore_stone.rs) · [ZaddyFis Nature Kit](https://zaddyfi.itch.io/nature-kit)

Tornborg och valvbro är egenskrivna procedurmodeller. Borgfors använder procedurterräng samt material och former som redan finns i programmet. Referenspaketets konceptbilder används för färg, komposition och läsbarhet. De tidigare egna texturarken beskrivs i README. Spara upphov, tillåtna användningsområden och licens för framtida externa tillgångar innan de förs in i biblioteket. Licensvillkor för publicering av Bellaria och äldre projektgrafik är fortfarande en öppen punkt i projektet. [Materialöversikt](README.md) · [Utvecklingsplan](ROADMAP.md)
