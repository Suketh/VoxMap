# Roadmap för VoxMap

Målet är att en spelledare ska kunna forma en hel kontinent och sedan bygga en trovärdig plats på samma karta. Vi föreslår att arbetet börjar i byn, där det i dag är lätt att lägga till en stuga men svårt att flytta den efteråt.

## Utgångsläge i v0.1.0

| Område | Går att prova i utgåvan |
| --- | --- |
| Kontinent | Öppna Bellaria eller generera ett landskap från ett frö. Måla berg och sjöar, sätt ut byar och växla kartlager. |
| Närbild | Öppna Lindeby och redigera hus, vägar, murar, träd och skog. Varje terrängruta rymmer 16 × 16 byggceller. |
| Projektfiler | Spara och öppna lokala kartor, återvänd till kamerans läge och läs äldre projekt i formatversion 1. |

En byggcell rymmer i dag en stapel med underkant och två materialskikt. Det påverkar vilka konstruktioner som går att beskriva, exempelvis ett gångbart brospann ovanför en separat byggd yta. [README och provkarta](README.md) · [Byggmodell](src/building.rs)

## Föreslagen utvecklingsordning

| Prioritet | Vad användaren ska kunna göra | Så kan en medutvecklare visa att det fungerar |
| --- | --- | --- |
| 1. Redigera en byggnad i efterhand | Markera ett befintligt hus, flytta det eller vrid det medan grannhus och väg ligger kvar. | Flytta en stuga i Lindeby, ångra i ett steg, gör om och öppna den sparade kartan igen. Prova även med äldre kartor där husen bara är sparade som byggceller. |
| 2. Behålla flytet i stora världar | Zooma från en kontinent till en tät by och dra en lång väg med följsam förhandsvisning. | Mät bildtid och minnesanvändning vid samma kameraåkning i Bellaria, Lindeby och en tät skog. Jämför före och efter på samma dator. Välj vilka delar av renderingen som ska optimeras utifrån mätningen. |
| 3. Skapa eget kartunderlag och egna biomer | Hämta in en egen kontinentbild, ange kustlinjen och måla exempelvis skog, myr och öppet gräsland över större områden. | Skapa ett projekt från en liten PNG och måla två biomer intill varandra. Öppna projektet på en annan dator och kontrollera kust, material och övergången mellan biomer i båda vyerna. |
| 4. Bygga över och under samma plats | Lägg ett brospann över en väg eller ett vattendrag och redigera de två nivåerna var för sig. | Prova en modell med flera höjdintervall per byggcell. Kontrollera träffyta, ångra och återöppning för både bron och en karta från v0.1.0 innan sparformatet ändras. |

## Tre avgränsade startuppgifter

- **Visa byggmaterial under pekaren.** Lägg till materialnamnet intill koordinaterna i byggläget. Prova genom att peka på ett skiffertak, en mur och tom mark i Lindeby. Börja i [editor.rs](src/editor.rs) och [build_ui.rs](src/editor/build_ui.rs).
- **Gör prestandamätningar jämförbara.** Beskriv en kort kameratur och byggsekvens i Lindeby. Anteckna fönsterstorlek, zoom, hårdvara, byggprofil och hur bildtiderna mättes, så att nästa person kan upprepa försöket. Börja med [exempelscenen](src/example.rs).
- **Kör projektkontroller på GitHub.** Lägg till en Windows-körning för formatering, Clippy och tester när en pull request öppnas. Verifiera att ett rent utcheckat repo kan bygga Bellaria och köra testerna med låsta beroenden. Kommandona finns i [README](README.md#bidra).

## Beslut inför kommande versioner

- Hur ska en byggnad kännas igen efter att användaren har ändrat enskilda byggceller? Prova att flytta en stuga med ombyggd entré innan vi bestämmer hur filformatet ska beskriva en byggnad.
- Ska ett importerat kartunderlag bäddas in i projektfilen eller följa med som en separat fil? En karta som flyttas mellan två datorer ger ett konkret testfall.
- Vilka licenser ska gälla för källkoden, Bellaria-kartan och övrig grafik? Projektägaren behöver ange villkoren för respektive del.

För att ta en uppgift, leta upp eller öppna ett ärende och beskriv vilket arbetsmoment du vill förbättra. Länka ärendet från din pull request så går det att följa förslaget från kartutsnitt till färdig ändring. [GitHub Issues](https://github.com/Suketh/VoxMap/issues)
