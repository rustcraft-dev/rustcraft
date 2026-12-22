# Herní režimy

Svět se vytváří s herním režimem, obtížností a typem světa. Všechno se vybírá v okně **Nový
svět** na obrazovce Jeden hráč (Ctrl + N). Herní režim a obtížnost jdou později změnit příkazem,
typ světa ne.

## Přežití a Tvořivý

Hlavní herní režimy jsou dva. Výchozí je Přežití.

|  | Přežití | Tvořivý |
|---|---|---|
| Poškození | Ubližují ti pády, tvorové, oheň, láva, utonutí i hlad | Nic ti neublíží |
| Hlad a vzduch | Jídla ubývá, pod vodou dochází vzduch | Nikdy |
| Zdraví | Vrací se, jen když máš jídla 18 nebo víc | Vrací se samo, 1 bod každé 4 s |
| Létání | Ne | Ano, zapíná a vypíná ho F nebo dvojitý skok; bloky tě zastaví jako při chůzi |
| Předměty | Vytěžené, vyrobené, nalezené | Bereš si je z prohlížeče předmětů vedle inventáře |
| Očarování a kovadlina | Stojí úrovně zkušeností | Zdarma |
| Luky a kuše | Každý výstřel stojí šíp nebo šipku | Nepotřebují střelivo |
| Efekty od tvorů | Jed, zpomalení a další platí | Nikdy; lektvary ale fungují |
| Smrt | Upustíš všechno, co neseš | Neupustíš nic |
| Úspěchy | Získávají se | Nezískávají se; počítá se jen odehraný čas |

V tvořivém režimu rozdává předměty katalog prohlížeče: kliknutí dá na kurzor celou hromádku, pravé
tlačítko jeden kus a Shift + klik celou hromádku do inventáře. Hromádka hozená zpátky na katalog
se zničí. Když za letu přepneš z tvořivého režimu na přežití, postaví tě to zpátky na nohy.

### Dobrodružství

Třetí režim, Dobrodružství, je Přežití, ve kterém bloky nerozbíjíš ani nepokládáš: žádné kbelíky,
oheň, orání ani sázení. Dveře, páky, tlačítka a židle fungují dál. V tomhle režimu jsou mapy
oficiální sítě.

### Divák

Čtvrtý režim, Divák, ti dovolí rozhlížet se neviděně: pořád létáš, i skrz bloky, nikdo tě nevidí
a ničeho se nedotkneš. Bloky nerozbíjíš, nepokládáš ani nepoužíváš, neudeříš a nikdo neudeří tebe,
nic nesbíráš a tvorové si tě nevšímají. **/spectator** ho zapne a další použití tě vrátí do
režimu, který jsi měl předtím.

### Přepínání režimu

Napiš do chatu (T) **/gamemode creative**, **/gamemode survival** nebo **/gamemode adventure** (případně **/gamemode spectator**). Změní se
jen tvůj vlastní režim. Ve světě pro jednoho hráče to jde vždy, na serveru potřebuješ práva
operátora. Viz [[guide:commands|Příkazy]].

Režim se ukládá s každým hráčem. Režim zvolený pro svět je ten, ve kterém začínají noví hráči.

## Obtížnost

Obtížnost patří světu a platí pro všechny v něm. Mění, jak tvrdě nepřátelští tvorové útočí a jestli
vůbec existují. Výchozí je Normální.

| Obtížnost | Co dělá |
|---|---|
| Mírumilovná | Žádní nepřátelští tvorové. Ti, kteří už ve světě jsou, zmizí. Matka žhavců se nikdy neprobudí. |
| Lehká | Úder za *d* ubere polovinu plus 1, zaokrouhleno dolů, a nikdy víc než *d*. |
| Normální | Údery uberou celé poškození. |
| Těžká | Údery uberou o polovinu víc, zaokrouhleno dolů. |

Co se stane z úderů některých nepřátel, v bodech zdraví (máš jich 20):

{{table game-modes.blows | Tvor | Lehká | Normální | Těžká}}

Nepřátelé taky bijí tím víc, čím hlouběji jsi: viz [[guide:depths|Hlubiny]]. Zbroj tyhle údery
zmírní (viz [[page:armour|Zbroj]]). Pády, oheň, utonutí ani hlad obtížnost nemění.

Změníš ji příkazem **/difficulty peaceful**, **easy**, **normal** nebo **hard**. Při mírumilovné
nepřátelé zmizí hned v dalším ticku.

## Typy světa

| Typ | Jak svět vypadá |
|---|---|
| Výchozí | Kontinenty, moře a všechny biomy v obvyklé velikosti. |
| Velké biomy | Biomy dvakrát větší a s nimi i kontinenty. |
| Souostroví | Ostrovy roztroušené po širém moři. |
| Jediný biom | Všude jeden biom. |

Každý biom najdeš na stránce [[page:biomes|biomy]].

Okno Nový svět nabízí Výchozí, Velké biomy a Souostroví. Svět s jediným biomem vytváří dedikovaný
server, když svůj svět zakládá:

**rustcraft-server --world-type single-biome --biome desert**

Biom se zadává svým klíčem, třeba **plains**, **jungle** nebo **ice_spikes**. Volby serveru
**--world-type**, **--game-mode** a **--difficulty** platí jen pro svět, který server vytváří:
existující svět si nechá svoje. Viz [[guide:multiplayer|Hra více hráčů]].

Do pole semínka v okně Nový svět patří číslo od 0 do 4294967295; když ho necháš prázdné, bude
semínko náhodné.

## Viz také

- [[guide:first-day|Tvůj první den]] v režimu Přežití
- [[guide:health|Zdraví a hlad]]
- [[guide:controls|Ovládání]]
