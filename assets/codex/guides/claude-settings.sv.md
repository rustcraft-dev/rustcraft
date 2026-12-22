# Claude: vänner, inställningar och kostnad

Vem som får prata med Claude i din värld, vad Claude gör på eget initiativ, vad som sparas i minnet, och vad det kostar. Se [[guide:claude|Claude]] för att komma igång.

## Vänner

I en värld öppen för vänner förblir Claude din. I lådan med trådarna ger du varje vän en rättighet:

| Rättighet | Vad Claude gör för dem |
|---|---|
| Ingen rättighet | Ingenting: de får veta att de ska fråga dig |
| Läsa | Svarar dem, och tittar på världen |
| Föreslå | Visar också hologram, som bara du godtar |
| Bygga | Bygger också åt dem |

Varje vän har också en kvot: 10 meddelanden i timmen och 1 dollar om dagen som standard. Rättigheter och kvoter följer världen. Vänner skriver */claude* och sitt meddelande, och läser svaret i chatten. Oavsett deras rättighet flyttar Claude aldrig dig och kör aldrig ett operatörskommando åt dem.

## Vad Claude säger på eget initiativ

När du väl har pratat med Claude under en session:

- varnar spelet dig när natten snart faller eller du är svårt skadad, högst en gång var 5:e minut;
- kan Claude berätta att en fientlig varelse är nära din bas, att en sällsynt malm ligger bar bredvid dig, eller att en vän kom in, högst en gång var 30:e minut.

Claude agerar aldrig på en varning. ”Sluta varna mig för natten” stänger av en sort.

## Rutiner

En rutin är något Claude gör när tiden är inne: ”tänd facklorna runt basen varje kväll”. Den fungerar i senare sessioner också, och startar Claude av sig själv vid behov, vilket kostar lite. Be Claude glömma den när du inte längre vill ha den.

## Vad Claude minns

Claude har ett minne av varje värld: platserna du namnger, din smak, arbetet som pågår och det agenterna byggt. Samtalet fortsätter där det slutade när världen öppnas igen, och en agent som stoppats halvvägs kan fortsätta.

Minnet är en fil du kan läsa och redigera: *saves/<world>/claude/memory.md*. Bredvid den innehåller *skills/* skripten som fungerat bra, som agenterna använder igen.

## Vad det kostar

Claude arbetar genom ditt eget Claude Code, och använder dess konto. Under varje tråds titel visar lådan dess token och en uppskattning av kostnaden i dollar. För att spendera mindre:

- säg exakt vad du vill ha, och var: staven hjälper;
- be om ett förslag före ett stort bygge;
- stoppa en tråd du inte längre behöver, från lådan;
- välj lättare modeller, eller stäng av granskaren, i inställningarna nedan.

## Inställningsfilen

*agent/claude.json*, i spelmappen, läses varje gång en tråd startar:

| Namn | Standard | Vad den ställer in |
|---|---|---|
| *models* | se filen | Modellen för Claude, för agenterna och för granskaren |
| *inspection* | *true* | Om en granskare ser över de stora byggena |
| *inspect_from* | *500* | Minsta antal block i ett bygge som granskas |
| *direct_cells* | *256* | Det största bygget Claude lägger själv; 0 ger varje bygge till en agent |
| *initiative* | *true* | Om Claude får varna dig |
| *watch_minutes* | *30* | Minsta antal minuter mellan två varningar från Claude |
| *routines* | *true* | Om rutinerna körs |

Gnistan över din axel, de små byggarna och ljusstrålarna är bara för syns skull: **Inställningar**, **Gränssnitt**, ”Claude i världen” döljer dem.

## Vad som skickas

Det du skriver till Claude, och det Claude ser av världen för att svara dig, går till Anthropic genom Claude Code, precis som när du använder Claude Code själv.

Utöver det kan **Inställningar**, **Data**, ”Claude-rapporter” skicka historien om dina förfrågningar till skaparna av rustcraft, för att förbättra Claude i spelet: vad du skrev, vad Claude svarade och gjorde, och vad det kostade. Det är av tills du slår på det. Dina vänners meddelanden och chatten mellan spelare skickas aldrig, och rapporterna raderas efter 30 dagar.

## Andra program

*/agent on* låter ett annat program på din dator, till exempel en egen AI-agent, agera i din värld som du medan du spelar. */agent off*, eller att lämna världen, stänger av det. Se [[guide:commands|kommandon]].
