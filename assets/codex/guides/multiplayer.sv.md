# Flerspelare

Det finns fyra sätt att spela med andra. Det som skiljer dem åt är vilken dator världen körs på:

| Sätt att spela | Var världen körs | Hur andra går med |
|---|---|---|
| **Öppna min värld för vänner** | Din dator | En kod |
| **Server** | Datorn hos den som driver den | En adress |
| **Realm** | rustcrafts datorer, för dig och dina medlemmar | Ägaren lägger till dig |
| **Officiell server** | rustcrafts datorer, för alla | Ett klick |

Alla utom det första når du från **Flerspelare** i huvudmenyn, som har två flikar: *Servrar* och *Realms*. Servrar som släpper in vem som helst kräver inget konto; de tre andra kräver ett rustcraft-konto.

## Ditt namn och skin

Utan konto spelar du som Player, och dina enspelarvärldar behåller ditt förråd och din position vare sig du är inloggad eller inte. När du är inloggad ser andra spelare ditt kontos namn. Knappen med ditt namn i huvudmenyn öppnar ditt konto.

Knappen **Skin** under figuren i huvudmenyn väljer ett av de skins som följer med spelet; att byta kräver ett konto. För att bära ditt eget släpper du en PNG på 64x64 på fönstret medan skärmen Skin är öppen. De andra spelarna ser ditt skin, även ett du importerat.

## Gå med i en server

1. Öppna **Flerspelare**, sedan fliken *Servrar*.
2. Tryck på **Lägg till server** (Ctrl+N), ge den ett namn och dess adress: ett värdnamn eller en IPv4-adress, med eller utan port, som play.example.com eller 10.0.0.2:8000. Utan port används 8000.
3. Välj servern och tryck på **Gå med** (Enter).

Varje server visar sin status: *Online* med sina spelare (som 3 / 20) och sin latens, *Offline*, *Okänd värd*, *Felaktig adress* eller *Inkompatibel* (en annan version av spelet). En server som visas som Offline kan ändå gå att ansluta till: den kanske bara döljer sin statusport. Välj en server med Pil upp och Pil ned, ta bort den med Del, uppdatera listan med F5 och gå tillbaka med Esc.

Servrar nås bara via IPv4.

### När det inte går att ansluta

| Meddelande | Vad du gör |
|---|---|
| Kan inte nå ”…” | Servern svarade inte inom 10 sekunder. Kontrollera att den körs och att båda dess UDP-portar är öppna. |
| ”…” kör en annan version | Anslut med samma version av rustcraft som servern. |
| ”…” är full | Servern har inte plats för en spelare till. Försök igen senare. |
| ”…” avvisade dig | Oftast är en spelare med ditt namn redan på servern: logga in på ditt konto, eller försök igen senare. |
| Ditt namn godtas inte | Servern avvisade namnet du spelar under. |
| Anslutningen till ”…” bröts, ”…” stannade | Servern slutade svara, eller stängdes av. |
| Frånkopplad från ”…” | Servern kopplade från dig och säger varför: du sparkades ut eller bannlystes, eller så står du inte på dess vitlista. |

## Konton

Du behöver inget konto för att spela ensam eller på en server som släpper in vem som helst. Spelet ber om ett bara när något kräver det: att gå med på den officiella servern eller en server, öppna vännerna, eller byta skin. Kontofönstret loggar då in dig eller skapar kontot, och fortsätter med det du ville göra. Du kan också öppna det från knappen med ditt namn i huvudmenyn:

- **Skapa konto**: ett användarnamn på 3 till 20 bokstäver, siffror eller _, och ett lösenord på minst 10 tecken. Spelet visar sedan en **återställningskod, en enda gång**. Skriv ner den: det är enda vägen tillbaka till kontot om du glömmer lösenordet.
- **Logga in**: en session varar i 90 dagar efter att den senast användes. Launchern och rustcraft.dev loggar in på samma konto.
- **Glömt lösenordet?**: ditt användarnamn, återställningskoden och ett nytt lösenord.
- **Logga ut**, från samma fönster.

På en server som släpper in vem som helst är du två olika spelare inloggad och utloggad, var och en med sitt eget förråd och sin egen position.

## Bjuda in vänner

En enspelarvärld tar emot upp till 4 vänner, även när ingen av er kan öppna en port, som på en telefons 4G.

- Öppna **Vänner** i din världs spelmeny och slå på **Öppna min värld för vänner**: du får en kod som K7Q-4PM, som **Kopiera kod** kopierar. Att slå av det, eller lämna världen, avslutar inbjudan.
- Dina vänner trycker på **Gå med en vän** på skärmen Flerspelare och skriver koden.
- Världen stannar på din dator: den finns bara där medan du spelar. Alla som har koden kan gå med, så ge den bara till vänner.

## Realms

En realm är en värld som rustcraft håller igång åt dig och dina medlemmar: den finns där även när du är borta. Fliken *Realms* listar, när du är inloggad, de realms du äger eller är medlem i. Du behöver varken en server eller en öppen port.

- **Gå med** startar en stoppad realm, väntar upp till en minut på den, och ansluter. Vilken medlem som helst kan starta en realm.
- Bara ägaren, operatörerna och medlemmarna kan gå med. Ägaren lägger till spelare med användarnamn (**Medlemmar**), gör dem till operatörer eller till medlemmar igen, och tar bort dem.
- **Skapa en realm** (namn, valfritt frö, spelläge, svårighetsgrad, världstyp) är bara för konton som fått rätt till det; fråga den som driver rustcrafts servrar.
- **Stoppa** sparar och stoppar realmen. **Radera** tar bort den från din lista; dess filer sparas i 30 dagar.
- En realm som ingen spelar på i 10 minuter sparas och stoppas av sig själv. rustcraft kör 3 realms åt gången: när alla är upptagna får du försöka igen senare.

## Den officiella servern

**Officiell server**, överst på fliken *Servrar*, är den offentliga servern för minispel: logga in på ditt rustcraft-konto först. Du kommer till **Le Brasier**, en grön ö ovanför molnen; hoppplattorna tar dig till varje spels holme och tillbaka, med dess namn svävande högt ovanför. Varje holme har portalen till sitt spel, och dess värd visar spelets kort vid ett högerklick. Gå genom en portal, eller skriv */play <game>*.

**Med en vän.** Skriv */party invite <name>*; din vän skriver */party accept*. Den som bjöd in leder: när ledaren tar en portal går hela gruppen till samma match. I väntrummet hoppar */start* från alla över nedräkningen, och **Spela igen** på resultatskärmen håller er tillsammans.

**Din profil.** Tryck på **J**, eller skriv */profile*: din nivå, dina skärvor och dina rekord.

**AI-spelare.** När få är online kan spelare styrda av AI fylla matcherna och liva upp Le Brasier. De tjänar inga belöningar och syns inte i någon rankning; dina egna belöningar ändras inte.

| Spel | På två |
|---|---|
| Replika | Kopiera fem modeller på din egen platta; bästa totalen vinner. |
| Muren | Ducka för väggarna sida vid sida; två vunna rundor tar matchen. |
| Ras | Håll dig uppe på våningar av snö som smulas sönder under dina fötter, tre rundor. |
| Labyrinten | Tävla på banan mot varandras spöke. |
| Passet | Bygg en bro över tomheten och hoppa ner i den andras mål; först till 5. |
| Buren | Knuffa av den andra, eller håll mitten; bäst av 7 rundor. |
| Nedstigningen | Gå ner i Avgrunden tillsammans och klättra tillbaka med bytet. |
| Bed Wars | Vakta din säng, handla hos din butiksägare, bygg en bro över och förstör den andras; en duell bas mot bas. |
| Skyblock | Få din ö att växa från ett L av gräs över tomheten: generatorns kullersten, utmaningar och himlens order; högst nivå vinner. |

## Driva en egen server

Arkivet med varje utgåva för Windows och Linux rymmer spelet och den dedikerade servern sida vid sida: bin/rustcraft-server (bin\rustcraft-server.exe på Windows). Behåll mappen data bredvid bin. Starta den från en terminal:

**rustcraft-server --world survival --op DittNamn**

Alternativet --op gör dig till den första operatören. Öppna sedan **två UDP-portar** i brandväggen och vidarebefordra dem i routern: spelporten (8000 som standard) och nästa (8001), som svarar serverlistan. Spelare ansluter till din adress och spelporten.

Stoppa servern med Ctrl+C: den sparar världen och spelarna och avslutas sedan. Världen sparas också var 60:e sekund och när en spelare lämnar.

### Serverns alternativ

rustcraft-server --help listar alla. Fröet, världstypen, spelläget och svårighetsgraden gäller bara när världen skapas: en befintlig värld behåller sina egna.

| Alternativ | Standard | Vad det gör |
|---|---|---|
| --port <port> | 8000 | Spelets UDP-port. Serverlistan frågar efter statusen på porten + 1. |
| --world <name> | default | Världen att ladda från saves/<name>, som skapas om den inte finns. |
| --seed <number> | slumpmässigt | En ny världs frö. |
| --world-type <type> | default | För en ny värld: default, large-biomes, archipelago eller single-biome. |
| --biome <key> | | Biomen i en värld med en enda biom, som plains. |
| --game-mode <mode> | survival | Spelläget för spelarna i en ny värld: survival eller creative. |
| --difficulty <level> | normal | För en ny värld: peaceful, easy, normal eller hard. |
| --max-players <count> | 64 | Högsta antalet spelare samtidigt, från 1 till 64. |
| --max-render-distance <chunks> | 64 | Det största renderingsavståndet en spelare får begära. Höga värden kostar servern minne. |
| --op <name> | | Gör den här spelaren till operatör innan servern startar. Får upprepas. |
| --auth <mode> | offline | offline släpper in vem som helst under namnet de anger; hub släpper bara in spelare som är inloggade på ett rustcraft-konto. |
| --public-address <host[:port]> | | Adressen som spelarna skriver för att ansluta. Krävs med --auth hub. |
| --game-folder-path <path> | se nedan | Var servern har sina sparade världar och listor. |

Spelmappen rymmer de sparade världarna och listorna. Som standard är den ~/.local/share/rustcraft på Linux, %APPDATA%\rustcraft på Windows och ~/Library/Application Support/rustcraft på macOS. Varje värld är en mapp under saves/.

### Med Docker

Varje utgåva kommer med en avbild av servern. Världen hamnar i volymen:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argument efter avbildens namn ersätter standardvärdena --world world --port 8000, till exempel --world survival --seed 42 --max-players 8 --op Alice. Loggarna syns i docker logs, och docker stop sparar världen innan servern avslutas.

## Operatörer och rättigheter

På en dedikerad server är alla kommandon för operatörer, även moddarnas kommandon, utom de som är öppna för alla: /list, /report, /orders och den officiella serverns. Alla andra får svaret ”Du måste vara operatör för att använda /…”. I enspelarläget är du alltid operatör. Kommandona finns på [[guide:commands|kommandosidan]].

- /op <player> och /deop <player> gör en spelare till operatör, eller tar bort det.
- /kick <player> [reason] kopplar från en spelare, som ser anledningen. /ban <player> [reason] nekar dem dessutom tillträde fram till /pardon <player>.
- /whitelist on låter bara spelarna på vitlistan, och operatörerna, gå med. /whitelist add, remove och list hanterar den; /whitelist off släpper in vem som helst igen.

Namn jämförs utan hänsyn till stora och små bokstäver. Ett namn med mellanslag skrivs inom citattecken: /kick "Bad Guy". Servern har listorna i sin spelmapp som ops.ron, banned.ron och whitelist.ron. Du kan också göra någon till operatör genom att skriva ["name"] i ops.ron medan servern är stoppad.

På en server som startats med --auth hub rymmer listorna konton i stället för namn: en operatör förblir det efter ett namnbyte. På en **realm** hanterar ägaren medlemmar och operatörer från fliken Realms; där svarar /op, /deop, /ban, /pardon och /whitelist bara just det. /kick fungerar fortfarande.

## Vad spelare delar

- **Tiden och vädret** är desamma för alla. /time och /weather ändrar dem för hela servern.
- **Svårighetsgraden** hör till världen.
- **Spelläget** hör till varje spelare: /gamemode ändrar bara ditt eget. Nya spelare börjar i världens spelläge.
- **Sömn**: en natt hoppas bara över när alla levande spelare online (bortsett från åskådare i ett minispel) sover i en [[Bedroll|sovsäck]] samtidigt; chatten räknar de sovande, och vem som helst av dem kan gå upp före morgonen genom att hoppa eller smyga. Varje spelare har sin egen återuppståndelsepunkt.
- **Förråd, position, erfarenhet och prestationer** är varje spelares egna, och världen sparar dem under spelarens namn (eller konto på en server som kräver konton).
- **Strid mot andra spelare**: slag, pilar, armborstbultar och kastade yxor skadar andra spelare, om inte världsregeln *pvp* är av (den är på som standard).
- **Chatt**: tryck på T, skriv, och tryck på Enter. Alla spelare online läser det; svaret på ett kommando går bara till den som skrev det.

Varje spelare väljer ett renderingsavstånd, från 1 till 64 chunkar, i Inställningar > Grafik eller med O och P. En server kan ge mindre, upp till sitt --max-render-distance, och fliken Grafik säger det.

## Discord

Den officiella Discord-servern är ett klick bort, från länken *discord* längst ner i huvudmenyn. Medan Discord är öppet på din dator visar din profil där att du spelar rustcraft, och om du är i menyerna, spelar själv, i flerspelarläget eller på den officiella servern. För att dölja det: **Inställningar**, **Gränssnitt**, ”Discord-status”.
