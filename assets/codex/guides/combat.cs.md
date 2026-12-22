# Boj

Úder ubere celé poškození, až když se ti zbraň dobije. Mezi máchnutími počkej, kritický zásah získáš úderem při pádu a to, co ti tvorové vracejí, nech na zbroji a štítu. Všechny zbraně najdeš na stránce [[page:weapons|zbraně]], všechny díly zbroje na stránce [[page:armour|zbroj]].

## Na blízko

Levým tlačítkem udeříš tvora na dosah. Meč, [[Spear]], palcát a [[Dagger]] umějí jen udeřit: kromě postele nerozbijí žádný blok. Poškození úderu se skládá ze čtyř kroků:

1. **Poškození zbraně**: 1 holou rukou nebo čímkoli, co není zbraň, plus 1 za každou úroveň Ostrosti.
2. **Efekty**: [[effect:Strength]] přidá 3 za úroveň, [[effect:Weakness]] ubere 2 za úroveň, nikdy pod 1.
3. **Dobití**: plný úder dá všechno, okamžitý jen pětinu. Mezi tím roste s druhou mocninou nabití: z poloviny dobitý úder dá 40 %.
4. **Kritický zásah** výsledek vynásobí 1,5. Každý úder ubere aspoň 1.

### Zbraně a dobíjení

Když tlačítko držíš, máchneš znovu, jakmile se zbraň dobije. Přepnutí na jiný předmět začne dobíjet od nuly. Holá ruka se dobije za 0,4 s.

{{table combat.melee | Zbraň | Poškození | Dobití | Poškození za sekundu | Opotřebení na úder | Odolnost | Žádné | Nikdy se neopotřebuje}}

Meče dají 4, sekery 6 a ostatní nástroje 2, plus 1 za kámen nebo bronz, 2 za železo a 3 za diamant; dřevo a zlato nepřidají nic. Krumpáč zastupuje i lopatu a motyku, které bijí stejně.

### Kritické zásahy

Úder nabitý aspoň z 90 %, když **padáš** (jsi ve vzduchu, klesáš a neletíš ani neplaveš), je kritický: **x1,5 poškození**. Vyskoč a udeř cestou dolů.

### Rozmáchnutí

Úder mečem nabitý aspoň z 90 %, když stojíš **na zemi**, zasáhne i okolí: každý další tvor do 2 bloků od cíle, který je před tebou, dostane třetinu poškození (aspoň 1).

### Dosah a odražení

- Na tvory dosáhneš **3 bloky** od očí, **s kopím 5**.
- Plný úder odhodí tvora rychlostí 6 bloků za sekundu, uspěchaný poloviční. Palcát odhazuje 2,2krát dál.
- Tvora, kterého zasáhneš, nejde 0,5 s znovu zranit a zvíře, které udeříš, 5 s utíká.
- Úder na jiného hráče se posuzuje podle toho, kde byl na tvé obrazovce, až 300 ms zpátky: kvůli odezvě nemineš hráče, kterého jsi na obrazovce trefil. Jestli je zraněný, vykryl to štítem nebo je po zásahu ještě chráněný, se posuzuje podle současného stavu, a hráč, který se mezitím dostal za zeď nebo z dosahu, zasažen není.
- Úder, který server potvrdí, na okamžik zastaví obraz, déle u kritického úderu, sraženého štítu nebo smrtelného úderu, a na zasažené straně zajiskří: bíle, u kritického úderu zlatě, u úderu zastaveného štítem modře a ze sraženého štítu létají dřevěné třísky. Úder, který dostaneš, ukáže svou stranu červenou značkou kolem zaměřovače. Každá zbraň při máchnutí sviští a její čepel za sebou nechává stopu v barvě tvého týmu a úder zní podle zbroje, na kterou dopadne.
- Kůra tvora [[mob:Stumpling]] vykrývá údery zepředu. Sekera mu kryt na 4 sekundy srazí stranou a dá mu 1,5násobek svého poškození.

### Opotřebení zbraní

Každý úder, který zasáhne, opotřebuje meč, palcát nebo [[Dagger|dýku]] o 1 a každý jiný nástroj o 2: sekera nebo krumpáč se jako zbraň opotřebují dvakrát rychleji. Kopí a vrhací sekera se neopotřebují nikdy. Opotřebené zbraně oprav na [[Anvil|kovadlině]] (viz [[page:enchanting|očarování a kovadlina]]).

## Zkřížené čepele

Pravidlo /gamerule combat určuje, jak bojují hráči: **crossed** (zkřížené čepele, výchozí) nebo **classic** (klasický boj). Všechno výše jsou klasická pravidla. Se zkříženými čepelemi, které používá každý svět, dokud operátor nenastaví klasický boj, zbraně bojují takto.

### Tempo

- Uspěchané údery neexistují: kliknutí udeří, jen když je zbraň dobitá, a vždy plným poškozením. Kliknutí až o 0,15 s dřív si hra zapamatuje a udeří, jakmile to jde.
- Ukazatel dobití pod zaměřovačem po naplnění na 0,25 s **zezlátne**: úder v tomhle okně naváže řetěz. Třetí úder v řetězu je **závěrečný**: 0,12 s se napřahuje, což soupeř vidí, odhodí dvakrát dál a nahoru, omráčí na delší dobu a tvůj další úder čeká o 0,2 s déle.
- Úder ve vzduchu po 0,25 s pádu nebo skoku je **vzdušný**: x1,25 poškození. Kritické zásahy ze skoku tu nejsou.

### Nabitý úder

Drž tlačítko 0,26 s a začneš nabíjet úder své zbraně; čepel všem zlatě září. Po 0,44 s nabíjení, tedy celkem 0,7 s držení, pusť a zbraň udeří, jakmile je dobitá (viz Arzenál níže; meč udělá **výpad**: šermířský krok o blok a půl po zemi a pak těžký úder, x1,35 poškození, odhození 8 bloků za sekundu, 45 postoje; když pustíš ve vzduchu, výpad propadne). Když pustíš dřív, platí jen první úder. Zvednout při nabíjení kryt je **finta**: stojí tě 15 postoje.

Při nabíjení jdeš zhruba dvěma třetinami rychlosti, kromě kopí. Zbraň se ti v ruce napřáhne a ukazatel pod zaměřovačem se plní jantarově; po nabití zezlátne, zbraň se chvěje a ozve se cvaknutí. Dokud tvoje kliknutí rozbíjí blok, na který míříš, třeba sekerou strom, těžíš a nic se nenabíjí.

### Kryt a vykrytí

- S mečem, kopím nebo dýkou a bez štítu v druhé ruce drž tlačítko použití a zvedneš **kryt**: hned je nahoře, **zmenší na polovinu poškození** každého úderu z přední poloviny kolem tebe, úder tě neomráčí a jdeš třetinovou rychlostí. Střely nezastaví.
- Kryt zvednutý **0,17 s nebo méně** před úderem je **dokonalé vykrytí**: poškození je pořád poloviční, ale neztratíš žádný postoj, zlatě se zableskne, zazvoní to a útočník na 0,6 s zavrávorá. Tvůj další úder na něj do 1,1 s je **riposta**: x1,5 poškození.
- Štít zastaví celé poškození. Taky se zvedá hned a ztrácí polovinu postoje. Jeho dokonalé vykrytí nikoho nerozhodí, ale šíp pošle zpátky, odkud přiletěl.
- I proti tvorům kryt úder půlí a štít ho zastaví; po dokonalém vykrytí musí tvor před dalším úderem počkat.

### Postoj

Tvůj postoj má 100 bodů a ukazuje se pod ukazatelem dobití, když není plný. Ubírá ho každý úder, který zachytíš do krytu: 18 obyčejný úder, 30 závěrečný, 45 výpad, 35 seknutí, 40 střemhlavý útok nebo těžký úder tvora; sekera ubírá 1,6krát tolik a štít polovinu. Dvě seknutí sekerou prolomí plný kryt: žádná jiná zbraň to dvěma údery nedokáže. Vrací se 28 bodů za sekundu po 0,9 s bez krytu. Při 0 se tvůj **kryt prolomí**: na 0,95 s zavrávoráš, úder na tebe do 1,3 s je riposta a postoj se vrátí na 55. Nahrazuje to 5 sekund, po které býval štít sražený.

### Omráčení zásahem

Hráč zasažený jiným hráčem nemá žádnou chvilku nezranitelnosti: místo toho je **omráčený**, 0,23 s po obyčejném úderu, 0,52 s po závěrečném a 0,48 s po nabitém. Omráčený nebo vrávorající hráč nemůže udeřit, krýt se ani jít do skluzu a pohybuje se pomalu. Každý úder v řetězu dá o 15 % méně než předchozí (x0,85, x0,72...), dokud cíl nestojí zase na zemi a není z omráčení venku. Po úderech tvorů, pádech a ohni chvilka nezranitelnosti pořád je.

### Živé odražení

- Úder svůj náraz k tvému pohybu **přičte**, místo aby ho nahradil: když běžíš na soupeře, část se odečte, úder ve vzduchu navazující na jiný odhodí dál. Obyčejný úder odhodí asi o blok a čtvrt, závěrečný asi o devět. Plížení už ho nepůlí.
- Když letíš po zásahu, drž směr a let ohneš: po směru letíš o pětinu dál, proti němu o pětinu kratší kus, napříč trochu na tu stranu.
- **Zachycení**: když letíš po zásahu, stiskni klávesu skluzu a kotoulu méně než 0,22 s před dopadem a hned vstaneš kotoulem ve směru, který držíš, bez omráčení, s ukončeným řetězem zásahů a na 0,22 s nedotknutelný. Chrániče kolen nepotřebuješ. Pád to taky půlí, ale ne v Průsmyku, kde ho nezmírní nic.
- **Rozplácnutí o zeď**: když tě úder hodí na zeď rychleji než 6,5 bloku za sekundu (závěrečný nebo nabitý úder, palcát), rozplácneš se o ni v prachu a úlomcích: 0,65 s ležíš, nemůžeš se hnout ani udeřit a další úder, který dostaneš do 1,1 s, je riposta. O zeď se rozplácnou i tvorové, které na ni hodíš: chvíli nehybně leží a od tvého dalšího úderu dostanou x1,5.

### Údery z rozběhu

- **Hybnost**: úder v běhu na soupeře bije víc a odhodí dál, až o 30 %: při chůzi nic, tím víc, čím rychleji se k němu ženeš, a celý přídavek od 16 bloků za sekundu (skluz z kopce, výpad Bouřných křídel, houpání na háku). Úder do 0,4 s po odrazu od zdi získá aspoň 15 %. Úder, který získá 10 % nebo víc, se rozprskne teplými jiskrami a zní těžším žuchnutím. Výpad mečem je sám o sobě krok a nic dalšího nezíská.
- **Úhyb**: na zemi s mečem, sekerou, kopím, palcátem nebo dýkou udělá klávesa skluzu a kotoulu krok o 3 bloky (s dýkou o 2) ve směru, který držíš, nebo dozadu, když nedržíš nic, a 0,15 s tě žádný úder hráče nezasáhne. Uhnout můžeš z krytu, ne v omráčení, a jednou za 0,65 s. Když klávesu stiskneš ve sprintu se Skluzovými holenicemi, pořád uděláš skluz. Doplněk na to nepotřebuješ; kde je zakázaný skluz, je zakázaný i úhyb.
- **Podražení**: když skluzem vjedeš do hráče, podrazíš mu nohy, jednou za skluz: 2 poškození, vyletí nahoru a na 0,4 s je omráčený.
- **Střemhlavý útok**: ve vzduchu, aspoň blok a půl nad zemí, drž plížení a klikni se zbraní na blízko: vrhneš se kolmo dolů rychlostí 24 bloků za sekundu. Kde dopadneš, otřese rázová vlna každým hráčem a tvorem do 2,8 bloku: x1,2 poškození tvé zbraně (7 se železným mečem), 40 postoje z krytu, 0,56 s omráčení, odhození nahoru a pryč. Žádný kryt ho dokonale nevykryje. Pak se 0,26 s vzpamatováváš a nemůžeš udeřit, krýt se ani uhnout. Skok z rovné země je na střemhlavý útok moc nízký.

### Arzenál

Každá zbraň má vlastní kliknutí, nabitý úder, střemhlavý útok a tlačítko použití:

- **Meč**: lehký, lehký, závěrečný; nabitý úder je výpad. Plný úder na zemi zasáhne i hráče vedle cíle a před tebou: každého třetinou.
- **Sekera**: nabitý úder je **seknutí** (x1,25 poškození, 35 postoje, s vahou sekery 56): dvě prolomí plný kryt. Její střemhlavý útok je úder do země, který kryt ubírá stejně jako její údery. Tlačítko použití místo krytí **zahákne**: zvednutý kryt nebo štít soupeře před tebou strhne na 1,5 s stranou, jednou za 2,5 s.
- **Kopí**: kliknutí dosáhne na 5 bloků; nabitý úder je **útok rozběhem**, jehož poškození roste s tvou rychlostí k soupeři, až na dvojnásobek při 13 blocích za sekundu (při sprintu o polovinu víc). Jeho střemhlavý útok je **bodnutí shora**: x1,5 poškození do 2 bloků. Jeho dlouhý kryt odstrčí každého, kdo do něj udeří.
- **Palcát**: pomalé údery, které odhodí 2,2krát dál; nabitý úder je **otřes**, který zasáhne každého hráče a tvora do 3 bloků od tvých nohou (x0,8 poškození, vyhodí nahoru), jen na zemi. Jeho střemhlavý útok **drtí** tím víc, z čím větší výšky jde: +10 % za každý blok pádu nad blok a půl, až na dvojnásobek. Kryt nemá (štít zvednout jde), ale při máchnutí se udrží na nohou: od nabíjení do 0,35 s po úderu tě údery bolí, ale neomráčí ani neodhodí.
- **[[Dagger]]**: rychlá (0,3 s), lehká a **do zad dvakrát tvrdší**: úder do 60° od směru přímo za soupeřem. Nabitý úder ji **hodí**: x1,5 poškození tam, kam dopadne, a spadne tam jako předmět, který můžeš sebrat. Její střemhlavý útok je jako u meče a její úhyb má 2 bloky.
- **Štít v ruce**: kliknutí je **úder štítem**: malé poškození, odstrčení a soupeř na 0,25 s zavrávorá.
- **Holá ruka**: kliknutí **strčí**: 1 bod a velké odstrčení, dost na to, aby soupeř přepadl přes okraj.

### Pro diváky

- **Lišty souboje**: když si dva hráči do 8 bloků od sebe 3 sekundy vyměňují údery a nikdo další se jim do boje neplete, objeví se nahoře na obrazovce lišty: jméno, zdraví a postoj každého a počet zásahů, které navázal (od 2, s nejvýš 1,5 s mezi dvěma). Zmizí 4 sekundy po poslední výměně. Vidíš svůj vlastní souboj, jinak souboj hráče, kterého sleduješ, jinak nejbližší do 32 bloků.
- **Nejlepší momenty**: řádek vlevo na obrazovce na 4 sekundy řekne, kdo co komu udělal: dokonalé vykrytí s ripostou do 1,5 s, prolomený kryt, rozplácnutí o zeď, střemhlavý útok a shození (hráč sražený z okraje, který spadne o 4 bloky). Vidíš ty svoje, ty hráče, kterého sleduješ, a ty do 32 bloků.
- **Kamera souboje**: když divácká kamera minihry sleduje hráče v souboji, zabírá oba bojovníky z boku, po dokonalém vykrytí se na okamžik přiblíží a při smrtelném úderu zpomalí.
- **Záznam smrti**: když tě skolí jiný hráč, uvidíš před obrazovkou smrti poslední 3 sekundy znovu jeho očima. Přeskočíš je skokem nebo kliknutím.
- **[[mob:TrainingDummy|Cvičná figurína]]**: figurína ze spawnovacího vejce v tvořivém režimu, která nikdy nepadne a nad lištou ti ukáže poškození každého úderu i to, jak držel rytmus zlatého okna. Klikni na ni při plížení pravým tlačítkem a začne údery pomalu vracet, aby sis procvičil kryt a vykrytí.
- **Souboj**: v čekárně Klece udělá volba **Pravidla: Souboj** ze hry dvou hráčů souboj se zkříženými čepelemi: na 2 vítězná kola ze 3, bez odhazování, po kterém bys spadl, a bez středu k obsazení, se zdravím, které se nevrací, a kolo vyhraje poslední, kdo stojí, nebo po vypršení času ten, kdo má víc zdraví. Boční panel počítá, kolik soubojů kdo vyhrál.

## Zbraně na dálku

Držením tlačítka použití (pravé tlačítko) napínáš, puštěním vystřelíš.

### Luk

[[Bow]] je plně natažený po 1 sekundě; když ho pustíš dřív než po 0,15 s, nevystřelí nic. Šíp letí rychlostí až 42 bloků za sekundu a klesá obloukem. Každá úroveň Síly luku přidá 1 poškození. Každý výstřel spotřebuje jeden [[Arrow]] a opotřebuje luk o 1. Při natahování jdeš na 40 % rychlosti.

{{table combat.arrows | Natažení | Poškození šípem}}

### Kuše

[[Crossbow]] se nabíjí 1,25 s a vystřelí jen plně nabitá. Její [[Bolt]] ubere vždycky **11 poškození** a proletí 2 tvory, než se zastaví ve třetím.

### Vrhací sekera

[[ThrowingAxe]] se napřahuje až 0,6 s a pak letí: 4 poškození při rychlém hodu, 8 při plném. Spadne na zem jako předmět a můžeš ji zase sebrat. Na blízko bije za 5 v tempu sekery.

### Vrhací lektvary

[[SplashPoisonPotion]], [[SplashSlownessPotion]] a [[SplashWeaknessPotion]] se házejí jako vrhací sekera (0,6 s na plný hod) a rozprsknou se tam, kam dopadnou. Samy neuberou nic: efekt dostane každý do 4 bloků, uprostřed celý, na okraji poloviční. Viz [[page:alchemy|alchymie]].

Šípy, šipky i vržené sekery zasahují hráče stejně jako tvory a štít je zastaví. V tvořivém režimu střelba nestojí střelivo.

## Štít

Drž tlačítko použití a zvedneš [[Shield]]. Zvedá se 0,25 s, a dokud je nahoře, jdeš poloviční rychlostí a nemůžeš sprintovat.

- Zastaví každý úder a střelu z **přední poloviny** kolem tebe, měřeno rovně po zemi.
- Opotřebuje se o poškození, které zastaví (aspoň o 1 za zásah): celkem vydrží 336 bodů.
- Rozběh tvora [[mob:Roller]] nebo úder [[mob:EmberMother|Matky žhavců]] ho na 5 sekund srazí.
- Funguje jen **v ruce**: v hlavní, nebo v **druhé ruce**, když hlavní drží meč, sekeru, kopí, palcát, dýku nebo nic, takže můžeš zároveň bojovat a krýt se. Jinde na liště nedělá nic.
- Nejde zvednout, když jedeš na zvířeti, natahuješ luk nebo držíš jídlo.

## Zbroj

Každý bod zbroje pohltí **4 %** zásahu. Každá úroveň Ochrany na kterémkoli dílu přidá 1 %. Body zbroje se počítají do 20 a celek nikdy nepřekročí 90 %. Co se z pohlceného nevejde do celého bodu, přejde do dalšího zásahu, takže dlouhodobě snížení přesně sedí.

{{table combat.armour | Materiál | Helma | Kyrys | Kalhoty | Boty | Celá sada | Pohltí | Kůže | Bronz | Železo | Diamant}}

Celá diamantová sada s Ochranou III na všech čtyřech dílech pohltí 76 + 12 = 88 % zásahu.

### Odolnost

Každý zásah, který zbroj zmírní, opotřebuje každý díl, který máš na sobě, o 1.

{{table combat.durability | Materiál | Helma | Kyrys | Kalhoty | Boty | Kůže | Bronz | Železo | Diamant}}

### Co zbroj nezmírní

Zbroj pohltí údery a hody tvorů, šípy, oheň a lávu. Proti pádům, prázdnotě, utonutí, vyhladovění a jedu **nepomůže vůbec**. Viz [[guide:health|zdraví a hlad]].

## Nepřátelští tvorové a obtížnost

Obtížnost světa mění, jak tvrdě nepřátelé bijí. Při **Mírumilovné** žádní nejsou. **Lehká** úder zhruba půlí (polovina plus 1), **Těžká** přidá polovinu. Pod zemí je nepřítel zrozený v Hlubinách 1,5krát silnější a zrozený ve Výhni dvakrát silnější, ještě než se započítá obtížnost (viz [[guide:depths|hlubiny]]).

{{table combat.strikes | Tvor | Lehká | Normální | Těžká}}

Poškození jedním úderem na povrchu, v bodech zdraví (2 na srdce), před zbrojí. Každého tvora popisuje stránka [[page:creatures|tvorové]].

## Zkušenosti

Tvor, kterého zabiješ, po sobě nechá kuličku zkušeností. Dávají je jen nepřátelé, [[mob:Mossback]] a ryby; ostatní zvířata a vesničané žádné. Nepřátelé zrození v Hlubinách jich dají 1,5krát tolik, ve Výhni dvakrát tolik.

{{table combat.experience | Tvor | Zkušenosti}}

Zkušenosti utratíš u [[EngravingTable|ryteckého stolu]] a na [[Anvil|kovadlině]].

## Boj ze sedla

Když jedeš na koni ([[mob:Horse]]), [[mob:Donkey|oslu]] nebo [[mob:Mule|mule]], dostane zvíře polovinu každého úderu, který tvor míří na tebe, zaokrouhlenou nahoru, a ty zbytek: úder za 3 zraní zvíře za 2 a tebe za 1. V sedle štít zvednout nejde. Viz [[guide:animals|ochočení, množení a jízda]].
