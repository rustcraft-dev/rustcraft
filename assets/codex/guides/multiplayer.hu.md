# Többjátékos mód

Négyféleképpen játszhatsz másokkal. Az különbözteti meg őket, melyik gépen fut a világ:

| Mód | Hol fut a világ | Hogyan csatlakoznak mások |
|---|---|---|
| **Világom megnyitása barátoknak** | A te gépeden | Egy kóddal |
| **Szerver** | Annak a gépén, aki futtatja | Egy címmel |
| **Realm** | A rustcraft gépein, neked és a tagjaidnak | A tulajdonos hozzáad |
| **Hivatalos szerver** | A rustcraft gépein, mindenkinek | Egy kattintással |

Az elsőn kívül mind a főmenü **Többjátékos** pontjából érhető el, amelynek két füle van: *Szerverek* és *Realmek*. A mindenkit fogadó szerverekhez nem kell fiók; a másik háromhoz rustcraft-fiók kell.

## A neved és a skined

Fiók nélkül Playerként játszol, és az egyjátékos világaid megőrzik a leltáradat és a helyedet, akár be vagy lépve, akár nem. Belépve a többi játékos a fiókod nevét látja. A főmenüben a nevedet mutató gomb megnyitja a fiókodat.

A főmenüben a modell alatti **Skin** gombbal a játék skinjei közül választasz; a váltáshoz fiók kell. Ha a sajátodat viselnéd, dobj egy 64x64-es PNG-t az ablakra, amíg a Skin képernyő nyitva van. A többi játékos látja a skinedet, az importáltat is.

## Csatlakozás egy szerverhez

1. Nyisd meg a **Többjátékost**, aztán a *Szerverek* fület.
2. Nyomd meg a **Szerver hozzáadása** gombot (Ctrl+N), adj neki nevet, és add meg a címét: egy gazdagépnév vagy egy IPv4-cím, porttal vagy anélkül, például play.example.com vagy 10.0.0.2:8000. Port nélkül a 8000-et használja.
3. Válaszd ki a szervert, és nyomd meg a **Csatlakozást** (Enter).

Minden szerver mutatja az állapotát: *Online* a játékosaival (például 3 / 20) és a késleltetésével, *Offline*, *Ismeretlen gazdagép*, *Hibás cím* vagy *Nem kompatibilis* (a játék másik verziója). Egy Offline szerverhez attól még lehet, hogy csatlakozhatsz: talán csak az állapotportját rejti el. A Fel és Le nyilakkal választasz szervert, a Del eltávolítja, az F5 frissíti a listát, az Esc visszalép.

A szerverek csak IPv4-en érhetők el.

### Ha nem sikerül csatlakozni

| Üzenet | Mit tegyél |
|---|---|
| Nem érhető el: „…” | A szerver 10 másodpercen belül nem válaszolt. Ellenőrizd, hogy fut-e, és nyitva van-e mindkét UDP-portja. |
| „…” másik verziót futtat | Ugyanazzal a rustcraft-verzióval csatlakozz, mint a szerver. |
| „…” megtelt | A szerveren nincs hely több játékosnak. Próbáld később. |
| „…” elutasított | Legtöbbször már van a szerveren egy játékos a neveddel: lépj be a fiókodba, vagy próbáld később. |
| A neved nem elfogadható | A szerver elutasította a nevet, amellyel játszol. |
| Megszakadt a kapcsolat: „…”, „…” leállt | A szerver nem válaszol többé, vagy leállt. |
| Lecsatlakozva: „…” | A szerver elküldött, és megmondja, miért: kirúgtak vagy kitiltottak, vagy nem vagy az engedélylistáján. |

## Fiókok

Nem kell fiók ahhoz, hogy egyedül vagy egy mindenkit fogadó szerveren játssz. A játék csak akkor kér egyet, ha valamihez szükség van rá: a hivatalos szerverhez vagy egy szerverhez csatlakozáskor, a barátok megnyitásakor vagy a skin váltásakor. A fiókablak ekkor beléptet vagy létrehozza a fiókot, és folytatja, amit kértél. A főmenüben a neved gombjával is megnyithatod:

- **Fiók létrehozása**: egy 3–20 betűből, számjegyből vagy _ jelből álló felhasználónév, és egy legalább 10 karakteres jelszó. A játék ezután **egyszer mutat egy visszaállító kódot**. Írd fel: ez az egyetlen út vissza a fiókodba, ha elfelejted a jelszót.
- **Belépés**: egy munkamenet az utolsó használat után 90 napig él. A launcher és a rustcraft.dev ugyanabba a fiókba léptet be.
- **Elfelejtett jelszó?**: a felhasználóneved, a visszaállító kód és egy új jelszó.
- **Kilépés**, ugyanabból az ablakból.

Egy mindenkit fogadó szerveren belépve és kilépve más játékos vagy, mindkettőnek saját leltára és helye van.

## Barátok meghívása

Egy egyjátékos világba legfeljebb 4 barát fér, akkor is, ha egyikőtök sem tud portot nyitni, például egy telefon 4G-jén.

- A világod játékmenüjében nyisd meg a **Barátok** ablakot, és kapcsold be ezt: **Világom megnyitása barátoknak**. Kapsz egy kódot, például K7Q-4PM, amelyet a **Kód másolása** kimásol. Ha kikapcsolod vagy elhagyod a világot, a meghívás véget ér.
- A barátaid a Többjátékos képernyőn a **Csatlakozás baráthoz** gombot nyomják meg, és beírják a kódot.
- A világ a te gépeden marad: csak addig van ott, amíg játszol. Bárki csatlakozhat, akinél megvan a kód, ezért csak barátoknak add oda.

## Realmek

A realm olyan világ, amelyet a rustcraft futtat neked és a tagjaidnak: akkor is ott van, amikor te nem. Belépés után a *Realmek* fül felsorolja azokat a realmeket, amelyek a tieid, vagy amelyeknek tagja vagy. Nem kell hozzá sem szerver, sem nyitott port.

- A **Csatlakozás** elindít egy leállított realmet, legfeljebb egy percig vár rá, és csatlakozik. Bármelyik tag elindíthat egy realmet.
- Csak a tulajdonos, az operátorok és a tagok csatlakozhatnak. A tulajdonos felhasználónévvel ad hozzá játékosokat (**Tagok**), operátorrá vagy újra taggá teszi, és eltávolítja őket.
- A **Realm létrehozása** (név, választható mag, játékmód, nehézség, világtípus) csak azoknak a fiókoknak jár, amelyek jogot kaptak rá; kérdezd azt, aki a rustcraft szervereit futtatja.
- A **Leállítás** menti és leállítja a realmet. A **Törlés** leveszi a listádról; a fájljai 30 napig megmaradnak.
- Az a realm, amelyen 10 percig senki sem játszik, magától ment és leáll. A rustcraft egyszerre 3 realmet futtat: ha mind foglalt, próbáld később.

## A hivatalos szerver

A **Hivatalos szerver** a *Szerverek* fül tetején a minijátékok nyilvános szervere: előbb lépj be a rustcraft-fiókodba. **Le Brasier-be** érkezel, egy zöld szigetre a felhők felett; az ugrólapok elvisznek minden játék szigetére és vissza, a neve magasan lebeg felette. Minden szigeten ott a játéka portálja, a házigazdája pedig jobb klikkre megmutatja a játék kártyáját. Lépj át egy portálon, vagy írd be, hogy */play <játék>*.

**Egy baráttal.** Írd be, hogy */party invite <név>*; a barátod azt írja be, hogy */party accept*. Aki meghívott, az vezet: ha a vezető belép egy portálba, az egész csapat ugyanabba a játékba megy. A váróteremben, ha mindenki beírja, hogy */start*, kimarad a visszaszámlálás, az eredményeknél pedig az **Újra** együtt tart titeket.

**A profilod.** Nyomj **J**-t, vagy írd be, hogy */profile*: a szinted, a szilánkjaid és a rekordjaid.

**MI-játékosok.** Ha kevesen vannak online, MI által irányított játékosok tölthetik fel a játékokat, és élénkíthetik Le Brasier-t. Nem kapnak jutalmat, és egyik ranglistán sem szerepelnek; a te jutalmaid nem változnak.

| Játék | Ketten |
|---|---|
| Másolat | Másoljatok le öt mintát a saját alapotokon; a legjobb összpontszám nyer. |
| A Fal | Kerüljétek ki a falakat egymás mellett; két nyert kör viszi a játékot. |
| Omlás | Maradjatok fent a lábatok alatt szétmálló hópadlókon, három körben. |
| Az Útvesztő | Versenyezzetek a pályán egymás szelleme ellen. |
| A Hágó | Hidaljátok át az űrt, és ugorjatok a másik kapujába; aki előbb ér el 5-öt. |
| A Ketrec | Lökd le a másikat, vagy tartsd a közepet; a legjobb 7 körből. |
| Az Alászállás | Menjetek le együtt a Szakadékba, és másszatok vissza a zsákmánnyal. |
| Bed Wars | Őrizd az ágyad, vásárolj a boltosodnál, építs hidat, és törd össze az övékét; párbaj, bázis a bázis ellen. |
| Skyblock | Növeld a szigeted egy L alakú fűből az űr felett: a generátor zúzottköve, kihívások és az ég rendelései; a legmagasabb szint nyer. |

## Saját szerver futtatása

A Windowsra és Linuxra kiadott archívumban egymás mellett van a játék és a dedikált szerver: bin/rustcraft-server (Windowson bin\rustcraft-server.exe). Tartsd a data mappát a bin mellett. Terminálból indítsd:

**rustcraft-server --world survival --op YourName**

A --op opció téged tesz az első operátorrá. Aztán nyiss **két UDP-portot** a tűzfalon, és továbbítsd őket a routeren: a játékportot (alapból 8000) és a következőt (8001), amely a szerverlistának válaszol. A játékosok a címeden és a játékporton csatlakoznak.

A szervert Ctrl+C-vel állítsd le: menti a világot és a játékosokat, aztán kilép. A világ 60 másodpercenként is mentődik, és akkor is, amikor egy játékos elmegy.

### Szerveropciók

A rustcraft-server --help mindet felsorolja. A mag, a világtípus, a játékmód és a nehézség csak a világ létrehozásakor számít: egy meglévő világ megtartja a sajátját.

| Opció | Alapértelmezett | Mit csinál |
|---|---|---|
| --port <port> | 8000 | A játék UDP-portja. A szerverlista a port + 1-en kéri az állapotot. |
| --world <név> | default | A betöltendő világ a saves/<név> mappából, létrejön, ha nem létezik. |
| --seed <szám> | véletlen | Egy új világ magja. |
| --world-type <típus> | default | Új világhoz: default, large-biomes, archipelago vagy single-biome. |
| --biome <kulcs> | | Egy egyetlen biomos világ biomja, például plains. |
| --game-mode <mód> | survival | Egy új világ játékosainak játékmódja: survival vagy creative. |
| --difficulty <szint> | normal | Új világhoz: peaceful, easy, normal vagy hard. |
| --max-players <szám> | 64 | Egyszerre legfeljebb ennyi játékos, 1-től 64-ig. |
| --max-render-distance <chunkok> | 64 | A legnagyobb látótáv, amelyet egy játékos kérhet. A nagy érték sok memóriába kerül a szervernek. |
| --op <név> | | A szerver indulása előtt operátorrá teszi ezt a játékost. Megismételhető. |
| --auth <mód> | offline | Az offline mindenkit fogad a megadott nevén; a hub csak rustcraft-fiókba belépett játékosokat. |
| --public-address <gép[:port]> | | A cím, amelyet a játékosok beírnak a csatlakozáshoz. Az --auth hub mellett kell. |
| --game-folder-path <útvonal> | lásd lent | Ahol a szerver a mentéseit és a listáit tartja. |

A játékmappában vannak a mentések és a listák. Alapból Linuxon ~/.local/share/rustcraft, Windowson %APPDATA%\rustcraft, macOS-en ~/Library/Application Support/rustcraft. Minden világ egy mappa a saves/ alatt.

### Dockerrel

Minden kiadáshoz jár egy szerver-image. A világ a kötetre kerül:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Az image neve utáni argumentumok lecserélik az alapértelmezett --world world --port 8000 párost, például --world survival --seed 42 --max-players 8 --op Alice. A naplók a docker logs alá kerülnek, a docker stop pedig kilépés előtt menti a világot.

## Operátorok és jogosultságok

Egy dedikált szerveren minden parancs operátoroknak való, a modok parancsai is, kivéve a mindenki előtt nyitottakat: /list, /report, /orders és a hivatalos szerver parancsai. Mindenki más azt a választ kapja: „Operátornak kell lenned a /… használatához”. Egyjátékosban mindig operátor vagy. A parancsok a [[guide:commands|parancsok oldalán]] vannak.

- Az /op <játékos> és a /deop <játékos> operátorrá tesz egy játékost, vagy elveszi tőle.
- A /kick <játékos> [indok] lecsatlakoztat egy játékost, aki látja az indokot. A /ban <játékos> [indok] ki is tiltja, a /pardon <játékos> parancsig.
- A /whitelist on csak az engedélylistán lévő játékosokat és az operátorokat engedi be. A /whitelist add, a remove és a list kezeli; a /whitelist off újra mindenkit beenged.

A nevekben a kis- és nagybetű nem számít. A szóközös név idézőjelbe kerül: /kick "Bad Guy". A szerver a listákat a játékmappájában tartja: ops.ron, banned.ron és whitelist.ron. Operátort úgy is felvehetsz, hogy a szerver leállítva a ["name"] sort írod az ops.ron fájlba.

Egy --auth hub opcióval indított szerveren a listák nevek helyett fiókokat tárolnak: egy operátor névváltás után is az marad. Egy **realmen** a tulajdonos a Realmek fülön kezeli a tagokat és az operátorokat; ott az /op, a /deop, a /ban, a /pardon és a /whitelist csak ezt válaszolja. A /kick továbbra is működik.

## Amin a játékosok osztoznak

- **Az idő és az időjárás** mindenkinek ugyanaz. A /time és a /weather az egész szervernek megváltoztatja.
- **A nehézség** a világé.
- **A játékmód** minden játékos sajátja: a /gamemode csak a tiédet váltja. Az új játékosok a világ játékmódjában kezdenek.
- **Alvás**: az éjszaka csak akkor marad ki, ha minden élő online játékos (a minijátékok nézőit nem számítva) egyszerre alszik egy [[Bedroll]] tárgyban; a csevegés számolja az alvókat, és bármelyikük felkelhet reggel előtt ugrással vagy lopakodással. Minden játékosnak saját újraéledési pontja van.
- **A leltár, a hely, a tapasztalat és az eredmények** minden játékos sajátjai, a világ a nevükhöz tárolja őket (vagy a fiókjukhoz egy olyan szerveren, amely fiókot kér).
- **Harc más játékosokkal**: az ütések, a nyilak, a számszeríjvesszők és a dobófejszék más játékosokat is sebeznek, hacsak a világ *pvp* szabálya nincs kikapcsolva (alapból be van kapcsolva).
- **Csevegés**: nyomj T-t, írj, és nyomj Entert. Minden online játékos olvassa; egy parancs válasza csak ahhoz jut el, aki beírta.

Minden játékos maga választ látótávot, 1-től 64 chunkig, a Beállítások > Videó alatt vagy az O és a P gombbal. Egy szerver kevesebbet is adhat, legfeljebb a --max-render-distance értékét, és a Videó fül ezt ki is írja.

## Discord

A hivatalos Discord-szerver egy kattintásra van, a főmenü alján lévő *discord* linken. Amíg a Discord nyitva van a gépeden, a profilod ott mutatja, hogy rustcrafttal játszol, és azt is, hogy a menükben, egyjátékos módban, többjátékos módban vagy a hivatalos szerveren vagy. Ha elrejtenéd: **Beállítások**, **Felület**, „Discord-állapot”.
