# Harc

Egy ütés csak akkor okoz teljes sebzést, ha a fegyvered újratöltődött. Várj két suhintás között, üss esés közben kritikus találatért, a lények ütéseit pedig fogja fel a páncélod és a pajzsod. Az összes fegyver a [[page:weapons|fegyverek oldalán]] van, az összes páncéldarab a [[page:armour|páncél oldalán]].

## Közelharc

Bal klikk egy elérhető közelségben lévő lényre: ezzel ütöd meg. A kard, a [[Spear|lándzsa]], a buzogány és a [[Dagger|tőr]] csak ütni jó: az ágyon kívül egy blokkot sem törnek. Egy ütés sebzése négy lépésben áll össze:

1. **A fegyver sebzése**: 1 puszta kézzel vagy bármivel, ami nem fegyver, plusz 1 az Élesség minden szintjéért.
2. **Hatások**: az [[effect:Strength|Erő]] szintenként 3-at ad hozzá, a [[effect:Weakness|Gyengeség]] szintenként 2-t vesz el, de sosem megy 1 alá.
3. **Az újratöltődés**: a teljes ütés mindet beviszi, az azonnal odacsapott csak az ötödét. A kettő között a töltés négyzetével nő: félig töltve 40 % jár.
4. **A kritikus találat** 1,5-tel szorozza az eredményt. Minden ütés legalább 1-et sebez.

### Fegyverek és újratöltődés

A gombot tartva újra ütsz, amint a fegyver újratöltődött. Ha másik tárgyra váltasz, az újratöltődés nulláról indul. A puszta kéz 0,4 mp alatt töltődik újra.

{{table combat.melee | Fegyver | Sebzés | Újratöltődés | Sebzés másodpercenként | Kopás ütésenként | Tartósság | Nincs | Sosem kopik}}

A kard 4-et sebez, a fejsze 6-ot, a többi eszköz 2-t, plusz 1 a kőért vagy bronzért, 2 a vasért és 3 a gyémántért; a fa és az arany semmit sem ad hozzá. A csákány a lapátot és a kapát is jelenti: azok ugyanakkorát ütnek.

### Kritikus találatok

Ha az ütés legalább 90 %-ra töltődött, miközben **esel** (a levegőben vagy, lefelé tartasz, nem repülsz és nem úszol), kritikus: **x1,5 sebzés**. Ugorj, és lefelé jövet üss.

### Söprés

Ha **a földön** állsz, a legalább 90 %-ra töltött kardütés söpör is: a célpont 2 blokkos körzetében, előtted lévő minden más lény a sebzés harmadát kapja (legalább 1-et).

### Hatótáv és hátralökés

- A lényeket a szemedtől **3 blokkra** éred el, **lándzsával 5-re**.
- A teljes ütés másodpercenként 6 blokkal löki hátra a lényt, az elsietett feleannyival. A buzogány 2,2-szer messzebbre dob.
- A megütött lény 0,5 mp-ig nem sebezhető újra, a megütött állat pedig 5 mp-ig menekül.
- Egy másik játékosra mért ütést aszerint bírál el a szerver, ahol a képernyőd mutatta, legfeljebb 300 ms-ig visszamenőleg: a pinged miatt nem hibázol el olyan játékost, akit a képernyőn eltaláltál. Azt, hogy megsérül-e, pajzzsal hárít-e, vagy még védett egy korábbi találattól, a jelen állapot dönti el, és ha azóta fal mögé vagy hatótávon kívülre került, nem találod el.
- A szerver által megerősített ütés egy pillanatra megállítja a képet, kritikus ütésnél, levert pajzsnál vagy halálos ütésnél hosszabban, és az eltalált oldalon szikrákat szór: fehéret, kritikusnál aranyat, a pajzs által megállítottnál kéket, levert pajzsnál faszilánkokat. A téged ért ütés oldalát piros jel mutatja a célkereszt körül. Minden fegyver suhog lendítés közben, a pengéje a csapatod színében húz csíkot, az ütés hangja pedig attól a páncéltól függ, amelyet ér.
- A [[mob:Stumpling|Tönkike]] kérge elhárítja az elölről jövő ütéseket. A fejsze 4 másodpercre leveri a védekezését, és a fejszék 1,5-szeres sebzést okoznak neki.

### A fegyverek kopása

Minden bevitt ütés 1-et koptat a kardon, a buzogányon vagy a [[Dagger|tőrön]], és 2-t minden más eszközön: a fegyverként használt fejsze vagy csákány kétszer olyan gyorsan kopik. A lándzsa és a dobófejsze sosem kopik. A kopott fegyvert az [[Anvil|üllőn]] javítsd meg (lásd: [[page:enchanting|bűvölés és az üllő]]).

## Keresztező pengék

A /gamerule combat szabály dönti el, hogyan harcolnak a játékosok: **keresztező** (az alapértelmezett) vagy **klasszikus**. Minden fenti a klasszikus szabály; keresztező pengékkel, amelyet minden világ használ, hacsak egy operátor klasszikusra nem állítja, egy fegyver így működik.

### Ütem

- Nincs elsietett ütés: a kattintás csak akkor üt, ha a fegyver újratöltődött, és mindig teljes sebzéssel. A legfeljebb 0,15 mp-cel korábbi kattintást a játék megjegyzi, és amint lehet, üt.
- A célkereszt alatti töltésjelző, ha megtelt, 0,25 mp-re **arany** lesz: az ebben az ablakban bevitt ütés kombózik. A kombó harmadik ütése a **befejező ütés**: 0,12 mp-ig lendül, amit az ellenfeled is lát, kétszer olyan messzire és felfelé dob, hosszabban kábít, a következő ütésed pedig 0,2 mp-cel többet vár.
- Ha 0,25 mp esés vagy ugrás után a levegőben ütsz, az **légi ütés**: x1,25 sebzés. Az ugrásos kritikus találat itt nincs.

### Tartott ütés

Tartsd lenyomva a gombot 0,26 mp-ig, hogy tölteni kezdd a fegyvered tartott ütését; a penge mindenki szemében aranyan izzik. Ha 0,44 mp töltés után, összesen 0,7 mp tartással engeded el, lesújt, amint a fegyver újratöltődött (lásd lent: Fegyvertár; a kard **kitör**: egy vívó másfél blokkos lépése a földön, aztán egy súlyos ütés, x1,35 sebzés, másodpercenként 8 blokkos lökés, 45 tartás; ha a levegőben engeded el, a kitörés elmarad). Ha korábban engeded el, csak az első ütés történt meg. Ha töltés közben védekezni kezdesz, az **csel**: 15 tartásodba kerül.

Töltés közben a sebességed nagyjából kétharmadával jársz, kivéve lándzsával. A fegyver hátrahúzódik a kezedben, a célkereszt alatti jelző borostyánszínnel telik; ha megtelt, aranyra vált, a fegyver megremeg, és kattanást hallasz. Amíg a kattintásod a megcélzott blokkot töri, mint fejsze a fát, addig bányászol, és semmi sem töltődik.

### Védekezés és hárítás

- Tartsd lenyomva a használat gombot karddal, lándzsával vagy tőrrel, pajzs nélkül a másik kezedben, hogy **védekezz**: azonnal feláll, **megfelezi** minden elölről jövő ütés **sebzését**, az ütés nem kábít el, te pedig a sebességed harmadával jársz. A lövéseket nem állítja meg.
- Az ütés előtt **legfeljebb 0,17 mp-cel** felvett védekezés **tökéletes hárítás**: a sebzés itt is feleződik, de nem vesztesz tartást, arany villanás és csengés kíséri, a támadód pedig 0,6 mp-ig tántorog. Ha 1,1 mp-en belül megütöd, az **visszavágás**: x1,5 sebzés.
- A pajzs a teljes sebzést megállítja. Szintén azonnal felemelkedik, és feleannyi tartást veszít. A tökéletes hárítása senkit sem tántorít meg, de a nyílvesszőt visszaküldi oda, ahonnan jött.
- A lények ellen is felezi a védekezés az ütést, a pajzs pedig megállítja; tökéletes hárítás után a lény kivár, mielőtt újra ütne.

### Tartás

A tartásod 100 pontos, és ha nincs tele, a töltésjelző alatt látszik. Minden kivédett ütés csökkenti: a sima ütés 18-cal, a befejező 30-cal, a kitörés 45-tel, a favágás 35-tel, a lecsapás vagy egy lény súlyos ütése 40-nel; a fejsze 1,6-szor többet vesz el, a pajzzsal pedig csak a fele megy el. Két fejszés favágás áttöri a teljes védekezést: más fegyver két ütéssel nem képes rá. Ha 0,9 mp-ig nem védekezel, másodpercenként 28-cal tér vissza. 0-nál a **védekezésed megtörik**: 0,95 mp-ig tántorogsz, az 1,3 mp-en belül téged érő ütés visszavágás, a tartásod pedig 55-re áll vissza. Ez váltja ki azt az 5 másodpercet, amíg a pajzs le volt verve.

### Kábulás

A másik játékos által megütött játékosnak nincs sebezhetetlen pillanata: helyette **elkábul**, sima ütéstől 0,23 mp-re, befejezőtől 0,52 mp-re, tartott ütéstől 0,48 mp-re. Aki kábult vagy tántorog, nem üthet, nem védekezhet, nem csúszhat, és lassan mozog. Egy kombó minden ütése 15 %-kal kevesebbet sebez az előzőnél (x0,85, x0,72...), amíg a célpont vissza nem ér a földre, és ki nem jön a kábulásból. A lények ütései, az esés és a tűz után továbbra is van egy sebezhetetlen pillanat.

### Élő hátralökés

- Az ütés a lökését **hozzáadja** ahhoz, ahogy épp mozogtál, és nem lecseréli azt: ha az ellenfeled felé futsz, egy részét elveszi, ha a levegőben egy másik ütésre jön rá, messzebbre dob. A sima ütés nagyjából egy és negyed blokkot dob, a befejező úgy kilencet. A lopakodás már nem felezi meg.
- Repülés közben tarts egy irányt, hogy elhajlítsd a röptöd: arrafelé egy ötöddel messzebbre szállsz, ellenkezőleg egy ötöddel rövidebbre, keresztben kicsit abba az irányba.
- **Talpra esés**: ha eldobtak, a földet érés előtt kevesebb mint 0,22 mp-cel nyomd meg a csúszás és gurulás gombot, és gurulva azonnal talpon vagy, amerre tartasz: vége a kábulásnak és a kombónak, és 0,22 mp-ig sebezhetetlen vagy. Térdvédő nem kell hozzá. Az esést is felezi, de A Hágóban nem, ott semmi sem tompítja.
- **Falhoz csapás**: ha másodpercenként 6,5 blokknál gyorsabban vágódsz falnak (befejező, tartott ütés, buzogány), porfelhőben és szilánkok közt rákenődsz: 0,65 mp-ig a földön vagy, nem tudsz mozogni és ütni, és az 1,1 mp-en belül kapott következő ütés visszavágás. Az ütéseidtől falnak repülő lények is felkenődnek: egy pillanatig mozdulatlanul hevernek, és x1,5-öt kapnak a következő ütésedtől.

### Lendületütések

- **Lendület**: az ellenfeled felé futva bevitt ütés akár 30 %-kal nagyobbat üt és messzebbre dob: sétánál semennyivel, minél gyorsabban tartasz felé, annál többel, és másodpercenként 16 blokktól a teljessel (csúszás lejtőn, a Viharszárny rohama, lendülés a csáklyával). Egy falrúgás után 0,4 mp-en belül bevitt ütés legalább 15 %-ot nyer. Az az ütés, amelyik 10 %-ot vagy többet nyer, meleg parázsként robban, tompább puffanással. A kard kitörése saját lépés, és nem kap ennél többet.
- **Kitérés**: a földön karddal, fejszével, lándzsával, buzogánnyal vagy tőrrel a csúszás és gurulás gomb 3 blokkot lép (tőrrel 2-t) arra, amerre tartasz, vagy hátra, ha semerre, és 0,15 mp-ig egyik játékos ütése sem ér. Védekezésből is kitérhetsz, kábultan nem, és 0,65 mp-enként egyszer. Ha futás közben nyomod meg, továbbra is csúszol, ha Csúszólábvért van rajtad. Kiegészítő nem kell hozzá; ahol tilos a csúszás, ott a kitérés is.
- **Kigáncsolás**: ha belecsúszol egy játékosba, ledöntöd a lábáról, csúszásonként egyszer: 2 sebzés, fel is emeli, és 0,4 mp-re elkábítja.
- **Lecsapás**: a levegőben, legalább másfél blokkal a föld felett tartsd a lopakodást, és kattints egy közelharci fegyverrel: másodpercenként 24 blokkal zuhansz egyenesen lefelé. Ahol földet érsz, lökéshullám ráz meg minden játékost és lényt 2,8 blokkon belül: a fegyvered sebzésének x1,2-szerese (vaskarddal 7), 40 tartás a védekezőtől, 0,56 mp kábulás, fel- és eldobva. Semmilyen védekezés nem hárítja tökéletesen. Utána 0,26 mp-ig magadhoz térsz, közben nem üthetsz, nem védekezhetsz és nem térhetsz ki. Sík talajról felugorva túl alacsonyan vagy a lecsapáshoz.

### Fegyvertár

Minden fegyvernek saját koppintása, tartott ütése, lecsapása és használat gombja van:

- **Kard**: könnyű, könnyű, befejező; tartva a kitörés. A földön bevitt teljes ütés a célpont melletti, előtted álló játékosokat is végigsöpri: mindegyik a harmadát kapja.
- **Fejsze**: tartva **favágás** (x1,25 sebzés, 35 tartás, a fejsze súlyával 56): kettő áttöri a teljes védekezést. A lecsapása földrengető ütés, amely úgy fogyasztja a védekező tartását, mint az ütései. A használat gomb védekezés helyett **beakaszt**: a veled szemben felemelt védekezést vagy pajzsot 1,5 mp-re félrehúzza, 2,5 mp-enként egyszer.
- **Lándzsa**: a koppintás 5 blokkra ér el; tartva **roham**, amelynek sebzése az ellenfeled felé tartó sebességeddel nő, másodpercenként 13 blokknál akár a kétszeresére (futva a másfélszeresére). A lecsapása **zuhanás**: x1,5 sebzés 2 blokkon belül. A hosszú védekezése hátralöki, aki megüti.
- **Buzogány**: lassú ütések, amelyek 2,2-szer messzebbre dobnak; tartva **rengés**, amely a lábadtól 3 blokkon belül minden játékost és lényt megráz (x0,8 sebzés, feldobva), csak a földön. A lecsapása magasabbról nagyobbat **zúz**: másfél blokkon felül esett blokkonként +10 %, legfeljebb a kétszerese. Védekezni nem lehet vele (pajzzsal igen), de lendítés közben megáll a lábán: a töltése kezdetétől az ütése után 0,35 mp-ig a kapott ütések sebeznek, de nem kábítanak el és nem dobnak el.
- **[[Dagger|Tőr]]**: gyors (0,3 mp), könnyű, és **hátulról kétszer akkora**: az ellenfeled háta mögötti egyenestől 60°-on belül bevitt ütés. Tartva **eldobod**: x1,5 sebzés, ahol célba ér, és ott leesik, hogy felvehesd. A lecsapása olyan, mint a kardé, a kitérése 2 blokkot lép.
- **Pajzs a kézben**: a koppintás **meglök**: kis sebzés, egy lökés, és az ellenfél 0,25 mp-ig tántorog.
- **Puszta kéz**: a koppintás **taszít**: 1 pont és egy nagy lökés, amely elég, hogy valakit lelökj egy peremről.

### A nézőknek

- **Párbajsávok**: ha két játékos 3 másodpercen át 8 blokkon belül ütésváltásban van, és senki más nincs a harcukban, sávok jelennek meg a képernyő tetején: mindkettőjük neve, életereje és tartása, meg az összefűzött találatai (2-től, legfeljebb 1,5 mp-cel kettő között). Az utolsó ütésváltás után 4 másodperccel tűnnek el. A saját párbajodat látod, ha nincs, annak a játékosnak a párbaját, akit nézel, ha az sincs, a 32 blokkon belüli legközelebbit.
- **Kiemelések**: a képernyő bal oldalán egy sor 4 másodpercig megnevezi, ki mit tett kivel: tökéletes hárítás és 1,5 mp-en belüli visszavágás, védelemtörés, falhoz csapás, lecsapás és kilökés (egy párkányról leütött játékos, aki 4 blokkot esik). Azokat látod, amelyekben te is benne vagy, az éppen nézett játékoséit, és a 32 blokkon belülieket.
- **Párbajkamera**: ha egy minijáték nézőkamerája párbajozó játékost követ, oldalról mutatja mindkét harcost, tökéletes hárítás után egy pillanatra közelebb megy, a halálos ütésnél pedig lelassul.
- **Halálkamera**: ha egy másik játékos győz le, a halál képernyője előtt az ő szemével látod újra az utolsó 3 másodpercet. Ugorj vagy kattints az átugráshoz.
- **[[mob:TrainingDummy|Gyakorlóbábu]]**: az idézőtojásából, Kreatívban előhívott bábu, amely sosem esik el, és a gyorssáv felett elmondja minden ütés sebzését, meg hogy mennyire tartotta az arany ablak ritmusát. Lopakodva kattints rá jobb gombbal, és lassan visszaüt, hogy gyakorold a védekezést és a hárítást.
- **Párbaj**: A Ketrec várótermében a **Szabályok: Párbaj** opció a kétszemélyes játékot keresztező pengés párbajjá teszi: az nyer, aki 3 körből többet visz, nincs lelökés és nincs elfoglalható közép, az életerő nem tér vissza, a kört pedig az utolsóként talpon maradó viszi, vagy ha lejár az idő, akinek több életereje van. Az oldalsó panel számolja, ki hány párbajt nyert.

## Távolsági fegyverek

Tartsd lenyomva a használat gombot (jobb klikk) a felhúzáshoz, és engedd el a lövéshez.

### Íj

Az [[Bow|íj]] 1 másodperc alatt húzható fel teljesen; 0,15 mp előtt elengedve nem lő. A nyílvessző legfeljebb másodpercenként 42 blokkal repül, és ívben esik. Az Íjerő minden szintje 1 sebzést ad hozzá. Minden lövés egy [[Arrow|nyílvesszőt]] fogyaszt, és 1-et koptat az íjon. Felhúzás közben a sebességed 40 %-ával jársz.

{{table combat.arrows | Felhúzás | Nyíl sebzése}}

### Számszeríj

A [[Crossbow|számszeríj]] 1,25 mp alatt tölthető meg, és csak teljesen megtöltve lő. A [[Bolt|számszeríjvesszője]] mindig **11 sebzést** okoz, és 2 lényen megy át, mielőtt a harmadikban megáll.

### Dobófejsze

A [[ThrowingAxe|dobófejszét]] legfeljebb 0,6 mp-ig lendíted hátra, aztán eldobod: gyors dobásnál 4, teljesnél 8 sebzés. Önmagaként esik a földre, hogy felvehesd. Közelharcban 5-öt üt, a fejsze ütemében.

### Fröccsenő főzetek

A [[SplashPoisonPotion|fröccsenő méreg]], a [[SplashSlownessPotion|fröccsenő lassúság]] és a [[SplashWeaknessPotion|fröccsenő gyengeség]] főzetét úgy dobod, mint a dobófejszét (0,6 mp a teljes dobás), és ott robban szét, ahol leér. Maga nem sebez: 4 blokkon belül mindenki megkapja a hatást, középen teljesen, a szélén félig. Lásd: [[page:alchemy|alkímia]].

A nyílvessző, a számszeríjvessző és a dobott fejsze a lényeket és a játékosokat is eltalálja, a pajzs pedig megállítja. Kreatívban a lövéshez nem kell lövedék.

## Pajzs

Tartsd lenyomva a használat gombot a [[Shield|pajzs]] felemeléséhez. 0,25 mp alatt kerül fel, és amíg fent van, fele sebességgel jársz, és nem tudsz futni.

- Minden ütést és lövést megállít, amely az **elülső feled** felől jön, vízszintesen mérve.
- Annyit kopik, amennyi sebzést megállít (találatonként legalább 1-et): összesen 336 pontot bír.
- Egy [[mob:Roller|Gurguló]] rohama vagy a [[mob:EmberMother|Parázsanya]] ütése 5 másodpercre leveri.
- Csak **kézben** működik: a fő kezedben, vagy a **másik kezedben**, ha a főben kard, fejsze, lándzsa, buzogány, tőr vagy semmi sincs, így egyszerre harcolhatsz és védekezhetsz. A gyorssáv többi helyén semmit sem ér.
- Nem emelheted fel lovaglás, íjfelhúzás közben, vagy ha étel van a kezedben.

## Páncél

Minden páncélpont a találat **4 %-át** nyeli el. A Védelem minden szintje, bármelyik darabon, további 1 %-ot ad. Legfeljebb 20 páncélpont számít, és az összeg sosem megy 90 % fölé. Az egész pont alatti elnyelt rész a következő találatra átvivődik, így a csökkentés hosszú távon pontos.

{{table combat.armour | Anyag | Sisak | Mellvért | Lábvért | Csizma | Teljes készlet | Elnyelve | Bőr | Bronz | Vas | Gyémánt}}

Egy teljes gyémántkészlet, mind a négy darabon Védelem III-mal, a találat 76 + 12 = 88 %-át nyeli el.

### Tartósság

Minden találat, amelyet a páncél csökkent, 1-et koptat az összes viselt darabon.

{{table combat.durability | Anyag | Sisak | Mellvért | Lábvért | Csizma | Bőr | Bronz | Vas | Gyémánt}}

### Mit nem csökkent a páncél

A páncél a lények ütéseit és dobásait, a nyilakat, a tüzet és a lávát nyeli el. **Semmit** sem ér az esés, az űr, a fulladás, az éhezés és a méreg ellen. Lásd: [[guide:health|életerő és éhség]].

## Ellenséges lények és nehézség

A világ nehézségétől függ, mekkorát ütnek az ellenséges lények. **Békés** nehézségen nincsenek. A **Könnyű** nagyjából megfelezi az ütést (a fele, plusz 1), a **Nehéz** a felével megtoldja. A föld alatt a Mélységben született ellenség 1,5-szer, a Kemencében született kétszer olyan erős, még a nehézség előtt számolva (lásd: [[guide:depths|a mélység]]).

{{table combat.strikes | Lény | Könnyű | Normál | Nehéz}}

Egy ütés sebzése a felszínen, életerőpontban (szívenként 2), páncél nélkül. Minden lény leírása a [[page:creatures|lények oldalán]] van.

## Tapasztalat

A megölt lény egy tapasztalatgömböt hagy. Csak az ellenséges lények, a [[mob:Mossback|Mohahát]] és a halak adnak: a többi állat és a falusiak semmit. A Mélységben született ellenség 1,5-szer annyit ad, a Kemencében született kétszer annyit.

{{table combat.experience | Lény | Tapasztalat}}

A tapasztalatot a [[EngravingTable|vésőasztalnál]] és az [[Anvil|üllőnél]] költheted el.

## Nyeregből harcolva

Amíg [[mob:Horse|lovon]], [[mob:Donkey|szamáron]] vagy [[mob:Mule|öszvéren]] ülsz, a neked szánt ütések felét, felfelé kerekítve, a hátasod kapja, a többit te: egy 3-as ütésből a hátas 2-t, te 1-et. Nyeregben nem emelhetsz pajzsot. Lásd: [[guide:animals|szelídítés, szaporítás és lovaglás]].
