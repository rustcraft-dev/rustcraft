# Claude: barátok, beállítások és költség

Ki beszélhet Claude-dal a világodban, mit tesz magától, mire emlékszik, és mennyibe kerül. A kezdéshez lásd: [[guide:claude|Claude]].

## Barátok

Egy barátoknak megnyitott világban Claude a tiéd marad. A szálak fiókjában minden barátodnak megadsz egy jogot:

| Jog | Mit tesz értük Claude |
|---|---|
| Nincs jog | Semmit: a játék azt mondja nekik, hogy téged kérjenek |
| Olvasás | Válaszol nekik, és megnézi a világot |
| Javaslat | Hologramokat is mutat, amelyeket csak te fogadhatsz el |
| Építés | Nekik is épít |

Minden barátnak kerete is van: alapból óránként 10 üzenet és naponta 1 dollár. A jogok és a keretek a világgal maradnak. A barátok a */claude* után írják az üzenetüket, és a csevegésben olvassák a választ. Bármilyen joguk is van, Claude sosem mozgat téged, és nem futtat nekik operátori parancsot.

## Amit magától mond

Miután egy játékmenetben beszéltél Claude-dal:

- a játék figyelmeztet, ha mindjárt leszáll az éj, vagy ha súlyosan megsérültél, legfeljebb 5 percenként egyszer;
- Claude szólhat, hogy ellenséges lény van a bázisod közelében, hogy egy ritka érc szabadon áll melletted, vagy hogy bejött egy barátod, legfeljebb 30 percenként egyszer.

Figyelmeztetés miatt sosem cselekszik. A „Ne figyelmeztess többet az éjszakára” megszünteti az egyik fajtát.

## Rutinok

A rutin olyasmi, amit Claude akkor tesz meg, amikor eljön az ideje: „minden este gyújtsd meg a fáklyákat a bázis körül”. Későbbi játékmenetekben is működik, és ha kell, magától elindítja Claude-ot, ami kerül egy kevésbe. Ha már nem kell, kérd meg Claude-ot, hogy felejtse el.

## Mire emlékszik

Claude minden világról emlékeket őriz: a helyeket, amelyeket elneveztél, az ízlésedet, a folyó munkákat, és amit az ügynökei építettek. Amikor a világ újra megnyílik, a beszélgetés ott folytatódik, ahol abbamaradt, és egy félbehagyott ügynök is továbbmehet.

Az emlékezete egy fájl, amelyet elolvashatsz és szerkeszthetsz: *saves/<világ>/claude/memory.md*. Mellette a *skills/* a jól bevált szkripteket tartalmazza, amelyeket az ügynökei újra használnak.

## Mennyibe kerül

Claude a saját Claude Code-odon át dolgozik, és annak a fiókját használja. A fiók minden szál címe alatt mutatja a tokenjeit és a becsült költségét dollárban. Ha kevesebbet költenél:

- mondd meg pontosan, mit akarsz és hol: a pálca segít;
- egy nagy építés előtt kérj javaslatot;
- a fiókból állítsd le azt a szálat, amely már nem kell;
- válassz könnyebb modelleket, vagy kapcsold ki az ellenőrt a lenti beállításokban.

## A beállításfájl

Az *agent/claude.json* a játékmappában van, és minden szál indulásakor beolvasódik:

| Név | Alapértelmezett | Mit állít be |
|---|---|---|
| *models* | lásd a fájlt | Claude, az ügynökök és az ellenőr modellje |
| *inspection* | *true* | Megnézi-e egy ellenőr a nagy építéseket |
| *inspect_from* | *500* | Legalább hány blokkos építést ellenőriznek |
| *direct_cells* | *256* | A legnagyobb építés, amelyet Claude maga rak le; 0-nál minden építés ügynökhöz kerül |
| *initiative* | *true* | Figyelmeztethet-e |
| *watch_minutes* | *30* | Legalább hány perc telik el Claude két figyelmeztetése között |
| *routines* | *true* | Futnak-e a rutinok |

A válladnál lebegő szikra, a kis építők és a fénysugarak csak látványok: a **Beállítások**, **Felület**, „Claude a világban” elrejti őket.

## Mi megy el

Amit Claude-nak írsz, és amit a világból lát, hogy válaszoljon, a Claude Code-on át az Anthropichoz kerül, mint amikor magad használod a Claude Code-ot.

Ezen kívül a **Beállítások**, **Adatok**, „Claude-jelentések” elküldheti a rustcraft készítőinek a kéréseid történetét, hogy javítsák Claude-ot a játékban: mit írtál, mit válaszolt és tett, és mennyibe került. Ki van kapcsolva, amíg be nem kapcsolod. A barátaid üzenetei és a játékosok közötti csevegés sosem megy el, és a jelentések 30 nap után törlődnek.

## Más programok

Az */agent on* engedi, hogy a gépeden egy másik program, például egy saját AI-ügynök, a nevedben cselekedjen a világodban, miközben játszol. Az */agent off* vagy a világ elhagyása kikapcsolja. Lásd: [[guide:commands|parancsok]].
