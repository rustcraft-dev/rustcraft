module: rustcraft:portals
# Portalpistol

[[PortalGun|Portalpistolen]] öppnar två portaler, en blå och en orange: gå in i den ena så kommer du ut ur den andra, med farten i behåll, och du ser igenom dem. Attackknappen skjuter den blå portalen, användknappen den orangea.

{{recipe PortalGun}}

## Var en portal öppnas

En portal är 2 block bred och 3 hög, på en vägg, ett golv eller ett tak. Dess 6 väggceller måste vara fasta hela block (inte glas, löv eller portalsäker plåt), utan något fast i de 6 framför. En portal stängs om dess vägg ändras. Skjuter du en färg igen flyttas dess portal.

## Nära och långa skott

- **Nära**: ett block inom 128 block träffas direkt, där du siktar.
- **Långt**: bortom 128 block flyger skottet vidare, i 0,4 till 4 sekunder beroende på längden, till vad du än ser: ett berg vid horisonten, en planet på himlen, jorden sedd från en måne. Där det landar fäster en portal som inte får plats på den träffade sidan vid närmaste golv eller vägg inom 8 block. Blocket du siktar på markeras så långt som världen är laddad runt dig.
- Ett långt skott som inte öppnar någon portal säger varför ovanför snabbraden: det brann upp i solen, det fanns ingen plats, världen där var inte redo, platsen är skyddad, eller så hade pistolen ingen laddning.

## Laddningar

I överlevnad tar varje långt skott en av pistolens laddningar; nära skott är gratis, och i kreativt läge är alla skott det.

- Pistolen rymmer 8 laddningar, som visas av stapeln under den på dess plats och i dess beskrivning. En nygjord pistol har inga.
- För att ladda den skjuter du den in i ett [[Battery|batteri]] inom räckhåll för handen: pistolen kopplas in och tar så många laddningar som batteriets energi räcker till, 50 kJ per laddning, och öppnar ingen portal där. Ett fullt batteri fyller en tom pistol. Se [[guide:electricity|elektricitet]] för att fylla batterier.
- Laddningarna stannar i pistolen, vart den än tar vägen, och sparas med den.

## Mellan världar

En portal får stå i en annan värld än sin tvilling: på en planet och på jorden, på månen och på planeterna på dess himmel. Genom den ser du den världen som den är där, dess himmel, dess sol och dess natt, och du går rakt in i den, till dess tyngd och dess luft. Varelser och släppta föremål går också över; fordon stannar vid portalens vägg. Marken runt dina portaler förblir laddad medan du är borta.

## Bra att veta

- Ett långt skott från en spelare som inte är operatör öppnar ingen portal inom 16 block från en servers startpunkt.
- Ett spel där spelarna bara får bygga i sina zoner håller deras långa skott där också.
- Hur långt de långa skotten går är regeln *portal_gun_reach* i */gamerule* (0, standard, för ingen gräns; 128 för bara nära skott), bland [[guide:commands|kommandona]]. Det officiella nätverkets spel håller pistolen till nära skott om spelet inte säger något annat.
