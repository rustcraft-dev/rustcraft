module: rustcraft:villages
# Vesničané a obchod

V každé vesnici žijí vesničané osmi povolání: farmáři, kováři, kartografové, rybáři,
pastýři, knihovníci, léčitelé a kameníci. Za [[Coin|mince]] kupují to, čeho máš hodně,
a prodávají jídlo, nástroje, zbroj, vlnu, knihy, lektvary, kámen i cestu k nejbližší kobce.

## Jak se obchoduje

- Použij vesničana (pravým tlačítkem) a otevřeš jeho nabídky.
- Obchod ti vezme z inventáře cenu a dá ti zboží. Když nemáš na zaplacení,
  neproběhne.
- Okno obchodu se zavře, když odejdeš dál než **5 bloků**.
- Za první obchod získáš úspěch [[page:achievements|Férová cena]].

### Mince

Mince jsou jediné peníze a nedají se vyrobit. Vydělej je prodejem vesničanům, nebo je
najdi: v truhlách vraků jsou v polovině případů 2 až 9, v truhlách zakopaných pokladů 8 až 24
a poklad při rybaření může být 4 mince. Viz [[guide:structures|stavby]] a [[guide:fishing|rybaření]].

### Zásoba a její doplnění

Každá nabídka má zásobu: kolikrát ji vesničan za den zopakuje. Když se vyčerpá, nabídka
čeká. Všichni vesničané doplní všechny nabídky **při východu slunce**. Zásoba se počítá
pro každého vesničana zvlášť, takže dva kováři prodají dvakrát tolik mečů.

### Úrovně

Vesničan získává zkušenosti každým obchodem, víc za nabídky vyšších úrovní, a stoupá
od **Nováčka** přes Učně, Tovaryše a Experta až na **Mistra**. Každá úroveň odemkne své
nabídky: okno obchodu ukazuje úroveň vesničana, jeho zkušenosti a nabídky, které jsou ještě
zamčené. Nabídky níže jsou seřazené podle úrovní.

## Nabídky

{{table trading.offers | Dáš | Dostaneš | Za den | Cesta k nejbližší kobce}}

### Cesta ke kobce

Poslední nabídka kartografa není předmět: napíše ti do chatu, kde je nejbližší kobka
jakéhokoli druhu (ruina, krypta nebo svatyně), hledaná do 2048 bloků. Odpověď uvádí
druh, vzdálenost, jeden z osmi směrů kompasu a u krypt a svatyní i to, o kolik bloků
výš nebo níž je. Například: *„Nejbližší kobka: krypta, 100 bloků na sever, 40 bloků
hluboko“*.

Ve světě bez kobek je odpověď *„V tomto světě není známá žádná kobka“*. Víc o kobkách
najdeš v průvodci [[guide:structures|stavby]].

## Vesničané

- Ve dne se vesničan prochází kolem domova a mezi procházkami odpočívá. **V noci jde domů
  a zůstane tam.** Prochází dveřmi a při obchodu stojí na místě.
- Vesničanovi nemůže nic ublížit: údery, šípy ani vrhací lektvary mu nic neudělají. Nepřátelé
  si vesničanů nevšímají a loví jen hráče.

### Povolání a pracoviště

Každý malý i velký dům ve vesnici dostane jednoho vesničana, který se v něm narodí, i s jeho
pracovištěm. Povolání se střídají v pořadí, v jakém se domy staví. Každé má své pracoviště:
farmář kompostér, kovář kovářský ponk, kartograf mapový stůl, rybář udírnu na ryby,
pastýř tkalcovský stav, knihovník čtecí pult, léčitel stůl na léky a kameník pilu na
kámen. Ostatní stavby, třeba kovárna, sýpka nebo pole, vesničana nemají.

### Vesnice, která roste

Ve dne mají dva vesničané blízko sebe dítě, když u některé postele jejich vesnice žádný
vesničan nebydlí, každý nejvýš jednou za dva dny. Dítě se narodí už dospělé, vedle volné
postele, a převezme povolání pracoviště, kterému ve vesnici chybí vesničan, jinak povolání
jednoho z rodičů. Stav ve vesnici postele a pracoviště a poroste.

## Tabule zakázek

U studny každé vesnice stojí tabule zakázek. Použij ji (pravým tlačítkem): přečteš si tři
zakázky, které dnes nabízí, odevzdáš ty, které jsi splnil, a uvidíš svou pověst. Zakázku
přijmeš u tabule příkazem **/orders take <number>**; **/orders** vypíše tvoje a **/orders drop <number>** jednu
vrátí. Můžeš mít nejvýš tři.

- **Doručit**: přines zboží k tabuli, ta si ho vezme.
- **Porazit**: po přijetí zakázky poraz tvory určitého druhu.
- **Prozkoumat**: dojdi na určité místo a vrať se. Chat ti řekne, že jsi tam.

Za zakázku dostaneš mince a **pověst**. S pověstí 15 a pak 40 vyvěšují tabule větší
a lépe placené zakázky.
