# Kommandon

Kommandon skrivs i chatten: tryck på **T**, eller på **/** för att öppna chatten med snedstrecket redan skrivet. Medan du skriver föreslår chatten kommandonamn, argument och föremålsnamn: ta ett förslag med **Tab**, flytta mellan dem med **Pil upp** och **Pil ned**. En rad som redan är uppenbart fel visar vad servern skulle svara.

## Vem som får använda dem

- **I enspelarläget** kan du köra alla kommandon.
- **På en server** är */list*, */report*, */orders* och den officiella serverns kommandon (*/party*, */profile*, */workshop*) öppna för alla. Alla andra kommandon, även de som moddar lägger till, är för **operatörer**; andra får svaret ”Du måste vara operatör för att använda /…”. Se [[guide:multiplayer|flerspelare]] för att bli en.
- Svaret på ett kommando går bara till den som skrev det.

## Alla kommandon

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: hoppar fram till nästa gång klockan visar det; */time add <hours>* låter timmar gå.
- */give <item> <count> [player]*: ger föremål till dig, eller till spelaren du nämner.
- */gamemode <survival|creative|adventure|spectator>*: byter ditt eget spelläge.
- */spectator*: gör dig till åskådare, eller tar dig tillbaka till läget du hade.
- */gamerule <rule> [true|false]*: slår på eller av en av världens regler, eller säger hur den står.
- */weather <clear|rain|thunder> [seconds]*: ställer in vädret.
- */difficulty <peaceful|easy|normal|hard>*: ställer in världens svårighetsgrad.
- */locate <place>*: hittar närmaste biom, by, fängelsehåla, skeppsvrak, havsunder eller grottbiom.
- */tp <x> <y> <z>*: för dig till koordinaterna; */tp <player>* för dig till en spelare.
- */giant <titan|wyrm|behemoth> [size]*: för fram en jätte framför dig; */giant kill* fäller den närmaste. Se [[guide:giants|jättarna]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: fyller lådan mellan två hörn med ett block, eller med *air*; */undo* och */redo* ångrar din senaste redigering och gör om den. Se [[guide:architect|Arkitektläget]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: ändrar blocken utan att använda händerna (se Bygga, nedan).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: för fram varelser; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* tar bort dem (se Varelser, nedan).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: verkar på dig, eller på en spelare (se Spelare, nedan).
- */explode*, */lightning*, */sound*, */title*: för en föreställning (se nedan).
- */find <block> [radius]*: säger var närmaste block av en sort finns, upp till 128 block bort; */seed* säger världens frö.
- */agent <on|off>*: låter i enspelarläget ett program på din dator, en AI-agent som Claude Code, agera i din värld som du medan du spelar: se var du är, läsa blocken, bygga, köra kommandon, skriva i chatten. Varje bygge är en redigering som */undo* ångrar. Av tills du slår på det; */agent off*, eller att lämna världen, stänger av det.
- */claude <meddelande>*: pratar i en egen värld med Claude, som bygger med dig, spelar bredvid dig eller tar över dina kontroller när du ber om det; ensamt öppnar */claude* trådarna. Det kräver Claude Code på din dator. Se [[guide:claude|Claude]].
- */list*: nämner spelarna online. Öppet för alla.
- */report <player> <reason>*: rapporterar en spelare till den officiella serverns moderatorer. Öppet för alla.
- */bug [vad som gick fel]*: sparar det datorn vet om en bugg du just såg, för den som ska leta efter den: filmen av den senaste minuten, och på serverns sida (din egen, i enspelarläge) hela spelet sedan det öppnades, som kan spelas upp igen steg för steg. Det hamnar i *bug-reports/* i spelmappen och skickas ingenstans. Öppet för alla.
- */op <player>*, */deop <player>*: gör en spelare till operatör, eller tar bort det.
- */kick <player> [reason]*: kopplar från en spelare.
- */ban <player> [reason]*, */pardon <player>*: bannlyser en spelare, eller häver bannlysningen.
- */track lay <layout>*, */track lift [all]*, */track list*: lägger ett järnvägsspår, tar upp det eller listar spåren; */train spawn <car>*, */train remove*, */train list*: ställer en vagn på närmaste spår, tar bort den eller listar tågen. Se [[guide:trains|tågen]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: hanterar vitlistan.
- */transfer <player> <host:port>*: skickar en spelare till en annan server.
- */vehicle <spawn|save|anchor|remove|list> [name]*: ställer fram ett fordon från en ritning framför dig, sparar det närmaste som en ritning, ankrar eller lossar det, tar bort det, eller listar dem. Se [[guide:vehicles|fordonen]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: listar omloppsstationerna, för dig till en, grundar en, eller släpper dess Tråd. Se [[guide:orbital-stations|omloppsstationerna]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: kallar fram en katastrof, stoppar den, eller berättar vad som rasar. Se [[guide:disasters|katastroferna]].
- */orders*, */orders take <number>*, */orders drop <number>*: orderna på beställningstavlan närmast dig. Öppet för alla. Se [[guide:trading|byteshandel]].
- */reload*: läser innehållsfilerna igen: block, föremål, recept, varelser.
- */packs*: spelets paket, vilka av dem världen har på, deras versioner och läget för deras moddar; */modules*: de officiella moduler världen har på och av, och dess upplevelse.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: skriver lådan mellan de två hörnen som en sparad karta, i *saved_maps/* i spelmappen, för att följa med ett paket.
- */party*, */profile*, */workshop*: på den officiella servern (se nedan).

Ord inom *<vinkelparenteser>* krävs; *[reason]* får utelämnas. *a|b* betyder ett av orden.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Antalet krävs, och måste vara ett heltal över 0. Föremålen går till dig, spelaren som skrev kommandot, eller till spelaren du nämner efter: */give oak_log 64 Alice*. Det som inte får plats i ditt förråd faller vid dina fötter, upp till 36 högar till; allt därutöver går förlorat, och svaret säger hur många.

### Föremålsnamn

Ett föremåls namn är dess engelska namn med små bokstäver och understreck i stället för mellanslag: [[OakLog]] är *oak_log*, [[IronIngot]] är *iron_ingot*. Stora och små bokstäver spelar ingen roll, och *OakLog* fungerar också. Chatten föreslår namn medan du skriver.

Några föremål har ett kommandonamn som skiljer sig från det engelska namnet:

{{table commands.renamed | Föremål | Kommandonamn}}

Alla föremål finns på [[page:items|föremålssidan]].

## /time

*/time set day* (eller *noon*) hoppar till nästa mitt på dagen, */time set night* (eller *midnight*) till nästa midnatt, *dawn* och *dusk* till klockan 6 och 18; ett tal är en timme på dygnet: */time set 7.5*. */time add 3* låter tre timmar gå. Timmen är den som gäller där du står: på en rund värld har varje plats sin egen (se [[guide:weather|dag, natt och väder]]). Klockan går aldrig bakåt, och på en server ändras tiden för alla.

## /weather

*/weather clear*, */weather rain* eller */weather thunder* startar det vädret så länge det skulle ha varat av sig själv, eller så många sekunder du säger (*/weather rain 600*), sedan går växlingen vidare som vanligt. Det gäller hela världen.

## /gamemode

*/gamemode creative*, */gamemode survival* eller */gamemode adventure* byter bara ditt eget spelläge. Stora och små bokstäver spelar ingen roll. Lämnar du kreativt läge medan du flyger landar du. */spectator* gör dig till åskådare, där du flyger osedd genom block och inte rör något; skrivet igen ger det tillbaka läget du hade. Se [[guide:game-modes|spellägen]].

## /gamerule

*/gamerule hunger false* stänger av en av världens regler, *true* slår på den igen; */gamerule hunger* säger hur den står. Alla regler utom *keep_inventory* är på i en ny värld, om inte dess panel Regler ställt in dem annorlunda, och världen behåller dem när den sparas.

- *hunger*: maten sjunker. Av förblir den full.
- *natural_regen*: hälsan kommer tillbaka av sig själv. Av läker bara drycker.
- *fall_damage*: fall skadar.
- *mob_spawning*: varelser dyker upp av sig själva. Av kommer de bara ur framkallningsägg.
- *item_drops*: det som bryts eller dödas tappar sina föremål, och de döda tappar sina. Av tappas inget, och de döda behåller sitt förråd.
- *keep_inventory*: av som standard. På behåller de döda sitt förråd och sin erfarenhet; det som bryts eller dödas tappar ändå: */gamerule keep_inventory true*.
- *daylight_cycle*: dagen går. Av står tiden på dygnet stilla.
- *weather*: vädret växlar av sig självt. Av förblir det som det är.
- *pvp*: spelare får skada varandra.
- *combat*: hur spelare slåss med sina vapen, *crossed* (korsade klingor, standard) eller *classic*: */gamerule combat classic*. Classic behåller de gamla reglerna: förhastade slag, kritiska hoppträffar, ett ögonblick av oberörbarhet efter varje träff, och en yxa som slår ner en sköld.
- *derailing*: ett tåg som körs för fort i en kurva lämnar [[guide:trains|rälsen]], och slår sönder det det möter. Av håller det sig kvar.

En regel per familj av rörelser, som det officiella nätverkets spel ställer in för sina banor (ingen uppklättring på en parkourbana, inget som räddar en spelare som knuffats av en arena):

- *sliding*: glidningen, det långa hoppet ur den och rullningen. Av gör Glid / rulla ingenting, och en hård landning skadar direkt.
- *mantling*: en kant ett eller två block hög kan klättras upp på. Av stoppar den dig.
- *wall_kicking*: Hoppa i luften mot en vägg sparkar ifrån den.
- *gliding*: vingarna öppnas. Av gör de inte det, och en pågående glidflygning fäller ihop dem.
- *flapping*: vingarnas krafter: vingslagen, rusningen med [[StormWings]], svävningen med [[VeilWings]], och vingslagen hos en riden wyvern. Av glidflyger vingarna bara, och en wyvern glider neråt.
- *grappling*: kroken på en kedjeänterhake eller en ljuslina fastnar. Av kastas den inte, och en utkastad kedja släpps.
- *ziplining*: spelarna hänger i linbanorna. Av går det inte att gripa en kabel, och den som åker släpper.
- *bouncing*: studssvamparna kastar dig upp igen. Av tar deras hattar bara emot fallet.
- *blinking*: eterrunorna (etersteget, den stigande pelaren och eterbron). Av kastas ingen runa; en pelare eller en bro som redan kastats varar tiden ut.
- *climbing*: [[IceAxe|isyxorna]] hugger i väggar. Av gör de inte det, och den som klättrar släpper.
- *air_jumping*: [[GustAnklet|Vindstötsfotringen]] hoppar en gång till i luften. Av gör ett tryck på Hoppa i luften inte det.
- *rocketing*: [[RocketBoots|Raketkängorna]] ger kraft medan Hoppa hålls inne i luften. Av ger de ingen.
- *slow_falling*: [[DownCape|Dunmanteln]] bromsar ett fall medan Hoppa hålls inne. Av bromsar den inget.
- *charged_jumping*: [[SpringSoles|Fjädersulorna]] laddar ett hopp medan Smyg hålls inne på marken, och gör en studs högre. Av är hoppet ett vanligt hopp.
- *slamming*: [[AnvilHeels|Städklackarna]] gör ett nedslag vid ett tryck på Smyg i luften. Av gör de inte det.
- *gusting*: [[GustBellows|Vindstötsbälgen]] blåser vid ett tryck på tillbehörstangenten. Av blåser den inget.
- *dashing*: [[DashBracer|Rusningsarmskyddet]] rusar vid ett tryck på tillbehörstangenten. Av gör det inte det.
- *jetpacking*: [[Jetpack|jetpacken]] ger fart och bromsar där du väger lite. Av gör den ingenting.
- *magnetising*: [[MagneticBoots|magnetkängorna]] håller dig vid det du driver emot. Av fastnar de inte i något och släpper.
- *auto_stepping*: med pekkontrollerna går du upp på ett block utan att hoppa. Av hoppar du.
- *finger_aiming*: med pekkontrollerna går det att sikta på blocken med ett finger. Av siktar alla med hårkorset.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* eller *hard* ställer in världens svårighetsgrad. Fridfull tar bort alla fientliga varelser på nästa tick. Hur svårighetsgraden ändrar fientliga varelsers skada står på [[guide:combat|stridssidan]].

## /locate

*/locate* hittar närmaste plats av en sort och svarar med dess koordinater och avstånd, till exempel ”Närmaste by är vid 412 -880, 976 block bort”. En sökning kan ta en stund; svaret kommer när den är klar.

| Kommando | Hittar | Koordinaterna för |
|---|---|---|
| */locate biome <biome>* | En biom, inom 4096 block | En punkt i den (X och Z) |
| */locate village* | En by, inom 4096 block | Dess mitt (X och Z) |
| */locate ruin* | En ruin, inom 2048 block | Dess dörr (X, Y och Z) |
| */locate crypt* | En krypta, inom 2048 block | Dess dörr (X, Y och Z) |
| */locate sanctuary* | En helgedom, inom 2048 block | Dess dörr (X, Y och Z) |
| */locate temple* | Ett begravt tempel, inom 4096 block | Vägen in (X, Y och Z) |
| */locate fortress* | En fallen fästning, inom 4096 block | Vägen in (X, Y och Z) |
| */locate sunken_city* | En sjunken stad, inom 4096 block | Vägen in (X, Y och Z) |
| */locate shipwreck* | Ett skeppsvrak, inom 2048 block | Dess kista (X, Y och Z) |
| */locate drowned_town* | En dränkt stad, inom 4096 block | Dess plats (X, Y och Z) |
| */locate ship_graveyard* | En skeppskyrkogård, inom 4096 block | Dess plats (X, Y och Z) |
| */locate blue_hole* | Ett blått hål, inom 4096 block | Dess plats (X, Y och Z) |
| */locate barrier_reef* | Ett barriärrev, inom 4096 block | Dess plats (X, Y och Z) |
| */locate sargasso_sea* | Ett sargassohav, inom 4096 block | Dess plats (X, Y och Z) |
| */locate lush_caves* | Frodiga grottor, inom 2048 block | En punkt i dem (X, Y och Z) |
| */locate crystal_caves* | Kristallgrottor, inom 2048 block | En punkt i dem (X, Y och Z) |
| */locate basalt_galleries* | Basaltgångar, inom 2048 block | En punkt i dem (X, Y och Z) |
| */locate limestone_halls* | Kalkstenssalar, inom 2048 block | En punkt i dem (X, Y och Z) |
| */locate glowworm_grottoes* | Lysmaskgrottor, inom 2048 block | En punkt i dem (X, Y och Z) |

- Frodiga grottor, kristallgrottor och basaltgångar finns bara i djupa världar.
- En värld skapad utan byar eller fängelsehålor svarar att den inte har några.
- Havets under finns bara i världar som har de nya haven. Se [[guide:seas|hav och öar]].
- Se [[guide:structures|byggnader]] för vad byar och fängelsehålor rymmer.

### Biomnycklar

*/locate biome* tar en bioms nyckel, som i */locate biome jungle*. En biom som en modd lägger till skrivs med sin namnrymd, som *mymod:name*; grundspelets kan också skrivas *rustcraft:jungle*.

{{table commands.biomes | Biom | Nyckel}}

## /tp

*/tp 412 70 -880* för dig dit, med fötterna på höjd 70: ett helt X eller Z är mitten av sitt block. En koordinat skriven *~* är där du är, och *~10* eller *~-10* så många block därifrån: */tp ~ ~50 ~* lyfter dig 50 block. Välj en höjd över marken, annars hamnar du inne i den; koordinaterna som */locate* svarar med är en bra början.

*/tp Alice* för dig dit Alice står, även till en vägg om Alice går på en; ett namn med mellanslag skrivs inom citattecken: */tp "Bad Guy"*.

## Bygga

De här kommandona ändrar blocken som [[guide:architect|Arkitektläget]] gör, utan dess verktyg: vart och ett är en redigering, som */undo* ångrar. Koordinater får skrivas *~*, som för */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: efter blocket, i den här ordningen och var och en om du vill, cellerna som fylls (*solid*, *hollow*, *walls*, *outline*), formen (*cuboid*, *cylinder*, *sphere*) och cellerna som får ändras (*all*, *empty* för dem som inte rymmer något, *blocks* för dem som rymmer något).
- */setblock ~ ~ ~5 oak_door@south*: lägger ett block; en dörr eller en säng kommer hel.
- */replace 0 64 0 10 70 10 stone glass*: byter varje block av en sort mot ett annat i en låda; *air* fungerar på båda sidorna.
- */copy 0 64 0 10 70 10*, sedan */paste 40 64 0 90 skip_air*: kopierar en låda och lägger den sedan med sitt lägsta hörn där, vriden 90, 180 eller 270 grader, utan sina tomma celler om du skriver *skip_air*. */cut* kopierar och tömmer sedan.
- */stack 0 64 0 10 70 10 east 3*: upprepar en låda tre gånger mot *north*, *south*, *east*, *west*, *up* eller *down*.
- */blueprint save hut 0 64 0 10 70 10* sparar en låda i din spelmapp, */blueprint load hut* kopierar den, redo för */paste* i vilken värld som helst, och */blueprint list* nämner dem.

Ett block namnges som i */give*, med riktningen efter ett *@* om det har en: *oak_stairs@north*. Flera åtskilda med kommatecken ger en blandning: *stone,stone,cobblestone* är två tredjedelar sten.

## Varelser

- */summon sheep*: ett får där du siktar, eller precis framför dig. */summon wolf 3 ~ ~ ~10 tame*: tre tämjda vargar tio block söderut. *baby* gör den till en unge, och *still* håller den kvar där den står. Upp till 64 på en gång; bossarna kommer på sitt eget sätt, och jättarna med */giant*.
- */kill hostiles*: tar bort de fientliga varelserna inom 64 block, eller inom radien du anger: */kill sheep 20*. *items* rensar det som ligger på marken. Bossar, riddjur med ryttare och tämjda varelser blir kvar, och svaret säger hur många som skonades och varför. För att ta bort även dina egna tämjda varelser, skriv deras sort och lägg till *tame*: */kill wolf 8 tame*. Andra spelares blir alltid kvar. En varelses id, som Claude kan läsa, tar bort bara den.

## Spelare

- */effect swiftness 60 2*: effekten, dess sekunder, dess nivå, och en spelare om den inte är till dig: */effect swiftness 60 2 Alice*. */effect clear* avslutar alla.
- */heal*: ger tillbaka all hälsa och mat.
- */clear dirt*: tar ett föremål från dig, */clear all* allt utom tillbehören du bär.
- */enchant sharpness 3*: förtrollar föremålet i din hand, på högsta nivå om du inte anger någon.
- */spawnpoint*: du kommer tillbaka hit när du dör, tills du sover i en säng; */spawnpoint 0 64 0* för en annan plats.

## För en föreställning

- */explode ~ ~ ~20 6*: en smäll med den styrkan där, 4 för en TNT, 12 som mest. */undo* lagar den inte.
- */lightning ~10 ~*: slår ner i det högsta blocket i en kolumn.
- */sound mob/sheep/cry1*: spelar ett ljud för spelarna omkring dig, med en volym från 0 till 4 om du vill.
- */title Portarna öppnas | vid midnatt*: visar en rubrik på alla skärmar, och efter *|* en rad under den.

## På den officiella servern

De här är öppna för alla, och fungerar bara på den officiella servern.

- */party invite Alex*: bjuder in Alex till din grupp; Alex svarar */party accept*. Den som bjöd in leder: när ledaren tar en portal går hela gruppen till samma match. */party list* visar gruppen, */party leave* lämnar den, och ledaren kan */party kick* en medlem.
- */profile*: öppnar din profil: din nivå, dina skärvor och dina rekord.
- */workshop*: öppnar Verkstaden med kosmetika; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* och */workshop unequip <kind>* gör samma sak från chatten.

## /list

*/list* svarar med spelarna online, i bokstavsordning: ”2 spelare online: Alex, Steve”. Vem som helst får köra det.

## /report

På den officiella servern skickar */report Alex förolämpningar i chatten* en rapport om Alex, som måste vara online, till moderatorerna; anledningen krävs, upp till 200 tecken. Vem som helst får köra det, några gånger i timmen. På andra ställen svarar det att det bara finns på den officiella servern. På alla servrar tar chatten högst emot 5 meddelanden på 10 sekunder från en spelare.

## Operatörskommandon

De här styr vem som får spela på en dedikerad server.

- */op Alex*, */deop Alex*: gör Alex till operatör, eller tar bort det.
- */kick Alex för högljudd*: kopplar från Alex, som ser ”Du sparkades ut från servern: för högljudd”.
- */ban Alex förstörelse*: kopplar från Alex och nekar spelaren tillträde från och med då, med anledningen. */pardon Alex* häver bannlysningen.
- */whitelist on* och */whitelist off*: när den är på kan bara spelarna på vitlistan och operatörerna gå med. */whitelist add Alex*, */whitelist remove Alex* och */whitelist list* hanterar den.

Namn jämförs utan hänsyn till stora och små bokstäver. Utom för */kick* behöver spelaren inte vara online. Ett namn med mellanslag skrivs inom citattecken: */ban "Bad Guy"*. På en realm hanteras medlemmarna från fliken Realms i stället, och bara */kick* fungerar.
