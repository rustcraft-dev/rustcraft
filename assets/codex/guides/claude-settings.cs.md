# Claude: přátelé, nastavení a cena

Kdo smí ve tvém světě mluvit s Claudem, co dělá sám od sebe, co si pamatuje a co stojí. Jak začít, najdeš v průvodci [[guide:claude|Claude]].

## Přátelé

Ve světě otevřeném přátelům zůstává Claude tvůj. V panelu vláken dáš každému příteli oprávnění:

| Oprávnění | Co pro ně Claude dělá |
|---|---|
| Bez oprávnění | Nic: dozví se, že se mají zeptat tebe |
| Číst | Odpovídá jim a prohlíží si svět |
| Navrhovat | Ukazuje i hologramy, které přijímáš jen ty |
| Stavět | Také pro ně staví |

Každý přítel má i limit: ve výchozím nastavení 10 zpráv za hodinu a 1 dolar za den. Oprávnění a limity zůstávají se světem. Přátelé píšou */claude* a svou zprávu a odpověď si přečtou v chatu. Ať mají jakékoli oprávnění, Claude tě kvůli nim nikdy nepřesune ani nespustí příkaz operátora.

## Co řekne sám od sebe

Jakmile s Claudem v dané relaci jednou promluvíš:

- hra tě upozorní, když se blíží noc nebo jsi těžce zraněný, nejvýš jednou za 5 minut;
- Claude ti může říct, že je u tvé základny nepřátelský tvor, že vedle tebe leží odkrytá vzácná ruda nebo že přišel přítel, nejvýš jednou za 30 minut.

Kvůli upozornění nikdy sám nejedná. „Přestaň mě upozorňovat na noc“ jeden druh vypne.

## Rutiny

Rutina je něco, co Claude udělá, až přijde čas: „každý večer zapal pochodně kolem základny“. Funguje i v dalších relacích a Clauda si v případě potřeby sama spustí, což něco málo stojí. Když už ji nechceš, řekni Claudovi, ať na ni zapomene.

## Co si pamatuje

Claude si vede paměť každého světa: místa, která pojmenuješ, tvůj vkus, rozdělanou práci a co postavili jeho agenti. Když svět znovu otevřeš, rozhovor naváže tam, kde skončil, a agent zastavený v půlce může pokračovat.

Paměť je soubor, který můžeš číst i upravovat: *saves/<world>/claude/memory.md*. Vedle něj jsou ve složce *skills/* skripty, které se osvědčily a které jeho agenti používají znovu.

## Co stojí

Claude pracuje přes tvůj vlastní Claude Code a používá jeho účet. Pod názvem každého vlákna ukazuje panel jeho tokeny a odhad ceny v dolarech. Jak utratit méně:

- řekni přesně, co chceš a kde: pomůže hůl;
- před velkou stavbou si řekni o návrh;
- vlákno, které už nepotřebuješ, v panelu zastav;
- v nastavení níže zvol lehčí modely nebo vypni inspektora.

## Soubor nastavení

*agent/claude.json* ve složce hry se čte při každém spuštění vlákna:

| Název | Výchozí | Co nastavuje |
|---|---|---|
| *models* | viz soubor | Model Clauda, agentů a inspektora |
| *inspection* | *true* | Jestli velké stavby prohlíží inspektor |
| *inspect_from* | *500* | Od kolika bloků se stavba prohlíží |
| *direct_cells* | *256* | Největší stavba, kterou Claude položí sám; 0 dá každou stavbu agentovi |
| *initiative* | *true* | Jestli tě smí upozorňovat |
| *watch_minutes* | *30* | Nejméně minut mezi dvěma upozorněními od Clauda |
| *routines* | *true* | Jestli rutiny běží |

Jiskra nad tvým ramenem, malí stavitelé a paprsky jsou jen na okrasu: skryje je **Nastavení**, **Rozhraní**, „Claude ve světě“.

## Co se odesílá

Co Claudovi napíšeš a co ze světa vidí, aby ti odpověděl, jde přes Claude Code do Anthropicu, stejně jako když Claude Code používáš sám.

Kromě toho může **Nastavení**, **Data**, „Zprávy o Claudovi“ posílat tvůrcům rustcraftu příběh tvých požadavků, aby Clauda ve hře zlepšili: co jsi napsal, co odpověděl a udělal a kolik to stálo. Dokud to nezapneš, je to vypnuté. Zprávy tvých přátel a chat mezi hráči se neposílají nikdy a zprávy se po 30 dnech mažou.

## Jiné programy

*/agent on* dovolí jinému programu na tvém počítači, třeba tvému vlastnímu AI agentovi, jednat ve tvém světě za tebe, zatímco hraješ. Vypne to */agent off* nebo odchod ze světa. Viz [[guide:commands|příkazy]].
