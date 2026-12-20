module: rustcraft:disasters
# Klęski żywiołowe

Świat mogą nawiedzić trzy klęski: tornado, erupcja wulkanu i tsunami. Naprawdę niszczą teren, a to, co po sobie zostawiają, zostaje: blizna wyrwanych drzew, nowa góra, plaża piasku daleko w głębi lądu. Na razie wzywa je tylko operator, komendą */disaster*.

## Wezwanie klęski

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: wzywa klęskę przed tobą. Tornado tworzy się około 140 bloków dalej, wulkan około 120.
- *[power]*: od 1 do 5, domyślnie 3. Siła tornada to jego stopień, od EF1 do EF5.
- *[distance]*: jak daleko przed tobą, w blokach.
- *[seconds]*: zaczyna od tylu sekund w głąb przebiegu, żeby od razu zobaczyć późniejszy moment.
- */disaster list*: co szaleje, jak daleko jest w przebiegu i jak daleko od ciebie.
- */disaster stop*: ucisza od razu wszystkie klęski. Lawa stygnie, morze wraca do swojego poziomu, a to, co zniszczone, zostaje zniszczone.

Naraz mogą szaleć najwyżej trzy. Pasek u góry ekranu podaje najbliższą. Świat bez modułu klęsk odrzuca komendę.

## Każda w pięciu aktach

Każda klęska przechodzi przez zapowiedź, narastanie, szczyt, słabnięcie i bliznę, czyli to, co zostaje po niej. Niebo nad nią ciemnieje, ziemia w pobliżu drży, a ty słyszysz, jak nadchodzi z daleka.

## Tornado

- Zapowiedź: chmury obniżają się i wirują nad miejscem, gdzie się utworzy.
- Dotyka ziemi i rusza z powrotem w stronę miejsca, z którego je wezwałeś, przechodząc obok ciebie.
- Wiatr wyrywa to, do czego dosięgnie, najpierw najsłabsze: liście, rośliny i szkło, potem drewno i ziemię. Przy EF4 i EF5 zdziera też kamień. Na swojej drodze zdziera trawę z ziemi.
- To, co wyrwie, krąży wokół leja i spada dalej jako sterty bloków.
- Wciąga graczy i stworzenia do swojego środka i wyrzuca je w górę. Trzymaj się z dala od jego drogi.

## Erupcja

- Zapowiedź: ziemia dudni, a szczeliny magmy żarzą się tam, gdzie wyrośnie wulkan.
- Wybuch otwiera krater i wyrzuca bloki, potem góra rośnie, z bazaltu i [[Cinder|żużlu]], z kraterem na szczycie.
- W szczycie wznosi się słup popiołu, w jego wnętrzu biją pioruny, wokół spadają bomby magmy, a po zboczach spływają rzeki lawy. Lawa, która dotrze do wody, zamienia się w obsydian.
- Po stożku pędzą lawiny piroklastyczne: palą liście, zwęglają kłody w [[CharredLog|zwęglone kłody]], podpalają to, co się pali, i parzą każdego, kogo dosięgną.
- [[VolcanicAsh|Popiół wulkaniczny]] opada na okolicę i na niej leży.
- W bliźnie lawa zastyga w bazalt. Nowa góra zostaje.

## Tsunami

- Potrzebuje otwartego morza: co najmniej 6 bloków głębokości na obszarze 32 bloków, w promieniu 300 bloków. Najpierw szuka przed tobą, potem dookoła. Bez otwartego morza jest odrzucane.
- Zapowiedź: morze się cofa. Dno leży odsłonięte, wraki i łodzie na piasku.
- Potem fala wychodzi na ląd. Wbiega w doliny, okrąża wzgórza i niszczy to, do czego dociera: im szybsza i głębsza woda, tym więcej niszczy. Drewno odpływa razem z nią.
- W fali pływasz i możesz utonąć, a prąd cię niesie.
- Cofająca się fala ściąga wodę z powrotem do morza. W bliźnie piasek pokrywa ziemię, którą zalała, a woda zostaje w zagłębieniach dość głębokich, żeby ją utrzymać.

## Czego oszczędzają

- Skały macierzystej i bloków, których nie niszczy żaden wybuch.
- Wszystkiego, kiedy zasada *blast_breaking* jest wyłączona: klęski niczego wtedy nie niszczą, choć wulkan nadal rośnie.
- Skrzynie i inne pojemniki, które zniszczą, wyrzucają to, co zawierały.
