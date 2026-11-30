# Arkitektur

VoxMap är ett lokalt Windowsprogram i Rust. Eframe äger fönstret och OpenGL-kontexten, egui sköter verktygen och Glow ritar den isometriska projektionen. Samma värld kan ses uppifrån och från den fasta sneda kameran. En redigering i den ena vyn blir omedelbart tillgänglig i den andra.

## Från penseldrag till bild

1. `editor.rs` samlar pekarhändelser till ett helt drag. `terrain::pick_ground` träffar marken även när ett träd står framför den. `sculpt.rs` beräknar vikt från form, radie och hårdhet och sparar cellernas läge före draget. Utjämning läser ursprungliga grannhöjder så att ett långsamt drag inte fortplantar sig genom sin egen nya höjddata.
2. `world.rs` håller ett oföränderligt kartunderlag, glesa ändringar, byggnader, orter och bokmärken. `World::set` markerar ändrade rutor. `flush` beräknar färger, kantzon och berörda föräldrar i upplösningspyramiden. Varje förälder behåller barnens täckningsviktade färg och tar över en biom om den täcker mer än halva underlaget. Vid ångring kan den importerade materialfördelningen återställas från grundkartan.
3. `landscape.rs` beräknar strandens lutning och grundvattnets färg mellan rutor. `import.rs` och `ambient.rs` bidrar med materialklasser, vegetation respektive synliga effekter. Målade biomer kan ersätta den importerade vegetationen på en enda plats.
4. `terrain.rs` väljer detaljnivå och skapar synliga trianglar med en gemensam materialatlas. Vid panorering på voxelvyns detaljnivåer 0–3 återanvänder `terrain/pan.rs` terrängprover och färdiga ytor i block om 16 × 16 kolumner. På nivå 0 motsvarar varje kolumn en byggcell. En ny skala kräver nya trianglar, och block som lämnar utsnittets beräkningsområde rensas vid nästa panorering. En terrängändring eller ett byte av byggrevision gör den befintliga vycachen ogiltig. `terrain/alpine.rs` beräknar bergens sten- och snöytor före belysningen.
5. `sunlight.rs` behandlar den färdiga voxelvyn. På landskapsavstånd använder ljuspasset en lokal höjdtextur på 160 × 160 texlar med två kanaler. Mark och överyta ger terrängskugga respektive avstånd till det synliga landskapet. Höjdtexturen återanvänds tills underlaget eller täckningen ändras.
6. `editor/views_ui.rs` ritar världsvyn genom samma kod under PNG-exporten. Den väntar tills fönstersystemet faktiskt har lämnat tillbaka den rena bildrutan, beskär med skärmens pixeltäthet och skriver en temporär PNG som sedan ersätter målfilen.

## Underlag, byggnader och historik

För översikten samplar `cartography/regional.rs` tio filtrerade materialfamiljer i världsrutor. Kartans och minikartans bilddata uppdateras från samma texlar. Voxelvyn använder materialet vid samma världskoordinater och tonar in närbildsstrukturen över en följd av zoomsteg. `materials/micro.rs` bygger närmaterialen i den gemensamma atlasen när programmet startar. [Materialens skala och riktning](ASSET_GUIDELINES.md#material-i-flera-skalor)

| Ansvar | Representation | Viktig egenskap |
| --- | --- | --- |
| Grundkarta | Bellaria, fröbaserad kontinent eller inbäddad importerad rasterbild | Generatorvariant och importregler följer projektet. |
| Terräng | Höjd 0–96, täckning, vatten, färg och valfri lokal biom. Finaste terrängnivån indexeras radvis. | Penseldrag berör bara celler inom sin yta. Den täta grundkartan och dess översiktsnivåer finns i minnet. |
| Konstruktion | Sju glesa byggnivåer. En terrängruta rymmer 16 × 16 byggceller. Varje kolumn beskriver underkant, materialgräns och överkant. | `building::design` skapar en placeringsplan. `World::place_stamp` tillämpar planen och registrerar ägda celler. |
| Objekt | `presets.rs` ger form och material. `houses.rs` håller identitet, ankare, riktning, golv och tidigare underlag. | Flytt och rotation återställer exempelvis vägen som låg under ett stånd. Ett öppet brospann kan ritas. Separata våningsplan i samma cell kräver en utbyggd modell. |
| Redigeringshistorik | Kommandon med före- och eftervärden samt revisionsnummer | Högst 80 steg per öppen session. Ett penseldrag är ett steg. Rörelse med kameran är fri, medan tillägg eller borttagning av sparade vyer kan ångras. |

## Strandassistentens ändringsförslag

`editor/shore_ui.rs` håller markeringen, uppdraget och användarens urval. När området väljs räknar `shore/survey.rs` land, vatten och strandnära land innanför polygonen. För fritext får lokal Ollama instruktionen, områdets mått och dessa tre antal. Modellens strukturerade svar väljer ett känt uppdrag eller anger att uppdraget saknar stöd. Anropet körs på en egen tråd och kan avbrytas. Knapparna för fiskeläge, fiskeby, strandbryn och fiskeläge med strandbryn startar samma platssökningar direkt. [Ollamas strukturerade svar](https://docs.ollama.com/capabilities/structured-outputs)

`shore/fishing.rs` provar bryggfästen i fyra riktningar och placerar bod, last och vass i förhållande till landfästet. Den valda regionen avgränsar arbetet. Varje tomt kontrolleras med `building::design`, befintliga byggceller och skyddsområden. Gränskontakt räknas som skyddad mark. Bryggans spets ska nå vatten och den korta gången till boden ska vara fri. Sökningen lämnar regelbundet tillbaka kontrollen till gränssnittet.

I fiskebyn har varje bostadsförslag en egen väg från dörren till bryggfästet. Förhandsvisningen slår samman de valda vägarnas byggceller så att en gemensam sträcka ritas en gång. Vid godkännande kontrollerar `shore/batch.rs` hela urvalet mot den aktuella världen före första skrivningen. Objekten får egna identiteter och vägarnas markceller kan ändras med vägpenseln eller suddas. Världen uppdaterar bygglagret en gång och ett gemensamt `Command::Houses` hamnar i historiken.

`shore/naturalist.rs` prövar tre planteringslägen i olika avståndsband från vatten. `shore/cooperation.rs` tar en hamntomt från Arkitektens sökning och låter Naturvårdaren prova intilliggande mark. Växterna måste rymmas utanför hamntomterna och bryggans landgång. Planeraren kontrollerar en torr förbindelse till landfästet och kan begära nästa hamntomt. Båda sökningarna gör små arbetspass mellan bildrutorna.

`editor/shore_map.rs` visar terräng och skyddsområden inom urvalet samt en numrerad punkt för varje förslag. Vid ändrat urval bygger editorn om den gemensamma planen. Voxelrenderaren väver in dess halvtransparenta material i terrängens djupordning, även när panoreringen återanvänder cachade kolumner. Förslaget stannar i editorn fram till godkännandet.

## Projektformat

En `.voxmap` är JSON. `project.rs` bygger en ny värld vid läsning och validerar underlag, storlek, höjder, koordinater, ägarskap och kamera före byte av aktivt projekt. Sparning skriver och synkar en temporär fil i målkatalogen innan den ersätter målfilen.

| Innehåll | Hur det sparas |
| --- | --- |
| Grund | `source`, `size`, eventuellt `seed` eller `image`. Bildimport bäddar in PNG i arbetsupplösning och färgprov. `landskap/v1` och `landskap/v2` har olika generatorer. |
| Terräng och bebyggelse | `edits` är en tabell med index `y × bredd + x` och objekt med `height`, `lake` och valfri `biome`. Byggkolumner packas i `construction`. `houses` och `villages` sparar objekt respektive ortnamn. |
| Kamera | `camera` anger mittpunkt, skala och projektion. `views` är en valfri lista med namn och kameror. Högst 32 unika namn, vardera högst 48 tecken. |
| Atlas | Valfritt världsnamn i `name`, stadstyp i `villages[].city` och namngivna polygoner i `regions`. Varje region har namn, typ och 3–128 hörn i terrängkoordinater. Självkorsande gränser avvisas. Äldre orter läses som byar. |
| Version | Integrationsbygget läser 1–15 och skriver 5–15 efter innehåll. Nyare bildtolkning kräver minst 6, stånd minst 7, polarvärldar och kustobjekt minst 8. Målade biomer, bokmärken, borg eller valvbro kräver minst 9. Namngiven värld, stad eller region kräver minst 10. Gårdsförlagor, vass och pilflätning kräver 11, strandstenens material 12, skyddsområden 13 och fiskarstugan 14. En vriden kamera, en utökad hustyp eller bystil samt källan `landskap/fork-v1` kräver 15. |

Vid nästa stora formatändring behöver separata världsregioner och objekt få stabila länkar som även kan användas av en framtida encyklopedi. Chunkcachning för rendering kan däremot utvecklas oberoende av lagringsformatet. [Testscener och uppmätta kostnader](PERFORMANCE.md)
