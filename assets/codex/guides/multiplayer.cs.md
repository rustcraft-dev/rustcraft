# Hra více hráčů

S ostatními se dá hrát čtyřmi způsoby. Liší se tím, na jakém stroji svět běží:

| Způsob hry | Kde svět běží | Jak se ostatní připojí |
|---|---|---|
| **Otevřít můj svět přátelům** | Na tvém počítači | Kódem |
| **Server** | Na stroji toho, kdo ho provozuje | Adresou |
| **Realm** | Na strojích rustcraftu, pro tebe a tvoje členy | Přidá je vlastník |
| **Oficiální server** | Na strojích rustcraftu, pro všechny | Jedním kliknutím |

Ke všem kromě prvního se dostaneš přes **Více hráčů** v hlavním menu, kde jsou dvě karty: *Servery* a *Realmy*. Servery, které berou každého, účet nepotřebují; ostatní tři potřebují účet rustcraft.

## Tvoje jméno a skin

Bez účtu hraješ jako Player a tvoje světy pro jednoho si inventář i polohu pamatují, ať jsi přihlášený, nebo ne. Když jsi přihlášený, vidí ostatní hráči jméno tvého účtu. Účet otevřeš tlačítkem se svým jménem v hlavním menu.

Tlačítko **Skin** pod postavou v hlavním menu vybírá jeden ze skinů, které jsou součástí hry; na změnu je potřeba účet. Vlastní si oblékneš tak, že na okno s otevřenou obrazovkou Skin přetáhneš PNG 64x64. Ostatní hráči tvůj skin uvidí, i ten importovaný.

## Připojení k serveru

1. Otevři **Více hráčů** a pak kartu *Servery*.
2. Stiskni **Přidat server** (Ctrl+N), pojmenuj ho a zadej jeho adresu: název hostitele nebo adresu IPv4, s portem nebo bez něj, třeba play.example.com nebo 10.0.0.2:8000. Bez portu se použije 8000.
3. Vyber server a stiskni **Připojit** (Enter).

Každý server ukazuje svůj stav: *Online* s počtem hráčů (třeba 3 / 20) a odezvou, *Offline*, *Neznámý hostitel*, *Špatná adresa* nebo *Nekompatibilní* (jiná verze hry). K serveru, který ukazuje Offline, se přesto může dát připojit: možná jen skrývá svůj stavový port. Server vybereš šipkami nahoru a dolů, Del ho odebere, F5 obnoví seznam a Esc tě vrátí zpět.

K serverům se dá připojit jen přes IPv4.

### Když se připojení nepovede

| Zpráva | Co udělat |
|---|---|
| „…“ je nedostupný | Server do 10 sekund neodpověděl. Zkontroluj, že běží a že má otevřené oba porty UDP. |
| „…“ běží na jiné verzi | Připoj se se stejnou verzí rustcraftu, jakou má server. |
| „…“ je plný | Na serveru není místo pro dalšího hráče. Zkus to později. |
| „…“ tě odmítl | Nejčastěji už na serveru je hráč s tvým jménem: přihlas se ke svému účtu, nebo to zkus později. |
| Tvoje jméno není přijato | Server odmítl jméno, pod kterým hraješ. |
| Spojení s „…“ ztraceno, „…“ se zastavil | Server přestal odpovídat nebo se vypnul. |
| Odpojeno od „…“ | Server tě odpojil a říká proč: byl jsi vyhozen, máš ban, nebo nejsi na jeho whitelistu. |

## Účty

Na hru pro jednoho ani na server, který bere každého, účet nepotřebuješ. Hra se na něj zeptá, jen když ho něco vyžaduje: připojení k oficiálnímu serveru nebo k serveru, otevření přátel nebo změna skinu. Okno účtu tě pak přihlásí nebo účet vytvoří a pokračuje v tom, co jsi chtěl. Otevřeš ho i tlačítkem se svým jménem v hlavním menu:

- **Vytvořit účet**: uživatelské jméno o 3 až 20 písmenech, číslicích nebo _ a heslo o aspoň 10 znacích. Hra pak **jednou ukáže kód pro obnovení**. Zapiš si ho: když heslo zapomeneš, je to jediná cesta zpět k účtu.
- **Přihlásit se**: relace trvá 90 dní od posledního použití. Ke stejnému účtu se přihlašuje i launcher a rustcraft.dev.
- **Zapomenuté heslo?**: tvoje uživatelské jméno, kód pro obnovení a nové heslo.
- **Odhlásit se**, ve stejném okně.

Na serveru, který bere každého, jsi přihlášený a nepřihlášený dva různí hráči, každý s vlastním inventářem a polohou.

## Pozvání přátel

Svět z obrazovky Jeden hráč pojme až 4 přátele, i když si ani jeden z vás nemůže otevřít port, třeba na 4G v telefonu.

- V herním menu svého světa otevři **Přátelé** a zapni **Otevřít můj svět přátelům**: dostaneš kód jako K7Q-4PM a **Kopírovat kód** ho zkopíruje. Vypnutí nebo odchod ze světa pozvánku ukončí.
- Tvoji přátelé stisknou **Připojit se k příteli** na obrazovce Více hráčů a kód napíšou.
- Svět zůstává na tvém počítači: je dostupný, jen když hraješ. Připojí se každý, kdo má kód, tak ho dávej jen přátelům.

## Realmy

Realm je svět, který rustcraft udržuje v chodu pro tebe a tvoje členy: je tu, i když jsi pryč. Karta *Realmy* po přihlášení vypíše realmy, které vlastníš nebo jejichž jsi členem. Nepotřebuješ server ani otevřený port.

- **Připojit** zastavený realm spustí, až minutu na něj počká a připojí tě. Spustit realm může každý člen.
- Připojit se můžou jen vlastník, operátoři a členové. Vlastník přidává hráče podle uživatelského jména (**Členové**), dělá z nich operátory nebo zase členy a odebírá je.
- **Vytvořit realm** (název, volitelné semínko, herní režim, obtížnost, typ světa) můžou jen účty, které k tomu dostaly oprávnění; zeptej se toho, kdo provozuje servery rustcraftu.
- **Zastavit** realm uloží a zastaví. **Smazat** ho odebere z tvého seznamu; jeho soubory se uchovají 30 dní.
- Realm, ve kterém 10 minut nikdo nehraje, se sám uloží a zastaví. rustcraft provozuje 3 realmy najednou: když jsou všechny obsazené, zkus to později.

## Oficiální server

**Oficiální server** nahoře na kartě *Servery* je veřejný server miniher: nejdřív se přihlas ke svému účtu rustcraft. Ocitneš se v **Le Brasier**, na zeleném ostrově nad mraky; skokové plošiny tě přenesou na ostrůvek každé hry a zpátky, její název se vznáší vysoko nad ním. Na každém ostrůvku je portál jeho hry a hostitel, který ti na pravé kliknutí ukáže její kartu. Projdi portálem, nebo napiš */play <game>*.

**S přítelem.** Napiš */party invite <name>*; tvůj přítel napíše */party accept*. Vede ten, kdo pozval: když vůdce projde portálem, jde celá skupina do stejné hry. V čekárně přeskočíte odpočet, když každý napíše */start*, a **Hrát znovu** ve výsledcích vás udrží pohromadě.

**Tvůj profil.** Stiskni **J**, nebo napiš */profile*: tvoje úroveň, střepy a rekordy.

**Hráči řízení AI.** Když je online málo lidí, můžou hry doplnit a Le Brasier oživit hráči řízení AI. Nedostávají odměny a neobjevují se v žádném žebříčku; na tvých odměnách se nic nemění.

| Hra | Ve dvou |
|---|---|
| Replika | Napodob pět modelů na vlastní ploše; vyhrává nejlepší součet. |
| Zeď | Uhýbejte zdem bok po boku; hru získají dvě vyhraná kola. |
| Zřícení | Udrž se nahoře na sněhových podlahách, které se ti drolí pod nohama, tři kola. |
| Bludiště | Závoďte na trati, každý proti duchovi toho druhého. |
| Průsmyk | Postav most přes prázdno a skoč do soupeřovy branky; na 5. |
| Klec | Shoď soupeře, nebo udrž střed; na 4 vítězná kola ze 7. |
| Sestup | Sejděte spolu do Propasti a vyšplhejte zpět s kořistí. |
| Bed Wars | Hlídej svou postel, nakupuj u svého obchodníka, postav most a rozbij jim tu jejich; souboj základny proti základně. |
| Skyblock | Rozšiřuj svůj ostrov z trávy ve tvaru L nad prázdnem: dlažební kámen z generátoru, výzvy a nebeské zakázky; vyhrává nejvyšší úroveň. |

## Provoz vlastního serveru

Archiv vydání pro Windows a Linux obsahuje hru i dedikovaný server vedle sebe: bin/rustcraft-server (bin\rustcraft-server.exe ve Windows). Složku data nech vedle bin. Spusť ho z terminálu:

**rustcraft-server --world survival --op YourName**

Volba --op z tebe udělá prvního operátora. Pak ve firewallu otevři **dva porty UDP** a na routeru je přesměruj: herní port (ve výchozím nastavení 8000) a ten následující (8001), který odpovídá seznamu serverů. Hráči se připojují na tvou adresu a herní port.

Server zastavíš klávesami Ctrl+C: uloží svět i hráče a skončí. Svět se ukládá i každých 60 sekund a při odchodu hráče.

### Volby serveru

Všechny vypíše rustcraft-server --help. Semínko, typ světa, herní režim a obtížnost platí jen při vytváření světa: existující svět si nechává svoje.

| Volba | Výchozí | Co dělá |
|---|---|---|
| --port <port> | 8000 | Port UDP hry. Seznam serverů se na stav ptá na portu + 1. |
| --world <name> | default | Svět, který se načte ze saves/<name>, a když neexistuje, vytvoří se. |
| --seed <number> | náhodné | Semínko nového světa. |
| --world-type <type> | default | Pro nový svět: default, large-biomes, archipelago nebo single-biome. |
| --biome <key> | | Biom světa s jediným biomem, třeba plains. |
| --game-mode <mode> | survival | Herní režim hráčů nového světa: survival nebo creative. |
| --difficulty <level> | normal | Pro nový svět: peaceful, easy, normal nebo hard. |
| --max-players <count> | 64 | Nejvíc hráčů najednou, od 1 do 64. |
| --max-render-distance <chunks> | 64 | Největší dohled, o který si hráč může říct. Vysoké hodnoty stojí server paměť. |
| --op <name> | | Udělá z tohoto hráče operátora ještě před spuštěním serveru. Dá se opakovat. |
| --auth <mode> | offline | offline bere každého pod jménem, které uvede; hub bere jen hráče přihlášené k účtu rustcraft. |
| --public-address <host[:port]> | | Adresa, kterou hráči píšou při připojení. Nutná s --auth hub. |
| --game-folder-path <path> | viz níže | Kam si server ukládá světy a seznamy. |

Ve složce hry jsou uložené světy a seznamy. Ve výchozím nastavení je to ~/.local/share/rustcraft na Linuxu, %APPDATA%\rustcraft ve Windows a ~/Library/Application Support/rustcraft na macOS. Každý svět je složka v saves/.

### S Dockerem

Ke každému vydání patří image serveru. Svět se ukládá do svazku:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumenty za názvem image nahradí výchozí --world world --port 8000, například --world survival --seed 42 --max-players 8 --op Alice. Logy jdou do docker logs a docker stop před ukončením svět uloží.

## Operátoři a oprávnění

Na dedikovaném serveru jsou všechny příkazy pro operátory, i příkazy modů, kromě těch, které jsou otevřené všem: /list, /report, /orders a příkazy oficiálního serveru. Ostatní dostanou odpověď „Pro /… musíš být operátor“. Ve hře pro jednoho jsi operátor vždycky. Příkazy najdeš na [[guide:commands|stránce příkazů]].

- /op <player> a /deop <player> z hráče udělají operátora, nebo mu to zase vezmou.
- /kick <player> [reason] hráče odpojí a ukáže mu důvod. /ban <player> [reason] mu navíc brání v návratu, dokud nepoužiješ /pardon <player>.
- /whitelist on pustí jen hráče z whitelistu a operátory. Spravuješ ho pomocí /whitelist add, remove a list; /whitelist off zase pustí kohokoli.

U jmen nezáleží na velikosti písmen. Jméno s mezerami patří do uvozovek: /kick "Bad Guy". Seznamy si server ukládá do složky hry jako ops.ron, banned.ron a whitelist.ron. Operátora můžeš udělat i tak, že při zastaveném serveru zapíšeš do ops.ron ["name"].

Na serveru spuštěném s --auth hub obsahují seznamy účty místo jmen: operátor jím zůstane i po změně jména. V **realmu** spravuje členy a operátory vlastník na kartě Realmy; /op, /deop, /ban, /pardon a /whitelist tam jen odpoví, že to tak je. /kick funguje dál.

## Co hráči sdílejí

- **Čas a počasí** jsou pro všechny stejné. /time a /weather je mění na celém serveru.
- **Obtížnost** patří světu.
- **Herní režim** patří každému hráči: /gamemode mění jen ten tvůj. Noví hráči začínají v herním režimu světa.
- **Spánek**: noc se přeskočí, až když ve stejnou chvíli spí ve spacáku ([[Bedroll]]) všichni živí hráči online (kromě diváků miniher); chat spáče počítá a každý z nich může před ránem vstát skokem nebo plížením. Každý hráč má vlastní místo oživení.
- **Inventář, poloha, zkušenosti a úspěchy** patří každému hráči zvlášť a svět je uchovává pod jeho jménem (nebo účtem, na serveru, který účty vyžaduje).
- **Boj s ostatními hráči**: údery, šípy, šipky z kuše a vrhací sekery ostatní hráče zraní, pokud není vypnuté pravidlo světa *pvp* (ve výchozím nastavení je zapnuté).
- **Chat**: stiskni T, napiš zprávu a stiskni Enter. Přečte si ji každý hráč online; odpověď na příkaz dostane jen ten, kdo ho napsal.

Každý hráč si volí dohled od 1 do 64 chunků, v Nastavení > Obraz nebo klávesami O a P. Server může povolit méně, nejvýš svůj --max-render-distance, a karta Obraz to řekne.

## Discord

Na oficiální server Discord vede jedno kliknutí, odkaz *discord* dole v hlavním menu. Když máš Discord na počítači otevřený, tvůj profil tam ukazuje, že hraješ rustcraft, a jestli jsi v menu, hraješ sám, s více hráči nebo na oficiálním serveru. Skryješ to takhle: **Nastavení**, **Rozhraní**, „Stav na Discordu“.
