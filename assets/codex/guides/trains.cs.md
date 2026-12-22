# Vlaky

Vlastní železnice na trati, která zatáčí: polož trať, postav na ni lokomotivu a vozy, zatop a jeď. Všichni na palubě chodí, sedí, spí a vaří, zatímco krajina ubíhá. Vlaky nemají nic společného s [[Rail|kolejemi]] a důlními vozíky, které fungují dál jako vždycky.

## Za pět minut

- Vyrob [[TrackLayer|kladeč trati]] a měj u sebe [[Rail|koleje]].
- S kladečem v ruce klikni pravým tlačítkem na zem tam, kde má trať začít, popojdi, klikni pravým tam, kam má vést, a znovu.
- Polož na trať [[LocomotiveCrate|lokomotivu]] čelem tam, kam má vyjet, a těsně za ni [[CoachCrate|osobní vůz]]. Spojí se samy.
- Několikrát klikni pravým tlačítkem na [[SteamBoiler|kotel]] s uhlím v ruce.
- Klikni pravým tlačítkem na [[VehicleHelm|kormidlo]] v kabině, sedni si a přidej dopředu.

## Kladení trati

{{recipe TrackLayer}}

- **Pravé tlačítko** určí začátek. Každé další kliknutí pravým položí trať až tam, kam míříš, jediným obloukem, který na předchozí trať navazuje bez zlomu. Vidíš ho předem: zelený, když jde položit, červený, když ne, a řádek nad lištou řekne proč.
- **Levé tlačítko** začátek zruší. Pravým tlačítkem u konce trati pokračuješ odtud. Zamiř na konec jiné trati a napojíš se na ni: tak se uzavírá okruh.
- **Plížení a pravé tlačítko** zvedne úsek, na který míříš, a vrátí jeho koleje. Trať pod vlakem zůstane.
- Jedna kolej položí dva bloky trati. V tvořivém režimu to nic nestojí.
- Úsek stoupá nejvýš o 4 %, tedy 4 bloky na 100, a oblouk má poloměr aspoň 24 bloků. Pro širší oblouk zamiř dál.
- Terén pod tratí se upraví sám: kopcem se prokope zářez, prohlubeň se zasype a přes údolí nebo vodu vede most s pilíři. Nic za to neplatíš a žádný blok z toho nevypadne. Truhly a další bloky, které něco obsahují, zůstanou, kde jsou: odkliď je sám, protože vlak před nimi zastaví.

## Vozy

- [[LocomotiveCrate]]: kotel a kabina s kormidlem.
- [[CoachCrate]]: sedadla podél chodby.
- [[SleepingCarCrate]]: postele a pec.
- [[FreightCarCrate]]: truhly.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Polož bednu na trať, kde je místo pro celý vůz. Dva vozy, které se pomalu setkají, se spojí a z jednoho do druhého přejdeš dveřmi na jejich koncích. Klikni pravým tlačítkem s prázdnou rukou na [[Coupler|spřáhlo]] a vozy za ním pustíš.

Vůz je z obyčejných bloků: rozbíjej je, pokládej jiné, celý ho přebarvi. Truhly, sudy, pece i postele na palubě fungují i za jízdy. V posteli na palubě prospíš noc, ale po smrti se do ní nevrátíš: to už bude dávno pryč.

### Stavba vlastního vozu

- Polož na trať [[Bogie|podvozek]]: už to je vůz, dlouhý jeden blok. Stav na něm a kolem něj.
- Polož druhý podvozek v ose s prvním, o pár bloků dál: vůz teď projíždí zatáčky po obou, jak to dlouhé vozy dělají.
- [[Coupler|Spřáhlo]] na každém konci, v ose s podvozky, ho umožní připojit k vlaku.
- S [[SteamBoiler|kotlem]] a [[VehicleHelm|kormidlem]] je to lokomotiva.
- Drž šířku nejvýš pět bloků, jinak bude vůz dřít o tunely.

## Řízení

- **Dopředu, dozadu**: o stupeň víc nebo méně na regulátoru: čtyři vpřed, dva vzad.
- **Doleva, doprava**: kudy se vydat na další výhybce.
- **Skok**: brzdí, dokud ho držíš.
- **Plížení**: píšťala.
- **Opustit kormidlo** (F): vstaneš ze sedadla.

Každý stupeň znamená rychlost o 6 bloků za sekundu vyšší než ten předchozí. Regulátor zůstane tam, kde ho necháš: nastav ho, vstaň a projdi se vlakem. Před koncem trati, před blokem na ní a před jinými vozy vlak brzdí sám. Když u kormidla nikdo není, zpomalí i do zatáček.

- **Oheň**: kotel spálí všechno, co pec. Tlak stoupá asi dvacet sekund a klesá, když oheň vyhasne. Čím víc vlak táhne, tím rychleji palivo mizí.
- **Zátěž**: kotel dělí svou sílu mezi všechny vozy. Na dlouhý vlak nebo do svahu dej dva.
- **Zatáčky**: čím ostřejší zatáčka, tím pomaleji se jí projíždí: 24 bloků za sekundu při poloměru 48, 17 při poloměru 24. Řádek nad lištou tě varuje. O čtvrtinu rychleji, s někým u kormidla, vlak vyletí z kolejí.

## Vykolejení

Vykolejený vlak pokračuje terénem, jak to jde, a rozbíjí, na co narazí. Jeho vozy tam pořád jsou: klikni kladečem trati pravým tlačítkem na každý z nich poblíž trati a vrátíš ho na ni. Pravidlo *derailing* nehody vypne: */gamerule derailing false*.

## Příkazy

Pro operátory: */track lay 100 left 60 90* položí sto bloků rovně a pak čtvrtkruh o poloměru 60 doleva; */track lift* zvedne nejbližší úsek; */train spawn locomotive* postaví na nejbližší trať hotový vůz a */train remove* odstraní nejbližší vůz.
