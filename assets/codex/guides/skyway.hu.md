module: rustcraft:minigames
# Az Égút

Az Égút (*La Haute Voie*) a hivatalos hálózat versenye 1–16 játékosnak: egy pálya, amely egy rétről négy részben az égbe kapaszkodik, mindegyik egy-egy mozdulatodat kéri, és minden ellenőrzőpontnál több a felszerelésed. Lépj át a kapuján az Útvesztőé mellett, az Útvesztő szigetén a lobbyban, vagy írd be, hogy */play skyway*.

## A verseny

- Fuss az arany rajttól az arany célig. A világoskék alapok az ellenőrzőpontok: egy esés az utoljára elérthez visz vissza, annak a felszerelésével.
- Két ellenőrzőpont között minden részben vannak pihenők, világoskék betonból álló négyzetek a normál vonal padlójában: érj el egyet, és egy esés oda visz vissza. A pihenő nem változtat sem a felszereléseden, sem a helyezéseden, sem a kapukon.
- Minden résznek két vonala van a rajtjától az ellenőrzőpontjáig: a normál vonal a rész színében, és a szakértői vonal lilában, amely nehezebb és gyorsabb.
- Egy kör legfeljebb 10 percig tart. Nincs harc, nincs éhség, nincs esési sebzés, és nincs mit építeni vagy összetörni.
- Egy kör 2 szilánkot ad minden játékosnak, még 5-öt a célba érésért, és még 10-et a kör legjobb idejéért.

## A részek és a felszerelés

| Rész | A mozdulatai | A felszerelésed |
|---|---|---|
| 1. La Piste | Nagy ugrások csúszásból olyan rések felett, amelyeket futva nem ugrasz át, kétblokkos falak, amelyekre felhúzod magad, esések, amelyeket legurulsz | Semmi: a tested a felszerelésed |
| 2. La Cheminée | Kémények, amelyeket a faluktól elrugaszkodva mászol meg, jégfalak | A [[IceAxe|jégcsákányok]], az öveden |
| 3. Les Îles crochets | Lendülések a szigetek alatti vashorgonyokról, ugrógombák, egy kötélpálya | A [[ChainGrapple]] is |
| 4. Le Grand Vol | Hosszú siklás parázstartók felett, amelyek hője felemel, és parázsgyűrűk felett | A [[Elytra|szárnyak]] is |

- Minden ellenőrzőpont odaadja a felszerelését, és a célig nálad marad: a csákányok az első ellenőrzőponttól, a csáklya a másodiktól, a szárnyak a harmadiktól. Mindegyiket a kiegészítőhelyén viseled: a csákányokat egy passzív helyen, a csáklyát az aktív helyen, a kiegészítő gombjával (V) dobva, a szárnyakat a hátadon.
- Egy esés visszaadja az ellenőrzőpontod felszerelését, teljes mászóerővel és a szárnyak összes szárnycsapásával.
- A mozdulatok ugyanazok, mint minden világban: a csúszásról, a nagy ugrásról, a rúgásról és a gurulásról lásd: [[guide:controls|irányítás]], a mászásról pedig: [[guide:ice-axes|jégcsákányok]].

## A klasszikus pálya

- Minden résznek három kézzel készült modulja van: ez 81 pálya, *skyway-00* és *skyway-80* között. A klasszikus pálya mindig ugyanaz, a *skyway-53*, minden szerveren.
- Minden pályának saját rekordjai és szellemei vannak.
- Egy operátor a */skyway* paranccsal látja a pályát és a moduljait, a */skyway <0-80>* paranccsal pedig két kör között egy másikat rak le, amely a szerver újraindításáig marad.

## A haladó útvonal

Amíg a körre vársz, válaszd ki az **Útvonal** beállítást: *Klasszikus*, a klasszikus pálya, vagy *Haladó*, egy sokkal hosszabb útvonal, amely sosem változik. Tizenhárom szakasza, tizenkét ellenőrzőpontja és egy célja van, és minden szakasz kölcsönadja a saját felszerelését, és annak a mozdulatait kéri; a szakasz címe megmondja, mit ad kölcsön, és hogyan használd. A haladó útvonal egy köre legfeljebb 40 percig tart, és saját rekordjai, szellemei és érmei vannak.

| Szakasz | A felszerelésed | A mozdulatai |
|---|---|---|
| 1. Les Haies | Semmi: a tested | Nagy ugrások csúszásból, felhúzódások, falrúgások, gurulások |
| 2. Les Ressorts | [[SpringSoles|Rugós talp]] | Guggolj, aztán ugorj, hogy olyan párkányokra pattanj, amelyeket egy ugrás nem ér el |
| 3. Les Rafales | [[GustAnklet|Széllökés-bokaperec]] | Második ugrás a levegőben, rések felett és lépcsőkre fel |
| 4. La Ruée | [[DashBracer|Rohamkarvédő]], széllökés-bokaperec | Roham a levegőben arra, amerre nézel, és egy második ugrás, hogy messzebb érj |
| 5. Les Crochets | [[ChainGrapple|Láncos csáklya]], széllökés-bokaperec | Lendülések horgonytól horgonyig, felhúzódás párkányokra |
| 6. La Paroi | [[IceAxe|Jégcsákányok]] | Jégfalak, amelyeken kapaszkodsz, mászol és átkelsz, egy ugrás egyikről a másikra |
| 7. Les Fusées | [[RocketBoots|Rakétacsizma]], széllökés-bokaperec | Szökkenések a rakéták tolóerejével, aztán egy ugrás a levegőben, amikor kifogytak |
| 8. Le Soufflet | [[GustBellows|Széllökés-fújtató]], széllökés-bokaperec | Széllökések, amelyek a nézéseddel ellentétes irányba fújnak: falakra és lépcsőkre fel, rések felett, egy szélcsatornán át |
| 9. La Plongée | [[DownCape|Pehelyköpeny]], [[AnvilHeels|üllősarok]] | Lassú, kormányzott esés sziklafüggönyök alatt, becsapódások sziklatűkre, egy messzire siklott pattanás |
| 10. La Lumière | [[LightTether|Fénykötél]] | Csáklya, amely messzire ér, esés közben is |
| 11. Les Tyroliennes | Láncos csáklya, széllökés-bokaperec | Három kötélpálya lefelé az égen, egy elkapás a levegőben, alul a csáklya |
| 12. L’Envol | [[Elytra|Parázsszárny]], rakétacsizma | Siklás egy mólóról, egy tábortüzekből rakott tűzhely, amelynek hője egy teraszra emel, parázsablakok egy zuhanásban, gombák egy utolsó sikláshoz |
| 13. La Couronne | Láncos csáklya, szárnyak, széllökés-bokaperec | Ugrások csúszásból, egy kémény rúgásokkal, egy csáklyalánc légugrással a végén, egy behúzás, egy kötélpálya, egy siklás egy parázskoronán át az aranyig |

- A kötélpályákon kattints jobb gombbal a kábel alatt, hogy elkapd, és lopakodj, hogy elengedd: esés közben elkaphatod a következő kábelt.
- Egy esés a szakasz ellenőrzőpontjára visz vissza, a felszerelésével.

## Az érmek

Minden pályának saját éremidejei vannak, referenciafutásokból: minden modult egyszer a normál vonalán, egyszer a szakértői vonalán futnak végig, olyan bevitelekkel, amelyeket a játék a saját mozgásával játszik vissza.

| Érem | Idő |
|---|---|
| Parázs | Minden szakértői vonal, egyben végigfutva |
| Arany | Körülbelül negyedével lassabb, mint a parázs |
| Ezüst | A normál vonalak, kétötödével lassabban |
| Bronz | A normál vonalak kétszerese |

- A *skyway-53*, 2026 decemberének pályája, 40,5 mp-et kér a parázsért, 51,5 mp-et az aranyért, 58,5 mp-et az ezüstért és 83 mp-et a bronzért.
- A 81 pályán a parázs 38–44 mp-et kér, és egyik bronz sem többet 89 mp-nél.
- A haladó útvonal 3:42-t kér a parázsért, 4:40-et az aranyért, 5:13-at az ezüstért és 7:27,5-et a bronzért.

## Az École de l'Élan

Az Égút kapuja mögött, az Útvesztő szigetének egy teraszán az École de l'Élan az Égút minden mozdulatát gyakoroltatja, óra nélkül. Minden állomásnak van egy táblája a te nyelveden, és egy aranytömbje, amelyet el kell érned:

| Állomás | Mit tegyél |
|---|---|
| Csúszóugrás | Fuss, nyomd meg a Csúszás / gurulás gombot, és ugorj ki a csúszásból egy négyblokkos árok felett |
| Felhúzódás | Fuss neki egy kétblokkos falnak: felmászol rá |
| Gurulás | Ugorj le a kilátóról, öt blokkot, és nyomd meg a Csúszás / gurulás gombot, amikor földet érsz |
| Falrúgás | Mássz meg egy négyblokkos kéményt a faláról elrugaszkodva |
| Jégcsákányok | Mássz meg egy hat blokk magas jégfalat |
| Láncos csáklya | Lendülj át egy horgonyról egy ötblokkos árok felett |
| Ugrógomba | Pattanj fel a kilátóra |
| Kötélpálya | A kilátó szélén, az oszlopnál kattints jobb gombbal a kábelre, és csússz le rajta a terasz felett |
| Siklás | Siklj le egy kis toronyról, az út felett, az aranygyűrűig |

- A jégcsákányok, a csáklya és a szárnyak állomása odaadja őket neked. Az École visszaveszi, amikor elhagyod.
- Ha leesel az École-ról, az ajtajához kerülsz vissza.
