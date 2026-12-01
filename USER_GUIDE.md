# Bygg och spela i Borgfors

## Återställ osparat arbete

När du ändrat en karta väntar VoxMap 15 sekunder innan det börjar skriva en lokal återställningskopia. Det fungerar även innan du har gett kartan ett filnamn. Ett pågående penseldrag måste först avslutas. Vid ett avbrott kan du få tillbaka arbetet fram till den senaste färdigskrivna kopian.

1. Starta VoxMap igen. I **Återställ osparat arbete** ser du kartans namn och klockslag i lokal tid. Välj **Öppna som kopia**. Om den senaste kopian är skadad försöker VoxMap öppna föregående och visar vilken tid den kommer från.
2. Kontrollera kartan och tryck **Ctrl+S** för att välja var du vill spara den. Den ursprungliga projektfilen ligger kvar. Om programmet avbryts igen före sparningen kan du återställa kopian en gång till.
3. Välj **Påminn nästa gång** om du vill fortsätta med startkartan och återkomma senare. **Ta bort…** låter dig kasta det valda arbetspassets kopior efter en bekräftelse.

På Windows ligger kopiorna i `%LOCALAPPDATA%\VoxMap\recovery`. Programmet behåller upp till två färdiga kopior för varje avbrutet arbetspass. När du sparar kartan eller uttryckligen lämnar dess ändringar rensas det aktiva arbetspassets kopior.

## Flytta smedjan i Referensbyn

1. Öppna **Ny värld… → Referensby**. Välj **Vyer → 5. Blå smedja (L-form)** och klicka på **Markera**.
2. Klicka på smedjans tak. Dra huset till ledig mark, eller välj **Flytta objekt** och klicka på den nya tomten. **R** vrider det markerade huset 90°.
3. **Ctrl+Z** ångrar ett steg och **Ctrl+Y** gör om det. Välj **Spara som…** för att spara din by och öppna filen igen med **Ctrl+O**.

De sju huvudhusen får egna objekt-ID:n när en ny Referensby skapas. I äldre sparade exemplar ligger de ursprungliga husen fortfarande som enskilda byggceller. Du kan fortsätta redigera en sådan karta och placera flyttbara hus från biblioteket.

## Prova strandassistenten

### Planera ett strandbryn

1. Starta `.\VoxMap.exe --strandbryn` för en förvald strand i Borgfors. På en egen karta väljer du **Agenter**, markerar två motstående hörn och klickar på **Planera strandbryn**. Låt urvalet omfatta både vattenbrynet och mark en bit inåt land.
2. Naturvårdaren söker en plats för vass nära vattnet, silverbjörk en bit upp och vindpinad en längre från strandlinjen. På fältkartan motsvarar siffrorna raderna i listan. Klicka på en siffra för att titta närmare eller på **Visa förslaget** för att se hela urvalet.
3. Växla mellan **Före** och **Med förslag** med samma kamera. Kryssa ur de delar du vill lämna obebyggda. **Godkänn valda delar** placerar urvalet. **Ctrl+Z** ångrar hela placeringen och **Ctrl+Y** gör om den.

För att prova samarbetet på en förvald strand väljer du **Ny värld… → Prova agentuppdrag i Borgfors**. Du kan också starta `.\VoxMap.exe --naturhamn` eller välja **Fiskeläge med strandbryn** på din egen markering. Arkitekten väljer en plats för sjöbod, brygga och lastlådor. Naturvårdaren prövar sedan om vass, björk och en ryms på samma strand med fri plats vid landgången. Alla sex delar går att välja var för sig. På en trång strand kan du behöva markera en annan vik.

Håll pekaren över en växt i listan för att läsa avståndet till vatten. På fältkartan visas skyddade terrängrutor med kopparfärgad skraffering. Planeraren kontrollerar även delvis skyddade tomter längs områdets gräns.

Knapparna kör de inbyggda planerarna. Fritextfältet använder lokal Ollama med `qwen3.5:4b`. Prova *Skapa ett fiskeläge med strandbryn* och välj **Skapa förslag**.

### Bygg en fiskeby

Öppna PowerShell i mappen där du sparade programmet och kör `.\VoxMap.exe --fiskeby` för att granska den förvalda stranden i Borgfors. På en egen karta väljer du **Agenter**, markerar en strand med byggbar mark en bit inåt land och väljer **Planera fiskeby**. Med lokal Ollama kan du också skriva *Bygg en fiskeby med bostäder och gångvägar till bryggan*.

Förslaget innehåller en fiskarstuga och en korsvirkesgård samt fiskelägets fyra delar. Prova att kryssa ur **Korsvirkesgård med stig**. Stigen från fiskarstugans trappa till bryggfästet ligger kvar. Välj **Godkänn valda delar** för att bygga urvalet eller **Avbryt** för att lämna stranden orörd.

Efter godkännandet kan du flytta husen med **Markera** och lägga om stigarna med vägverktyget och suddgummit i **Bygg**. Stigarna ligger kvar i marken när ett hus flyttas. **Ctrl+Z** direkt efter placeringen ångrar hus och stigar tillsammans. Projekt som innehåller fiskarstugan sparas i format 14. [Öppna provvärlden](assets/Borgfors-fiskeby.voxmap) · [Bild från voxelvyn](assets/Borgfors-fiskeby.png)

### Planera ett fiskeläge

1. Öppna **Borgfors → Agenter** och markera två motsatta hörn kring en strand med både vatten och ledig mark. Panelen räknar land, vatten och strandnära land inom markeringen.
2. Välj **Planera fiskeläge** för att använda den inbyggda planeraren direkt. Med lokal Ollama kan du också skriva *Skapa ett litet fiskeläge* och välja **Skapa förslag**.
3. Välj **Visa förslaget**. Bryggans ytterände ska ligga i vattnet och sjöbodens dörr ska vetta mot landfästet. Kryssa ur exempelvis **Lastlådor** och se dem försvinna ur förhandsvisningen. **Avbryt** lämnar världen som den var.
4. Välj **Godkänn valda delar** för att bygga. **Ctrl+Z** ångrar hela placeringen och **Ctrl+Y** återställer den. Med **Markera** kan du sedan flytta eller vrida varje objekt för sig.

För att prova en förvald strand i Borgfors, kör `.\VoxMap.exe --fiskelage`. Det öppnar kartan med ett förslag som väntar på ditt godkännande. [Färdigt fiskeläge i Borgfors](assets/Borgfors-fiskelage.voxmap) · [Närbild från voxelvyn](assets/Borgfors-fiskelage.png)

### Skydda mark i atlasen

Välj **Atlas → Rita område → Skyddsområde**, ge området ett namn, klicka längs gränsen och välj **Spara ändring**. Strandassistenten håller objekten och stigarna utanför den orange gränsen. Du kan fortfarande redigera platsen för hand. Skyddsområden kräver minst projektformat 13. Om du vill ta bort skyddet och behålla namnet och gränsen öppnar du området i atlasen och byter typ till **Område**.

### Placera ett enskilt objekt

1. Öppna **Ny värld → Borgfors** och välj **Agenter** i vänsterpanelen. Du kan också starta direkt i detta läge med `.\VoxMap.exe --strandassistent`.
2. Klicka på två motsatta hörn runt en strandremsa med både vatten och ledig mark. En markering får vara högst 64 × 64 terrängrutor. På en karta med namngivna atlasområden går det också att välja ett område från listan.
3. Skriv till exempel *Placera en sjöbod nära vattnet*, *Plantera en vassrugge vid stranden* eller *Lägg en liten strandsten vid vattnet* och välj **Skapa förslag**. Assistenten använder lokal Ollama med modellen `qwen3.5:4b`. Om anslutningen saknas, starta Ollama och kontrollera modellen med `ollama list`.
4. Den ljusgröna modellen visar placeringen. Välj **Visa förslaget** för närbild. **Godkänn placering** gör objektet redigerbart med de vanliga byggverktygen. **Avbryt** tar bort förslaget. Ett byte till ett annat verktyg avslutar också uppdraget.
5. **Ctrl+Z** ångrar placeringen och **Ctrl+Y** gör om den. Använd **Spara som** för att behålla en egen kopia av Borgfors.

Du kan även välja **Bygg → Objektbibliotek → Förlaga → Strandsten**. Tryck **R** för att vrida stenen och klicka för att placera den. En sparad värld med strandstenen kräver minst projektformat 12 och öppnas med VoxMap 0.3.6.

Provvärlden öppnas vid sjöboden i Borgfors. Välj **Markera** och klicka på den grå stenen på stranden för att flytta eller vrida den. [Öppna provvärlden](assets/Borgfors-strandsten.voxmap) · [Se närbilden](assets/Borgfors-strandsten.png)

## Namnge världen, orter och områden

- **Byt namn på en ort.** Öppna **Atlas** i sidopanelen eller tryck **6**. Välj orten i listan eller klicka på dess markör i kartan. Skriv namnet, välj **By** eller **Stad** och klicka på **Spara ändring**. En stad har en extra ring runt ortssymbolen. Via **Ny ort** kan du skapa en ny markör på torr mark.
- **Namnge hela kartan.** Välj **Atlas → Ändra världens namn…**. Världsnamnet visas i verktygsraden och sparas inne i projektet. Använd **Spara som** om även filen ska få ett nytt namn.
- **Skapa ett landskap eller land.** Välj **Rita område**, ange namn och välj **Landskap**, **Land** eller **Område**. Klicka längs gränsen. Minst tre hörn behövs. **Spara ändring** sluter gränsen. Du kan använda **Ångra hörn** medan du ritar. Gränser för olika områden får överlappa, så att ett landskap kan ligga inuti ett land.
- **Ändra ett område.** Välj det i atlaslistan för att byta namn, ändra typ, rita om gränsen eller ta bort det. **Visa området** passar in gränsen i kartvyn. Med atlaslistan öppen kan du även klicka inuti området. Där flera områden överlappar väljs det minsta.
- **Spara och exportera.** **Ctrl+Z** ångrar och **Ctrl+Y** gör om. **Ctrl+S** skriver ändringarna till projektfilen. I **Vyer** kan du kryssa för **Ortnamn och områden i PNG** före export. Kartvyn visar gränser och namn, voxelvyn visar namnen. Text som redan finns i en importerad bild tillhör bildens pixlar.

## Börja i den färdiga världen

1. Starta VoxMap och välj **Ny värld → Borgfors**. Du kan även öppna [Borgfors.voxmap](assets/Borgfors.voxmap) med **Ctrl+O**. Använd **Spara som** för att ge din egen version ett namn.
2. Öppna **Vyer → Bron och byn**. Välj **Markera**, klicka på ett hus och dra det till en ledig tomt. Piltangenterna finjusterar placeringen. **R** vrider objektet ett kvarts varv. **Ctrl+Z** ångrar och **Ctrl+Y** gör om.
3. Växla till **Skogsbrynet**. Välj **Terräng → Måla biom → Skog**. Prova **Tätt** och **Gran** på sluttningen. Byt till **Glest** och **Björk** längs vattnet. **Glänta** öppnar skogen där du drar penseln. En liten rund pensel ger plats för en stig mellan träden. **Ctrl+Z** tar tillbaka hela penseldraget.
4. **Panorera** eller högerdra för att förflytta dig. Rulla över platsen du vill undersöka. **Tab** växlar projektion på samma plats. **Hela kartan** visar kontinenten, och **Vyer → Floddalen** tar dig till borgen igen.

I **Floddalen** kan du växla **Solljus** och **Dis i fjärran** var för sig i voxelvyn. Med solljus syns bergens skuggor över sluttningarna. Diset gör avlägsna kammar ljusare och svalare. När du zoomar in för att bygga avtar diset helt. Båda valen följer med i bildexporten.

Välj **Terräng → Måla biom → Öppen gräsmark** för att måla en äng. Vid **Vyer → Skogsbrynet** kan du zooma in på gläntan mellan björkarna för att se strån och klöverblad. Tryck **7** och klicka på gläntan för att se marken från gånghöjd.

På en egen karta kan du dra en **Bergsrygg** med **Forma mark** och tippa vyn för att se hur bergslagren följer sluttningen. Måla vatten med sjöpenseln och zooma in vid stranden för att se bottenfärgen och de korta vågorna. I **Borgfors → Vyer → Gårdsgatan** finns halm, tegel och skiffer att jämföra i samma ljus. [Se materialen i dalen, på gården och i gångläget](assets/Borgfors-materialdjup.jpg)

I **Vyer → Gårdsgatan** syns gårdens trappa och odlingslådor samt smedjans städ och öppna arbetsbås. För att prova dem på en egen karta väljer du **Bygg → Objektbibliotek** och söker efter **Korsvirkesgård** eller **Bysmedja**. **Rotera (R)** vrider både miniatyren och förlagan som placeras vid nästa klick. För ett fristående staket väljer du **Flätgärde**. Materialet **Pilflätning** finns även under **Byggblock → Material**.

För en naturlig strand, dra en sjö genom ett gräs- eller skogsområde och zooma in. Fuktig jord, grus, småsten och växtlighet följer strandkanten. Lågt sly växer glesare nära vattnet. Placera en **Vassrugge** på den torra delen för att bestämma exakt var vassen ska stå.

För att flytta ett enda träd väljer du **Markera** och klickar på kronan i byggzoom. Välj **Flytta objekt** och klicka på en ledig plats. Trädet behåller sina grenar och blir ett eget objekt, även när du öppnar världen igen. **Ctrl+Z** sätter tillbaka trädet i beståndet. När du målar en större yta kan du använda **Återställ grundbiom** för att få tillbaka grundkartans växtlighet.

## Bygg en egen dal från ett frö

Följande recept utgår från scenens faktiska ankare och penselvärden. Positionsfältet visas längst ned när du pekar i kartan. Arbeta gärna uppifrån för att lägga ut terrängen och byt till voxelvy när du vill se höjd och proportioner.

| Moment | Gör så här |
| --- | --- |
| Grund och byggmark | Välj **Ny värld → Skapa landskap**, ange frö **84219** och gå till **X 512, Y 384** i kontinentens mitt. Med **Forma mark → Plana ut**, rund radie **18**, hårdhet **0,78** och målhöjd **14** får du plats för båda stränderna. |
| Skog och odling | Måla **Skog** runt mitten med radie **21**. Lägg mörkare **Barrskog** kring **505, 377** och **520, 379**. Måla **Öppen gräsmark** runt **509, 380** och **513, 389** och en fläck **Åker** vid **517, 391** med radie cirka **2,6**. Gör mjuka övergångar med lägre hårdhet. |
| Skogsbrynet vid vattnet | Måla blandad skog vid **521, 381** med radie **4** och täthet **88 %**. Måla gran kring **517, 382** och ek kring **523, 381** med radie drygt **2** och täthet runt **80 %**. Lägg björk vid **520, 384** med täthet **58 %**. Öppna en liten **Glänta** vid **521, 383**. |
| Bortre bergskammen | Välj **Forma mark → Bergsrygg**, radie **5,9**, styrka **44** och branthet **0,37**. Dra från **504, 370** förbi **507, 368**, **512, 370** och **519, 367** till **524,5, 369**. Ett klick ger en topp. Ett sammanhängande drag skapar toppar och sadlar och kan ångras i ett steg. |
| Förbergen och passet | Välj styrka **35** och branthet **0,36**. Dra den vänstra ryggen från **496, 378,5** via **500,5, 376** och **503, 377,5** till **505,5, 375**. Använd sedan radie **4,8**, styrka **25** och branthet **0,31** för det högra förberget mellan **524, 379,5** och **529, 374**. Lämna skogen mellan ryggarna för ett öppet pass bakom borgen. |
| Floden | Välj **Sjö** med radie cirka **1,3**. Börja nära **512, 385,5** och dra ett sammanhängande slingrande stråk ungefär 21 rutor åt vardera hållet. Fortsätt från redan målat vatten för att behålla nivån. I provscenen ligger ytan på **12**. En enda vattennivå gäller per penseldrag. |
| Bro och vägar | Under **Bygg → Väg**, välj bredd **5**, fäststeg **1/16** och lägg sträckor fram till stränderna. **Esc** avslutar vägdragningen. I **Objektbibliotek** söker du **Valvbro**. För provscenens riktning ligger första landfästet vid **512, 383,375** och det andra fyra rutor längre mot ökande Y. En grön förhandsvisning visar en giltig placering. |
| Borg och by | Lägg en **Tornborg** kring **509, 380**. Sätt en **Korsvirkesgård** och en **Bysmedja** bredvid varandra söder om bron, ungefär vid **509, 388** och **511, 388**. Lägg fyra små hus, marknadsstånd, sjöbod, tunnor och lådor längs väggrenarna. Bygg ett flätgärde vid åkern och placera en vassrugge på vardera stranden. Under **Terräng → By / stad** anger du ortnamnet och avmarkerar **Placera byhus**. |

Den som behöver exakt samma utgångsläge kan välja **Ny värld → Borgfors**. Då kör editorn det fullständiga receptet med samma terrängpenslar, vägverktyg och placeringskontroller. Kartan kan redigeras direkt. [Scenrecept i koden](src/example.rs)

## Arbeta på en egen ritad karta

Öppna **Ny värld → Importera kartbild…**, välj PNG eller JPEG och kontrollera förhandsvisningen. Färgproven påverkar hela kartans tolkning av liknande färger. När du har skapat världen kan du rätta en enskild åker eller skog med **Måla biom**. I kartvyn behöver **Kartbild** vara avmarkerad för att penseln ska arbeta på terrängen.

Höjdpenseln har lägena **Höj**, **Bergsrygg**, **Sänk**, **Plana ut**, **Jämna till** och **Terrassera**. Bergsryggen bevarar vattendrag och tar hänsyn till basalt och sandsten i underlaget. Biompenseln erbjuder öppen mark, skog, barrskog, djungel, åker, öken, bar jord, granit, basalt och sandsten. Använd hård fyrkantspensel för ett fält eller en byggtomt. Rund pensel med mjuk kant ger oregelbundna skogsbryn. **Höj** tar upp ny mark ur en målad sjö. Havet och de ursprungliga kontinentgränserna styrs av grundkartan.

## Spara vyer och dela en bild

Under **Vyer** anger du ett unikt namn och väljer **Spara kameraläge**. Både kartvy och voxelvy kan sparas. Klicka på namnet för att återvända. **Ctrl+S** skriver kameror och värld till projektfilen. Upp till 32 vyer kan följa med varje projekt.

Välj en vy, justera fönstret till önskad storlek och välj **Vyer → Exportera vy som PNG…**. Bilden innehåller världsvyn med dess aktuella material och ljus i den synliga ytans pixelupplösning. Ortnamn och geografiska områden är ett tillval. Menyer, penselmarkör och skalstock utelämnas. Dagens export saknar separata behörigheter för spelare och spelledare. [Exempel från exportsystemet](assets/Borgfors-byn.png)
