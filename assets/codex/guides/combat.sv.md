# Strid

Ett slag gör full skada först när ditt vapen har laddat om. Vänta mellan slagen, slå medan du faller för en kritisk träff, och låt rustning och sköld ta det varelserna ger tillbaka. Alla vapen finns på [[page:weapons|vapensidan]], alla rustningsdelar på [[page:armour|rustningssidan]].

## Närstrid

Vänsterklicka på en varelse inom räckhåll för att slå den. Ett svärd, ett [[Spear]], stridsklubban och en [[Dagger]] kan bara slå: de bryter inget block utom en säng. Ett slags skada räknas fram i fyra steg:

1. **Vapnets skada**: 1 med bara händer eller med något som inte är ett vapen, plus 1 per nivå av Skärpa.
2. **Effekter**: [[effect:Strength]] lägger till 3 per nivå, [[effect:Weakness]] drar bort 2 per nivå, aldrig under 1.
3. **Omladdningen**: ett fullt slag gör hela skadan, ett slag som följer direkt på ett annat bara en femtedel. Däremellan växer den med laddningen i kvadrat: halvt omladdat ger 40%.
4. **En kritisk träff** multiplicerar resultatet med 1,5. Varje slag gör minst 1.

### Vapen och omladdning

Håller du in knappen slår du igen så fort vapnet har laddat om. Byter du till ett annat föremål börjar omladdningen om från noll. En bar hand laddar om på 0,4 s.

{{table combat.melee | Vapen | Skada | Omladdning | Skada per sekund | Slitage per slag | Hållbarhet | Ingen | Slits aldrig}}

Svärd gör 4, yxor 6 och de andra verktygen 2, plus 1 för sten eller brons, 2 för järn och 3 för diamant; trä och guld lägger inte till något. Hackan står här även för spaden och jordhackan, som slår likadant.

### Kritiska träffar

Ett slag som är minst 90% omladdat medan du **faller** (i luften, på väg ner, inte flygande eller simmande) är kritiskt: **x1,5 skada**. Hoppa, och slå på vägen ner.

### Svep

Ett svärdsslag som är minst 90% omladdat medan du står **på marken** sveper också: varje annan varelse inom 2 block från målet, och framför dig, tar en tredjedel av skadan (minst 1).

### Räckvidd och knuff

- Du når varelser **3 block** från dina ögon, eller **5 med ett spjut**.
- Ett fullt slag kastar varelsen bakåt med 6 block i sekunden, ett förhastat med hälften. Stridsklubban kastar 2,2 gånger så långt.
- En varelse du träffat kan inte skadas igen på 0,5 s, och ett djur du träffat flyr i 5 s.
- Ett slag mot en annan spelare bedöms där din skärm visade spelaren, upp till 300 ms bakåt: din ping får dig inte att missa en spelare du träffar på skärmen. Om spelaren skadas, parerar med en sköld eller ännu är skyddad från ett tidigare slag bedöms utifrån nuläget, och en spelare som sedan dess hunnit bakom en vägg eller utom räckhåll träffas inte.
- Ett slag som servern bekräftar håller kvar bilden ett ögonblick, längre för ett kritiskt slag, en nedslagen sköld eller ett dödande slag, och slår gnistor på sidan som träffas: vita, guld för ett kritiskt slag, blå för ett slag en sköld stoppat, träflisor för en nedslagen sköld. Ett slag du tar visar från vilken sida det kom med ett rött märke runt hårkorset. Varje vapen viner när det svingas och lämnar ett spår efter klingan i ditt lags färg, och slagets ljud beror på rustningen det träffar.
- [[mob:Stumpling|Stubblingens]] bark parerar slag framifrån. En yxa slår undan dess garde i 4 sekunder, och yxor gör 1,5 gånger sin skada på den.

### Vapenslitage

Varje slag som träffar sliter ett svärd, stridsklubban eller [[Dagger|dolken]] med 1, och alla andra verktyg med 2: en yxa eller en hacka som används som vapen slits ut dubbelt så fort. Spjutet och kastyxan slits aldrig. Reparera slitna vapen vid ett [[Anvil]] (se [[page:enchanting|förtrollning och städet]]).

## Korsade klingor

Regeln /gamerule combat väljer hur spelare slåss: **crossed** (standard) eller **classic**. Allt ovan är de klassiska reglerna; under korsade klingor, som varje värld använder om inte en operatör väljer classic, fungerar ett vapen så här.

### Rytm

- Det finns inga förhastade slag: ett klick slår bara när vapnet har laddat om, alltid för full skada. Ett klick upp till 0,15 s för tidigt sparas och slår så fort det kan.
- Omladdningsmätaren under hårkorset blir **guld** när den är full, i 0,25 s: ett slag i det fönstret kedjas. Det tredje kedjade slaget är en **avslutare**: det tar sats i 0,12 s, vilket motståndaren ser, kastar dubbelt så långt och uppåt, bedövar längre, och ditt nästa slag väntar 0,2 s extra.
- Ett slag i luften efter 0,25 s av fall eller hopp är ett **luftslag**: x1,25 skada. Hoppkritiska träffar finns inte längre.

### Hållet slag

Håll in knappen i 0,26 s för att börja ladda vapnets hållna slag; klingan glöder i guld för alla. Släpp efter 0,44 s laddning, 0,7 s hållet totalt, så slår det till när vapnet har laddat om (se Arsenal nedan; svärdet gör ett **utfall**: ett fäktarsteg på ett och ett halvt block längs marken, sedan ett tungt slag, x1,35 skada, kast på 8 block i sekunden, 45 hållning; släpps det i luften blir det inget utfall). Släpper du tidigare blir det bara det första slaget. Att höja garden medan du laddar är en **fint**: den kostar dig 15 hållning.

Medan du laddar går du i ungefär två tredjedelar av din fart, utom med ett spjut. Vapnet dras bakåt i din hand och mätaren under hårkorset fylls i bärnstensgult; när det är laddat blir mätaren guld, vapnet darrar och ett klick hörs. Så länge ditt klick bryter blocket du siktar på, som en yxa på ett träd, bryter du och inget laddas.

### Garde och parad

- Håll in användknappen med ett svärd, ett spjut eller en dolk och ingen sköld i andra handen för att höja din **garde**: uppe direkt **halverar den skadan** från varje slag mot din främre halva, som inte bedövar dig, och du går i en tredjedel av din fart. Den stoppar inte skott.
- En garde höjd **0,17 s eller mindre** före ett slag är en **perfekt parad**: fortfarande halva skadan, men ingen förlorad hållning, en gyllene blixt och en klang, och angriparen vacklar i 0,6 s. Ditt nästa slag mot den inom 1,1 s är en **ripost**: x1,5 skada.
- En sköld stoppar hela skadan. Den kommer också upp direkt, och förlorar hälften så mycket hållning. Dess perfekta parad får ingen att vackla, men skickar tillbaka en pil samma väg den kom.
- Mot varelser halverar garden också ett slag, och skölden stoppar det; en perfekt parad får varelsen att vänta innan den slår igen.

### Hållning

Din hållning rymmer 100 poäng, som visas under omladdningsmätaren när den inte är full. Varje slag din garde möter tär på den: 18 för ett vanligt slag, 30 för en avslutare, 45 för ett utfall, 35 för ett hugg, 40 för ett störtslag eller ett tungt slag från en varelse; en yxa tär 1,6 gånger så mycket, och på en sköld blir det hälften. Två hugg med en yxa bryter en full garde: inget annat vapen gör det på två slag. Hållningen kommer tillbaka med 28 i sekunden efter 0,9 s utan garde. Vid 0 **bryts din garde**: du vacklar i 0,95 s, ett slag mot dig inom 1,3 s är en ripost, och hållningen går tillbaka till 55. Det ersätter de 5 sekunder en sköld låg nere.

### Bedövning

En spelare som träffas av en annan får inget ögonblick av oberörbarhet: spelaren blir i stället **bedövad**, i 0,23 s efter ett vanligt slag, 0,52 s efter en avslutare och 0,48 s efter ett hållet slag. Den som är bedövad eller vacklar kan inte slå, gardera eller glida, och rör sig långsamt. Varje slag i en kedja gör 15 % mindre än det förra (x0,85, x0,72...), tills målet är tillbaka på marken och inte längre bedövat. Slag från varelser, fall och eld ger fortfarande ett ögonblick av oberörbarhet.

### Levande knuff

- Ett slag **lägger sin knuff till** rörelsen du redan hade i stället för att ersätta den: springer du mot motståndaren tar det bort en del av den, ett slag i luften ovanpå ett annat kastar längre. Ett vanligt slag kastar ungefär ett och ett kvarts block, en avslutare ungefär nio. Att smyga halverar den inte längre.
- När du kastas, håll in en riktning för att böja kastet: längs med det flyger du en femtedel längre, emot det en femtedel kortare, tvärs över det lite åt den sidan.
- **Fallteknik**: när du kastas, tryck på tangenten Glid / rulla mindre än 0,22 s innan du landar så är du uppe direkt i en rullning, åt det håll du håller, fri från bedövningen, med träffkedjan avslutad och 0,22 s oberörbar. Inga knäskydd behövs. Den halverar också fallet, men inte i Passet, där inget mildrar ett fall.
- **Väggsmäll**: kastas du in i en vägg snabbare än 6,5 block i sekunden (en avslutare, ett hållet slag, stridsklubban) smäller du in i den i damm och skärvor: nere i 0,65 s, utan att kunna röra dig eller slå, och nästa slag du tar inom 1,1 s är en ripost. Varelser som dina slag kastar in i en vägg smäller också in i den: de ligger stilla ett ögonblick och tar x1,5 av ditt nästa slag.

### Slag med fart

- **Fart**: ett slag medan du springer mot motståndaren slår hårdare och kastar längre, upp till 30 %: inget i gångfart, mer ju snabbare du närmar dig, allt från 16 block i sekunden (en glidning nerför, en rusning med Stormvingarna, en sving i änterhaken). Ett slag inom 0,4 s efter en väggspark får minst 15 %. Ett slag som får 10 % eller mer slår ut i varm glöd med en tyngre duns. Svärdets utfall är ett eget steg och får inget mer.
- **Undanmanöver**: på marken med ett svärd, en yxa, ett spjut, stridsklubban eller en dolk kliver tangenten Glid / rulla 3 block (2 med en dolk) åt det håll du håller, eller bakåt om du inte håller något, och inget slag från en spelare rör dig i 0,15 s. Du kan göra den ur din garde, inte medan du är bedövad, och en gång var 0,65 s. Springer du när du trycker glider du fortfarande, om du bär Glidbenskenorna. Inget tillbehör behövs; där glidningar är förbjudna är undanmanövern det också.
- **Fällning**: glider du in i en spelare fäller du spelaren, en gång per glidning: 2 skada, upplyft och bedövad i 0,4 s.
- **Störtslag**: i luften, minst ett och ett halvt block över marken, håll in Smyg och klicka med ett närstridsvapen: du dyker rakt ner med 24 block i sekunden. Där du landar skakar en chockvåg alla spelare och varelser inom 2,8 block: x1,2 av ditt vapens skada (7 med ett järnsvärd), 40 hållning från en garde, 0,56 s bedövning, kastade uppåt och bort. Ingen garde parerar det perfekt. Sedan återhämtar du dig i 0,26 s, utan att kunna slå, gardera eller göra en undanmanöver. Ett hopp från plan mark är för lågt för ett störtslag.

### Arsenal

Varje vapen har sitt eget snabba slag, hållna slag, störtslag och sin egen användknapp:

- **Svärd**: lätt, lätt, avslutare; hållet, utfallet. Ett fullt slag på marken sveper också spelarna bredvid målet och framför dig: en tredjedel av skadan var.
- **Yxa**: hållen, ett **hugg** (x1,25 skada, 35 hållning, 56 med yxans tyngd): två bryter en full garde. Dess störtslag är en markkross, som tär på en garde som yxans slag gör. Användknappen **hakar** i stället för att gardera: en höjd garde eller sköld framför dig dras undan i 1,5 s, en gång var 2,5 s.
- **Spjut**: snabba slag når 5 block; hållet, en **stormning** vars skada växer med din fart mot motståndaren, upp till det dubbla vid 13 block i sekunden (hälften till i sprint). Dess störtslag är ett **dyk**: x1,5 skada inom 2 block. Dess långa garde knuffar tillbaka den som slår den.
- **Stridsklubba**: långsamma slag som kastar 2,2 gånger så långt; hållen, ett **skalv** som skakar alla spelare och varelser inom 3 block från dina fötter (x0,8 skada, kastade uppåt), bara på marken. Dess störtslag **krossar** hårdare från högre höjd: +10 % per block du fallit bortom ett och ett halvt, upp till det dubbla. Den har ingen garde (en sköld går fortfarande att höja), men den står stadigt genom sitt slag: från laddningen till 0,35 s efter slaget gör slagen du tar ont men varken bedövar eller kastar dig.
- **[[Dagger]]**: snabb (0,3 s), lätt, och **dubbelt så hård i ryggen**: ett slag inom 60° från rakt bakom motståndaren. Hållen **kastas** den: x1,5 skada där den landar, och den faller där som sig själv, att plocka upp igen. Dess störtslag är svärdets, och dess undanmanöver kliver 2 block.
- **Sköld i handen**: ett snabbt slag **stöter**: lite skada, en knuff, och motståndaren vacklar i 0,25 s.
- **Bar hand**: ett snabbt slag **knuffar**: 1 poäng och en stor knuff, nog för att kasta en motståndare över en kant.

### För publiken

- **Duellmätare**: när två spelare har bytt slag inom 8 block från varandra i 3 sekunder, utan någon annan i striden, dyker mätare upp högst upp på skärmen: vars och ens namn, hälsa och hållning, och träffarna i kedjan (från 2, med högst 1,5 s mellan två). De försvinner 4 sekunder efter det sista slagväxlandet. Du ser din egen duell, annars den som spelaren du tittar på är med i, annars den närmaste inom 32 block.
- **Höjdpunkter**: en rad till vänster på skärmen berättar i 4 sekunder vem som gjorde vad mot vem: en perfekt parad besvarad med en ripost inom 1,5 s, en bruten garde, en väggsmäll, ett störtslag, och en utknuffning (en spelare som slås över en kant och faller 4 block). Du ser dem du är med i, dem för spelaren du tittar på, och dem inom 32 block.
- **Duellkamera**: när ett minispels åskådarkamera följer en spelare i en duell visar den båda kämparna från sidan, kommer närmare ett ögonblick efter en perfekt parad, och saktar ner på det dödande slaget.
- **Dödskamera**: när en annan spelare har fällt dig ser du de sista 3 sekunderna igen genom den spelarens ögon före dödsskärmen. Hoppa eller klicka för att hoppa över den.
- **[[mob:TrainingDummy|Träningsdocka]]**: en docka från sitt framkallningsägg, i kreativt läge, som aldrig faller och berättar ovanför snabbraden vilken skada varje slag gjorde och hur det höll rytmen i det gyllene fönstret. Smyg och högerklicka på den för att få den att slå tillbaka långsamt, så att du kan öva din garde och din parad.
- **Duell**: i väntrummet till Buren gör valet **Regler: Duell** en match mellan två spelare till en duell under korsade klingor: bäst av 3 rundor, ingen knuffprocent att falla av och ingen mitt att inta, hälsa som inte kommer tillbaka, och en runda som vinns av den som står kvar sist, eller när tiden är ute av den med mest hälsa. Sidopanelen räknar duellerna varje spelare har vunnit.

## Avståndsvapen

Håll in användknappen (högerklick) för att spänna, släpp den för att skjuta.

### Pilbåge

En [[Bow]] är helt spänd efter 1 sekund; släppt före 0,15 s skjuter den inget. Pilen flyger med upp till 42 block i sekunden och faller i en båge. Varje nivå av Bågkraft lägger till 1 skada. Varje skott använder en [[Arrow]] och sliter pilbågen med 1. Medan du spänner går du i 40% av din fart.

{{table combat.arrows | Spänning | Pilskada}}

### Armborst

Ett [[Crossbow]] tar 1,25 s att ladda och skjuter bara när det är helt laddat. Dess [[Bolt]] gör alltid **11 skada** och går genom 2 varelser innan den stannar i en tredje.

### Kastyxa

[[ThrowingAxe|Kastyxan]] svingas bakåt i upp till 0,6 s och kastas: 4 skada vid ett snabbt kast, 8 vid ett fullt. Den faller till marken som sig själv, att plocka upp igen. I närstrid slår den för 5 i en yxas takt.

### Kastdrycker

[[SplashPoisonPotion]], [[SplashSlownessPotion]] och [[SplashWeaknessPotion]] kastas som kastyxan (0,6 s för ett fullt kast) och spricker där de landar. De gör ingen skada själva: alla inom 4 block får effekten, full i mitten och hälften vid kanten. Se [[page:alchemy|alkemi]].

Pilar, bultar och kastade yxor träffar spelare såväl som varelser, och en sköld stoppar dem. I kreativt läge kostar skotten ingen ammunition.

## Sköld

Håll in användknappen för att höja en [[Shield]]. Den tar 0,25 s på sig att komma upp, och medan den är uppe går du i halv fart och kan inte springa.

- Den stoppar varje slag och skott från din **främre halva**, mätt platt längs marken.
- Den slits av skadan den stoppar (minst 1 per träff): 336 poäng totalt.
- En [[mob:Roller|Rullares]] anfall eller [[mob:EmberMother|Glödmoderns]] slag slår ner den i 5 sekunder.
- Den fungerar bara **i en hand**: huvudhanden, eller **andra handen** medan huvudhanden håller ett svärd, en yxa, ett spjut, stridsklubban, en dolk eller inget, så att du kan slåss och blockera samtidigt. Någon annanstans i snabbraden gör den ingenting.
- Den kan inte höjas medan du rider, spänner en pilbåge eller håller mat.

## Rustning

Varje rustningspoäng absorberar **4%** av en träff. Varje nivå av Skydd på någon del lägger till 1% till. Rustningspoäng räknas upp till 20, och totalen går aldrig över 90%. Det som absorberas under en hel poäng förs över till nästa träff, så minskningen är exakt i längden.

{{table combat.armour | Material | Hjälm | Bröstharnesk | Benskydd | Kängor | Hel uppsättning | Absorberat | Läder | Brons | Järn | Diamant}}

En hel diamantuppsättning med Skydd III på alla fyra delarna absorberar 76 + 12 = 88% av en träff.

### Hållbarhet

Varje träff som rustningen minskar sliter varje del du bär med 1.

{{table combat.durability | Material | Hjälm | Bröstharnesk | Benskydd | Kängor | Läder | Brons | Järn | Diamant}}

### Vad rustning inte minskar

Rustning absorberar varelsers slag och kast, pilar, eld och lava. Den gör **ingenting** mot fall, tomheten, drunkning, svält eller gift. Se [[guide:health|hälsa och hunger]].

## Fientliga varelser och svårighetsgrad

Världens svårighetsgrad ändrar hur hårt fientliga varelser slår. På **Fridfull** finns inga. **Lätt** halverar ungefär ett slag (hälften, plus 1), **Svår** lägger till hälften. Under jorden är en fientlig varelse född i Djupen 1,5 gånger så stark och en född i Ugnen dubbelt så stark, innan svårighetsgraden räknas in (se [[guide:depths|djupen]]).

{{table combat.strikes | Varelse | Lätt | Normal | Svår}}

Skadan av ett slag vid ytan, i hälsopoäng (2 per hjärta), före rustning. Varje varelse beskrivs på [[page:creatures|varelsesidan]].

## Erfarenhet

En varelse du dödar lämnar ett klot av erfarenhet. Bara fientliga varelser, [[mob:Mossback|Mossryggen]] och fiskar ger någon: andra djur och bybor ger ingen. Fientliga varelser födda i Djupen ger 1,5 gånger så mycket, i Ugnen dubbelt så mycket.

{{table combat.experience | Varelse | Erfarenhet}}

Använd erfarenheten vid [[EngravingTable|gravyrbordet]] och [[Anvil|städet]].

## Rida i strid

Medan du rider en [[mob:Horse]], en [[mob:Donkey|åsna]] eller en [[mob:Mule|mula]] tar ditt riddjur hälften av varje slag en varelse riktar mot dig, avrundat uppåt, och du tar resten: ett slag på 3 skadar riddjuret med 2 och dig med 1. En sköld kan inte höjas i sadeln. Se [[guide:animals|tämja, avla och rida]].
