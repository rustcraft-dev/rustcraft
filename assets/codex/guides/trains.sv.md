# Tåg

En egen järnväg, på spår som svänger: lägg linjen, ställ ett lok och dess vagnar på den, tänd elden och kör. Alla ombord går omkring, sitter, sover och lagar mat medan landskapet far förbi. Tåg har inget att göra med [[Rail|räls]] och gruvvagnar, som fungerar precis som förut.

## På fem minuter

- Gör en [[TrackLayer|spårläggare]] och ha [[Rail|räls]] i fickorna.
- Med spårläggaren i handen högerklickar du på marken där linjen börjar, går vidare, högerklickar dit den ska gå, och så om igen.
- Ställ ett [[LocomotiveCrate|lok]] på spåret, vänt åt det håll det ska köra, sedan en [[CoachCrate|passagerarvagn]] tätt bakom. De kopplas ihop av sig själva.
- Högerklicka på [[SteamBoiler|ångpannan]] med kol i handen, några gånger.
- Högerklicka på [[VehicleHelm|styrplatsen]] i hytten för att sätta dig, och tryck framåt.

## Lägga spåret

{{recipe TrackLayer}}

- **Högerklick** sätter starten. Varje högerklick efter det lägger spåret vidare till där du siktar, i en enda båge som lämnar spåret före utan att det blir en vinkel. Du ser den innan du lägger den: grön när den går att lägga, röd när den inte gör det, och raden ovanför snabbraden säger varför.
- **Vänsterklick** tar bort starten. Högerklicka nära änden av ett spår för att fortsätta därifrån. Sikta på änden av ett annat spår för att ansluta till det: så sluter du en slinga.
- **Smyg och högerklicka** tar upp sektionen du siktar på, och ger tillbaka dess räls. Ett spår under ett tåg ligger kvar.
- En räls lägger två block spår. I kreativt läge kostar det ingenting.
- En sektion stiger högst 4 %, alltså 4 block på 100, och en kurva har minst 24 blocks radie. Sikta längre bort för en vidare kurva.
- Marken görs i ordning under spåret av sig själv: genomskuren vid en kulle, utfylld över en sänka, buren på en bro med pelare över en dal eller vatten. Det kostar ingenting, och inget block kommer ut av det. Kistor och andra block som rymmer något lämnas där de är: ta bort dem själv, för ett tåg stannar framför dem.

## Vagnarna

- [[LocomotiveCrate]]: en ångpanna, och en hytt med sin styrplats.
- [[CoachCrate]]: säten längs en korridor.
- [[SleepingCarCrate]]: sängar och en ugn.
- [[FreightCarCrate]]: kistor.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Ställ en vagn på ett spår där hela får plats. Två vagnar som möts långsamt kopplas ihop, och du går från den ena till nästa genom dörrarna i ändarna. Högerklicka på ett [[Coupler|vagnskoppel]] med tom hand för att släppa vagnarna bakom det.

En vagn är gjord av vanliga block: bryt dem, placera andra, måla om allt. Kistor, tunnor, ugnar och sängar fungerar ombord, medan tåget kör. Du sover natten igenom i en säng ombord, men du kommer inte tillbaka till den efter att ha dött: då är den långt borta.

### Bygga din egen

- Ställ en [[Bogie|boggi]] på ett spår: det är redan en vagn, ett block lång. Bygg på den och runt den.
- Ställ en andra boggi i linje med den första, några block längre bort: nu tar vagnen kurvorna på båda, som en lång vagn gör.
- Ett [[Coupler|vagnskoppel]] i varje ände, i linje med boggierna, låter den kopplas till ett tåg.
- Med en [[SteamBoiler|ångpanna]] och en [[VehicleHelm|styrplats]] är den ett lok.
- Håll den högst fem block bred, annars skrapar den mot tunnlarna.

## Köra

- **Framåt, bakåt**: ett hack mer på gasen, eller mindre: fyra framåt, två back.
- **Vänster, höger**: vilken väg du tar vid nästa växel.
- **Hoppa**: bromsar så länge du håller in den.
- **Smyg**: visslan.
- **Lämna rodret** (F): lämnar platsen.

Varje hack är en fart, 6 block i sekunden mer än det förra. Gasen stannar där du lämnar den: ställ in den, res dig och ta en promenad genom tåget. Det bromsar av sig självt före spårets slut, före ett block på det och före andra vagnar. Med ingen vid spakarna saktar det in för kurvorna också.

- **Elden**: pannan eldar allt som en ugn eldar. Trycket behöver ungefär tjugo sekunder för att stiga, och faller när elden slocknar. Ju hårdare du drar, desto fortare går bränslet åt.
- **Lasten**: en ångpanna delar sin kraft mellan alla vagnarna. Med ett långt tåg, eller i en backe, sätter du dit två.
- **Kurvorna**: ju snävare kurva, desto långsammare tas den: 24 block i sekunden vid en radie på 48, 17 vid en radie på 24. Raden ovanför snabbraden varnar dig. En fjärdedel snabbare än så, med någon vid spakarna, och tåget lämnar rälsen.

## Av rälsen

Ett tåg som spårar ur fortsätter över landet så gott det kan, och slår sönder det det möter. Dess vagnar finns kvar: högerklicka på var och en med spårläggaren, nära ett spår, för att sätta tillbaka den. Regeln *derailing* stänger av olyckorna: */gamerule derailing false*.

## Kommandon

För operatörerna: */track lay 100 left 60 90* lägger hundra block rakt fram, sedan en kvarts cirkel med radie 60 åt vänster; */track lift* tar upp närmaste sektion; */train spawn locomotive* ställer en färdig vagn på närmaste spår, och */train remove* tar bort närmaste vagn.
