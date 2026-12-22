# Gevecht

Een klap doet pas zijn volle schade als je wapen herladen is. Wacht tussen je slagen, sla terwijl je valt voor een voltreffer, en laat harnas en schild opvangen wat de wezens teruggeven. Elk wapen staat op de [[page:weapons|wapenpagina]], elk stuk harnas op de [[page:armour|harnaspagina]].

## Van dichtbij

Klik met links op een wezen binnen bereik om het te slaan. Met een zwaard, een [[Spear]], de strijdknots en een [[Dagger]] kun je alleen slaan: ze breken geen blok behalve een bed. De schade van een klap wordt in vier stappen berekend:

1. **De schade van het wapen**: 1 met de blote hand of met iets wat geen wapen is, plus 1 per niveau van Scherpte.
2. **Effecten**: [[effect:Strength]] telt er 3 per niveau bij op, [[effect:Weakness]] haalt er 2 per niveau af, nooit onder 1.
3. **Het herladen**: een volle klap doet alles, een klap die meteen volgt maar een vijfde. Ertussenin groeit de schade met het kwadraat van de lading: half herladen geeft 40%.
4. **Een voltreffer** vermenigvuldigt het resultaat met 1,5. Elke klap doet minstens 1.

### Wapens en herladen

Houd je de knop ingedrukt, dan sla je opnieuw zodra het wapen herladen is. Wissel je van voorwerp, dan begint het herladen weer van nul. Een blote hand herlaadt in 0,4 s.

{{table combat.melee | Wapen | Schade | Herladen | Schade per seconde | Slijtage per klap | Duurzaamheid | Geen | Slijt nooit}}

Zwaarden doen 4, bijlen 6 en het andere gereedschap 2, plus 1 voor steen of brons, 2 voor ijzer en 3 voor diamant; hout en goud voegen niets toe. Het houweel staat ook voor de schep en de schoffel, die even hard slaan.

### Voltreffers

Een klap die minstens 90% herladen is terwijl je **valt** (in de lucht, omlaag, niet vliegend of zwemmend) is een voltreffer: **x1,5 schade**. Spring, en sla op weg naar beneden.

### Zwaaien

Een klap met het zwaard die minstens 90% herladen is terwijl je **op de grond** staat, veegt ook rond: elk ander wezen binnen 2 blokken van het doel, en voor je, krijgt een derde van de schade (minstens 1).

### Bereik en terugslag

- Je raakt wezens tot **3 blokken** van je ogen, of **5 met een speer**.
- Een volle klap gooit het wezen terug met 6 blokken per seconde, een gehaaste half zo hard. De strijdknots gooit 2,2 keer zo ver.
- Een wezen dat je raakt, kan 0,5 s lang niet opnieuw gewond raken, en een dier dat je raakt, vlucht 5 s.
- Een klap op een andere speler wordt beoordeeld waar je scherm die toonde, tot 300 ms terug: door je ping mis je geen speler die je op je scherm raakt. Of de ander gewond raakt, met een schild pareert of nog veilig is na een treffer, wordt beoordeeld zoals het nu is, en een speler die intussen achter een muur of buiten bereik kwam, wordt niet geraakt.
- Een klap die de server bevestigt, houdt het beeld even vast, langer bij een voltreffer, een neergeslagen schild of een dodelijke klap, met vonken aan de geraakte kant: wit, goud bij een voltreffer, blauw bij een klap die een schild tegenhield, houtsplinters bij een neergeslagen schild. Een klap die jij krijgt, toont zijn kant als een rode streep rond het vizier. Elk wapen suist als het zwaait en laat een spoor van zijn kling achter, in de kleur van je team, en een klap klinkt naar het harnas waarop hij landt.
- De schors van de [[mob:Stumpling]] pareert klappen van voren. Een bijl slaat zijn dekking 4 seconden opzij, en bijlen doen hem 1,5 keer hun schade.

### Slijtage van wapens

Elke klap die raak is, slijt een zwaard, de strijdknots of de [[Dagger]] met 1, en al het andere gereedschap met 2: een bijl of een houweel als wapen slijt twee keer zo snel. De speer en de werpbijl slijten nooit. Repareer versleten wapens aan het [[Anvil]] (zie [[page:enchanting|betoveren en het aambeeld]]).

## Gekruiste klingen

De regel /gamerule combat bepaalt hoe spelers vechten: **crossed** (gekruiste klingen, de standaard) of **classic** (klassiek). Alles hierboven zijn de klassieke regels; met gekruiste klingen, die elke wereld gebruikt tenzij een operator klassiek instelt, vecht een wapen zo:

### Ritme

- Er zijn geen gehaaste klappen: een klik slaat pas als het wapen herladen is, altijd met volle schade. Een klik die hoogstens 0,15 s te vroeg komt, wordt onthouden en slaat zodra het kan.
- De herlaadmeter onder het vizier wordt **goud** als hij vol is, 0,25 s lang: een klap in dat venster vormt een combo. De derde klap op rij is een **afmaker**: hij haalt 0,12 s uit, wat je tegenstander ziet, gooit twee keer zo ver en omhoog, verdooft langer, en je volgende klap wacht 0,2 s extra.
- Een klap in de lucht na 0,25 s vallen of springen is een **luchtklap**: x1,25 schade. Voltreffers uit een sprong zijn er niet meer.

### Ingehouden klap

Houd de knop 0,26 s ingedrukt om de ingehouden klap van je wapen te laden; de kling gloeit goud voor iedereen. Laat los na 0,44 s laden, 0,7 s ingedrukt in totaal, en hij slaat, zodra het wapen herladen is (zie Arsenaal hieronder; het zwaard doet een **uitval**: een schermpas van anderhalf blok over de grond, dan een zware klap, x1,35 schade, een worp van 8 blokken per seconde, 45 houding; laat je los in de lucht, dan vervalt de uitval). Laat je eerder los, dan sloeg alleen de eerste klap. Je dekking heffen tijdens het laden is een **schijnbeweging**: ze kost je 15 houding.

Tijdens het laden loop je op ongeveer twee derde van je snelheid, behalve met een speer. Je wapen gaat in je hand naar achteren en de meter onder het vizier vult zich met amber; eenmaal geladen wordt de meter goud, trilt het wapen en klinkt er een klik. Zolang je klik het blok breekt waar je op mikt, zoals een bijl op een boom, hak je en laadt er niets.

### Dekking en pareren

- Houd de gebruiksknop ingedrukt met een zwaard, een speer of een dolk en zonder schild in je andere hand om je **dekking** te heffen: ze staat meteen, **halveert de schade** van elke klap op je voorste helft, die je ook niet verdooft, en je loopt op een derde van je snelheid. Schoten houdt ze niet tegen.
- Een dekking die **0,17 s of minder** voor een klap omhooggaat, is een **perfecte parade**: nog steeds de halve schade, maar geen verlies van houding, een gouden flits en een belletje, en je aanvaller wankelt 0,6 s. Je volgende klap op hem binnen 1,1 s is een **riposte**: x1,5 schade.
- Een schild houdt de schade helemaal tegen. Het gaat ook meteen omhoog, en verliest half zoveel houding. Een perfecte parade ermee laat niemand wankelen, maar stuurt een pijl terug waar hij vandaan kwam.
- Ook tegen wezens halveert de dekking een klap en houdt het schild hem tegen; na een perfecte parade wacht het wezen voor het weer slaat.

### Houding

Je houding telt 100 punten, onder de herlaadmeter te zien zolang ze niet vol is. Elke klap op je dekking haalt er iets af: 18 voor een gewone klap, 30 voor een afmaker, 45 voor een uitval, 35 voor een houw, 40 voor een duikklap of een zware klap van een wezen; een bijl haalt er 1,6 keer zoveel af, en een schild verliest de helft. Twee houwen van een bijl breken een volle dekking: geen ander wapen doet dat in twee klappen. Ze komt terug met 28 per seconde na 0,9 s zonder dekking. Bij 0 **breekt je dekking**: je wankelt 0,95 s, een klap op jou binnen 1,3 s is een riposte, en je houding gaat terug naar 55. Dit vervangt de 5 seconden waarin een schild neergeslagen was.

### Verdoving

Een speler die door een andere geraakt wordt, heeft geen moment waarop hij onaantastbaar is: hij is juist **verdoofd**, 0,23 s na een gewone klap, 0,52 s na een afmaker en 0,48 s na een ingehouden klap. Wie verdoofd is of wankelt, kan niet slaan, dekken of glijden, en beweegt langzaam. Elke klap van een combo doet 15% minder dan de vorige (x0,85, x0,72...), tot het doelwit weer op de grond staat en niet meer verdoofd is. Klappen van wezens, vallen en vuur geven nog wel een onaantastbaar moment.

### Levende terugslag

- Een klap **telt** zijn duw **op** bij hoe je al bewoog in plaats van dat te vervangen: naar je tegenstander toe rennen haalt er iets af, een klap in de lucht boven op een andere gooit verder. Een gewone klap gooit ongeveer een blok en een kwart, een afmaker ongeveer negen. Sluipen halveert de worp niet meer.
- Word je geworpen, houd dan een richting ingedrukt om de worp te buigen: mee vlieg je een vijfde verder, ertegenin een vijfde minder ver, dwars een beetje naar die kant.
- **Opvangen**: druk tijdens een worp minder dan 0,22 s voor je landt op de toets voor glijden en rollen, en je staat meteen weer op in een rol, in de richting die je ingedrukt houdt, zonder verdoving, met de combo voorbij en 0,22 s onaantastbaar. Kniebeschermers heb je er niet voor nodig. Het halveert ook de val, behalve in De Pas, waar niets een val verzacht.
- **Muurklap**: word je sneller dan 6,5 blokken per seconde tegen een muur gegooid (een afmaker, een ingehouden klap, de strijdknots), dan plet je ertegenaan in stof en splinters: 0,65 s uitgeschakeld, zonder te kunnen bewegen of slaan, en de volgende klap die je binnen 1,1 s krijgt, is een riposte. Ook wezens die jouw klappen tegen een muur gooien, worden geplet: ze blijven even liggen en krijgen x1,5 van je volgende klap.

### Klappen met vaart

- **Vaart**: een klap terwijl je naar je tegenstander toe rent, slaat harder en gooit verder, tot 30%: niets op wandeltempo, meer naarmate je sneller op hem afgaat, alles vanaf 16 blokken per seconde (een glijpartij heuvelaf, een uitval van de Stormvleugels, een zwaai aan de enterhaak). Een klap binnen 0,4 s na een muursprong wint minstens 15%. Een klap die 10% of meer wint, barst uit in warme gloed met een zwaardere dreun. De uitval van het zwaard is een pas op zich en wint niets extra.
- **Ontwijken**: op de grond, met een zwaard, een bijl, een speer, de strijdknots of een dolk, stap je met de toets voor glijden en rollen 3 blokken opzij (2 met een dolk) in de richting die je ingedrukt houdt, of naar achteren als je niets ingedrukt houdt, en 0,15 s lang raakt geen klap van een speler je. Je kunt ontwijken vanuit je dekking, niet als je verdoofd bent, en eens per 0,65 s. Druk je tijdens het sprinten, dan glijd je nog steeds, als je de Glijscheenplaten draagt. Je hebt er geen accessoire voor nodig; waar glijden verboden is, is ontwijken dat ook.
- **Vegen**: glijd je tegen een speler aan, dan veeg je die onderuit, één keer per glijbeweging: 2 schade, opgetild en 0,4 s verdoofd.
- **Duikklap**: houd in de lucht, minstens anderhalf blok boven de grond, sluipen ingedrukt en klik met een slagwapen: je duikt recht omlaag met 24 blokken per seconde. Waar je landt, schudt een schokgolf elke speler en elk wezen binnen 2,8 blokken: x1,2 de schade van je wapen (7 met een ijzeren zwaard), 40 houding van een dekking, 0,56 s verdoving, omhoog en weg gegooid. Geen dekking pareert hem perfect. Daarna herstel je 0,26 s, zonder te kunnen slaan, dekken of ontwijken. Een sprong vanaf vlakke grond is te laag om te duiken.

### Arsenaal

Elk wapen heeft zijn eigen tik, ingehouden klap, duikklap en gebruiksknop:

- **Zwaard**: licht, licht, afmaker; ingehouden de uitval. Een volle klap op de grond veegt ook de spelers naast het doelwit en voor je: elk een derde ervan.
- **Bijl**: ingehouden een **houw** (x1,25 schade, 35 houding, 56 met het gewicht van de bijl): twee ervan breken een volle dekking. Haar duikklap is een smak op de grond, die van een dekking afhaalt zoals haar klappen. De gebruiksknop **haakt** in plaats van te dekken: een geheven dekking of schild tegenover je wordt 1,5 s opzij getrokken, eens per 2,5 s.
- **Speer**: tikken reiken 5 blokken; ingehouden een **stormloop** waarvan de schade groeit met je snelheid naar de tegenstander, tot het dubbele bij 13 blokken per seconde (de helft extra in een sprint). Haar duikklap is een **snoekduik**: x1,5 schade binnen 2 blokken. Haar lange dekking duwt terug wie haar raakt.
- **Strijdknots**: trage klappen die 2,2 keer zo ver gooien; ingehouden een **beving** die elke speler en elk wezen binnen 3 blokken van je voeten schudt (x0,8 schade, omhoog gegooid), alleen op de grond. De duikklap **verplettert** harder van hoger: +10% per gevallen blok voorbij anderhalf blok, tot het dubbele. Dekken kan er niet mee (een schild gaat nog wel omhoog), maar je blijft stevig staan tijdens de slag: van het laden tot 0,35 s na de klap doen de klappen die je krijgt pijn, maar ze verdoven je niet en gooien je niet weg.
- **[[Dagger]]**: snel (0,3 s), licht, en **twee keer zo hard in de rug**: een klap van binnen 60° recht achter je tegenstander. Ingehouden wordt hij **geworpen**: x1,5 schade waar hij landt, en hij valt daar als zichzelf, om weer op te rapen. Zijn duikklap is die van het zwaard, en bij het ontwijken stapt hij 2 blokken.
- **Schild in de hand**: een tik **beukt**: weinig schade, een duw, en de tegenstander wankelt 0,25 s.
- **Blote hand**: een tik **duwt**: 1 punt en een flinke zet, genoeg om een tegenstander van een rand te gooien.

### Voor het publiek

- **Duelbalken**: als twee spelers 3 seconden lang klappen hebben uitgewisseld binnen 8 blokken van elkaar, zonder iemand anders in hun gevecht, komen er balken bovenaan het scherm: van elk de naam, de gezondheid en de houding, en de treffers op rij (vanaf 2, met hoogstens 1,5 s tussen twee). Ze gaan 4 seconden na de laatste uitwisseling weg. Je ziet je eigen duel, anders dat van de speler naar wie je kijkt, anders het dichtstbijzijnde binnen 32 blokken.
- **Hoogtepunten**: een regel links op het scherm zegt 4 seconden lang wie wat met wie deed: een perfecte parade gevolgd door een riposte binnen 1,5 s, een gebroken dekking, een muurklap, een duikklap, en een ring-out (een speler die van een richel geslagen wordt en 4 blokken valt). Je ziet die waar jij in zit, die van de speler naar wie je kijkt, en die binnen 32 blokken.
- **Duelcamera**: als de toeschouwerscamera van een minigame een speler in een duel volgt, brengt ze beide vechters van opzij in beeld, komt ze na een perfecte parade even dichterbij, en vertraagt ze bij de dodelijke klap.
- **Killcam**: haalt een andere speler je neer, dan zie je voor het doodsscherm de laatste 3 seconden opnieuw door diens ogen. Spring of klik om ze over te slaan.
- **[[mob:TrainingDummy|Oefenpop]]**: een pop uit haar spawnei, in Creatief, die nooit valt en boven de hotbar de schade van elke klap meldt en hoe goed hij het ritme van het gouden venster hield. Sluip en klik er met rechts op om haar langzaam terug te laten slaan, om je dekking en je parade te oefenen.
- **Duel**: in de wachtkamer van De Kooi maakt de optie **Regels: Duel** van een spel met twee spelers een duel met gekruiste klingen: best of 3 rondes, geen terugslag om van te vallen en geen midden om te veroveren, gezondheid die niet terugkomt, en een ronde gewonnen door wie het laatst overeind staat, of bij het einde van de tijd door wie meer gezondheid heeft. Het zijpaneel telt de duels die elke speler gewonnen heeft.

## Afstandswapens

Houd de gebruiksknop (rechtsklik) ingedrukt om te spannen, laat los om te schieten.

### Boog

Een [[Bow]] is na 1 seconde helemaal gespannen; laat je los voor 0,15 s, dan schiet hij niets. De pijl vliegt tot 42 blokken per seconde en valt in een boog. Elk niveau van Boogkracht voegt 1 schade toe. Elk schot kost één [[Arrow]] en slijt de boog met 1. Tijdens het spannen loop je op 40% van je snelheid.

{{table combat.arrows | Spannen | Pijlschade}}

### Kruisboog

Een [[Crossbow]] heeft 1,25 s nodig om te laden en schiet alleen als hij helemaal geladen is. Zijn [[Bolt]] doet altijd **11 schade** en gaat door 2 wezens heen voor hij in een derde blijft steken.

### Werpbijl

De [[ThrowingAxe]] haal je tot 0,6 s naar achteren en dan werp je haar: 4 schade bij een snelle worp, 8 bij een volle. Ze valt als zichzelf op de grond, om weer op te rapen. Van dichtbij slaat ze voor 5, in het tempo van een bijl.

### Werpdrankjes

[[SplashPoisonPotion]], [[SplashSlownessPotion]] en [[SplashWeaknessPotion]] werp je zoals de werpbijl (0,6 s voor een volle worp), en ze spatten open waar ze landen. Zelf doen ze geen schade: iedereen binnen 4 blokken krijgt het effect, volledig in het midden en half aan de rand. Zie [[page:alchemy|alchemie]].

Pijlen, bouten en geworpen bijlen raken spelers net zo goed als wezens, en een schild houdt ze tegen. In Creatief kost schieten geen munitie.

## Schild

Houd de gebruiksknop ingedrukt om een [[Shield]] te heffen. Het duurt 0,25 s voor het omhoog is, en zolang het omhoog is loop je op halve snelheid en kun je niet sprinten.

- Het houdt elke klap en elk schot tegen op je **voorste helft**, plat op de grond gemeten.
- Het slijt met de schade die het tegenhoudt (minstens 1 per treffer): 336 punten in totaal.
- De stormloop van een [[mob:Roller]] of de klap van de [[mob:EmberMother]] slaat het 5 seconden neer.
- Het werkt alleen **in een hand**: de hoofdhand, of de **andere hand** terwijl de hoofdhand een zwaard, een bijl, een speer, de strijdknots, een dolk of niets vasthoudt, zodat je tegelijk kunt vechten en blokkeren. Ergens anders op de hotbar doet het niets.
- Je kunt het niet heffen terwijl je rijdt, een boog spant of eten vasthoudt.

## Harnas

Elk punt harnas vangt **4%** van een treffer op. Elk niveau van Bescherming op een stuk voegt er 1% aan toe. Harnaspunten tellen tot 20, en het totaal gaat nooit boven 90%. Wat er onder een heel punt wordt opgevangen, telt mee bij de volgende treffer, dus op de lange duur klopt de vermindering precies.

{{table combat.armour | Materiaal | Helm | Borstplaat | Beenkappen | Laarzen | Volledig harnas | Opgevangen | Leer | Brons | IJzer | Diamant}}

Een volledig diamanten harnas met Bescherming III op alle vier de stukken vangt 76 + 12 = 88% van een treffer op.

### Duurzaamheid

Elke treffer die het harnas vermindert, slijt elk stuk dat je draagt met 1.

{{table combat.durability | Materiaal | Helm | Borstplaat | Beenkappen | Laarzen | Leer | Brons | IJzer | Diamant}}

### Wat een harnas niet vermindert

Een harnas vangt de klappen en worpen van wezens, pijlen, vuur en lava op. Het doet **niets** tegen vallen, de leegte, verdrinking, verhongering of gif. Zie [[guide:health|gezondheid en honger]].

## Vijandige wezens en moeilijkheid

De moeilijkheid van de wereld bepaalt hoe hard vijandige wezens slaan. Op **Vredig** zijn er geen. **Makkelijk** halveert een klap ongeveer (de helft, plus 1), **Moeilijk** doet er de helft bij. Onder de grond is een vijandig wezen uit de diepten 1,5 keer zo sterk en een uit de Oven twee keer zo sterk, voordat de moeilijkheid erop wordt toegepast (zie [[guide:depths|de diepten]]).

{{table combat.strikes | Wezen | Makkelijk | Normaal | Moeilijk}}

Schade van één klap aan de oppervlakte, in gezondheidspunten (2 per hartje), voor het harnas. Elk wezen staat beschreven op de [[page:creatures|wezenspagina]].

## Ervaring

Een wezen dat je doodt, laat een bolletje ervaring achter. Alleen vijandige wezens, de [[mob:Mossback]] en vissen geven er: andere dieren en dorpelingen geven niets. Vijandige wezens uit de diepten geven 1,5 keer zoveel, die uit de Oven twee keer zoveel.

{{table combat.experience | Wezen | Ervaring}}

Je besteedt ervaring aan de [[EngravingTable]] en het [[Anvil]].

## Te paard de strijd in

Terwijl je op een [[mob:Horse]], een [[mob:Donkey|ezel]] of een [[mob:Mule|muilezel]] rijdt, vangt je rijdier de helft op van elke klap die een wezen op jou richt, naar boven afgerond, en jij de rest: een klap van 3 kost het rijdier 2 en jou 1. In het zadel kun je geen schild heffen. Zie [[guide:animals|temmen, fokken en rijden]].
