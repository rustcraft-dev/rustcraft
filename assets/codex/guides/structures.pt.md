# Estruturas

O mundo abriga vilas na superfície, três tipos de masmorra da superfície até a lava, três grandes estruturas raras, naufrágios no fundo do mar com tesouros enterrados perto deles e o covil da Mãe das Brasas. Seus baús são preenchidos quando o mundo é gerado.

## Como funciona o saque

Cada baú e barril tem 27 espaços. Cada linha da sua tabela é sorteada separadamente: primeiro a chance, depois uma quantidade entre os dois números. Um baú pode conter várias linhas ou nenhuma. O que um contêiner guarda é definido pela semente do mundo e pela sua posição.

## Vilas

Existe no máximo uma vila em cada área de 512 x 512 blocos, com chance de 4 em 5. Uma vila precisa de terreno seco e razoavelmente plano abaixo da altura 76, bem dentro de um bioma que tenha um estilo de vila, longe de árvores gigantes da selva. Ela se estende por no máximo 64 blocos a partir do centro.

### Estilos

{{table structures.styles | Estilo | Biomas | Construída com | Planícies | Paredes de tábuas de carvalho, postes de tronco de carvalho, telhados de palha; ruas de cascalho | Savana | Paredes de taipa, postes e pisos de acácia, telhados de palha; ruas de cascalho | Deserto | Paredes de taipa, pisos de pedra talhada, postes e telhados de tijolo; ruas de areia | Nevado | Tábuas e troncos de abeto, telhados de abeto; ruas de cascalho}}

Selvas, montanhas, picos de gelo, mares e rios não têm vilas.

### Construções

Um poço fica em uma praça no centro. Ruas partem de 2 a 4 lados dela, ramificando-se até 5 vezes, com um lampião a cada 9 blocos. Até 14 construções as ladeiam:

| Construção | Frequência | Máximo por vila |
|---|---:|---:|
| Casa pequena | 40 | qualquer |
| Plantação (solo arado com centeio) | 15 | 4 |
| Casa grande | 14 | qualquer |
| Celeiro | 10 | 2 |
| Curral | 9 | 2 |
| Forja | 7 | 1 |

"Frequência" é o peso com que cada construção é sorteada, de um total de 95.

### Currais

Cada curral abriga de 2 a 4 animais, escolhidos entre os do estilo da vila:

- Planícies: [[mob:Sheep]], [[mob:Pig]], [[mob:Chicken]], [[mob:Cow]]
- Savana: [[mob:Cow]], [[mob:Goat]], [[mob:Chicken]]
- Deserto: [[mob:Goat]], [[mob:Chicken]]
- Nevado: [[mob:Sheep]], [[mob:Rabbit]]

### Aldeões

Cada casa, pequena ou grande, tem um aldeão. Suas profissões seguem a ordem em que as casas foram construídas: [[mob:Farmer]], [[mob:Smith]], [[mob:Cartographer]], [[mob:Fisher]], [[mob:Shepherd]], [[mob:Librarian]], [[mob:Healer]], [[mob:Mason]], e então se repetem, cada casa com a estação de trabalho do seu aldeão. Um quadro de pedidos fica junto ao poço. Eles passeiam perto de casa durante o dia e entram à noite. Nada pode feri-los e criaturas hostis os ignoram. O cartógrafo vende direções para a masmorra mais próxima. Veja [[guide:trading|comércio]].

### Saque de vila: forja

{{table structures.forge | Item | Chance | Quantidade}}

### Saque de vila: celeiro

{{table structures.granary | Item | Chance | Quantidade}}

### Saque de vila: casas e outras construções

{{table structures.house | Item | Chance | Quantidade}}

## Masmorras

Cada área de 256 x 256 blocos pode abrigar uma masmorra de cada tipo. O saque melhora quanto mais fundo elas ficam. Mundos salvos antes da existência das masmorras não têm nenhuma.

| Masmorra | Chance por área | Onde | Contêineres | Guardas |
|---|---:|---|---|---|
| Ruína | 50 % | Em terreno plano e seco, abaixo das montanhas, longe de vilas | 3 baús, 3 barris | 4 [[mob:Bramble]], 3 [[mob:Gnawer]] |
| Cripta | 75 % | Em uma parede de caverna, y 4 a 50 (y 20 a 50 em um mundo antigo) | 2 baús, 1 barril | 6 [[mob:Gnawer]] |
| Santuário | 60 % | Em uma caverna perto da lava, y -55 a -47 (y 9 a 17 em um mundo antigo) | 3 baús | 4 [[mob:Roller]], 2 [[mob:Cinderling]] |

- **Ruína**: um salão sem teto com paredes quebradas. Uma [[Ladder]] desce até um porão.
- **Cripta**: uma nave entre duas fileiras de tumbas, com uma câmara atrás.
- **Santuário**: um salão de pilares de [[Obsidian]] entre dois canais de lava, com um altar no fundo. Também contém um [[GoldBlock]] e dois [[BronzeBlock]]. Fica na [[guide:depths|camada da Fornalha]], então seus guardas são duas vezes mais fortes.

A área que abriga o covil da Mãe das Brasas não tem cripta nem santuário.

### Guardas

Cada guarda tem seu próprio ponto na planta da masmorra. Uma masmorra desperta enquanto um jogador está a menos de 36 blocos dela. A cada 2 segundos ela tem 1 em 4 de chance de enviar um guarda para um dos seus pontos, mais nas camadas mais profundas (multiplicado pela força da camada).

- Guardas não precisam de escuridão, diferente de outras criaturas hostis.
- Um guarda nunca surge a menos de 8 blocos de um jogador, nem onde um jogador possa ver o ponto.
- Uma masmorra comporta no máximo 5 criaturas hostis ao mesmo tempo (menos se tiver menos pontos), multiplicado pela força da camada.
- Nada surge no Pacífico.

**Para impedir os guardas**, coloque uma [[Torch]], uma [[Lantern]] ou uma [[Campfire]] acesa a até 3 blocos de cada ponto, ou preencha o ponto com qualquer bloco.

### Guardiões

Além dos seus guardas, cada masmorra abriga seu próprio guardião no salão principal: uma luta entre as criaturas hostis comuns e a Mãe das Brasas. Ele surge quando um jogador se aproxima a menos de 36 blocos, e sua vida aparece em uma barra no topo da tela durante o combate.

| Masmorra | Guardião | Vida | Seu poder | O que deixa |
|---|---|---:|---|---|
| Ruína | [[mob:Thornwarden]] | 90 | Seus espinhos causam lentidão forte e envenenam quem estiver a até 6 blocos, a cada 7 segundos | [[Thornblade]] |
| Cripta | [[mob:HollowKing]] | 70 | Sai das sombras atrás de um jogador que não consegue alcançar, a cada 6 segundos; seu toque enfraquece | [[GravediggerMattock]] |
| Santuário | [[mob:ObsidianSentinel]] | 120 | O chão entra em erupção ao seu redor, arremessando e queimando quem estiver a até 5 blocos, a cada 8 segundos; lança brasas à distância | [[EmberCharm]] |

- Um guardião nunca se afasta mais de 20 blocos de onde surgiu: corra além disso e ele volta e se cura.
- Derrotado, ele deixa seu item, que não é encontrado em nenhum outro lugar, e nunca mais volta àquela masmorra, mesmo após recarregar o mundo. Cada masmorra tem seu próprio guardião.
- Deixado sozinho, longe de qualquer jogador, ele desaparece e volta com a vida cheia.
- Nada surge no Pacífico.

### Saque da ruína

{{table structures.ruin | Item | Chance | Quantidade}}

### Saque da cripta

{{table structures.crypt | Item | Chance | Quantidade}}

### Saque do santuário

{{table structures.sanctuary | Item | Chance | Quantidade}}

## Grandes estruturas

Mais raras e muito maiores que as masmorras, as grandes estruturas valem uma expedição: cerca de uma área de 256 x 256 blocos em cada 30 a 50 abriga uma de cada tipo, onde houver terreno adequado. Uma área que contém uma delas não tem outra masmorra. Cada uma tem seus guardas, um guardião próprio, baús e uma câmara cercada por [[Wardstone]], que nada quebra, atrás de uma [[VaultDoor]] que nenhuma mão abre: apenas o sinal do seu enigma a destranca. Uma alavanca dentro de cada câmara abre a porta por dentro. Um mundo salvo antes delas só as terá nas áreas que ainda não haviam sido geradas.

| Estrutura | Onde | Guardas | Guardião |
|---|---|---|---|
| Templo soterrado | No deserto, metade sob a areia | [[mob:Dunelurker]] | [[mob:Dunecaller]] |
| Fortaleza caída | Nas montanhas, com três andares | [[mob:Gnawer]], [[mob:Roller]], [[mob:Bramble]] | [[mob:IronCastellan]] |
| Cidade submersa | No fundo do mar, com pelo menos 15 blocos de profundidade | [[mob:Drowner]] | [[mob:Tidecaller]] |

- **Templo soterrado**: quatro obeliscos coroados de ouro erguem-se em um terraço; uma escada desce por um poço até um corredor de armadilhas. Suas placas de pressão acionam ejetores nas paredes que disparam flechas nas suas pernas (ande pelo meio), e um fosso com cactos no fundo o atravessa. Depois vem o grande salão, e na parede do fundo fica a porta da câmara entre quatro alavancas, cada uma sobre um ejetor e sob um glifo. Apenas uma alavanca abre a porta: o templo honra o sol, assim como seus obeliscos e o mosaico do salão. As outras disparam flechas.
- **Fortaleza caída**: uma muralha em ruínas com quatro torres e um portão ao redor de um pátio, e uma torre de menagem: o salão da guarda, o quartel acima dele e o salão do guardião no topo, com uma escada de mão no canto. A câmara projeta-se da parte de trás desse salão. Sua porta abre enquanto algo pesa sobre a placa no nicho ao lado, baixo demais para alguém entrar: jogue um item lá dentro.
- **Cidade submersa**: casas alagadas ao redor de uma praça, uma avenida de colunas quebradas e uma cúpula de vidro que mantém o ar. A entrada é uma passagem alagada sob o pódio, pela frente, que sobe como uma piscina no meio do piso. Na cúpula, a porta da câmara fica entre quatro alavancas sob quatro cores; a correta é a cor da estrela da praça. As outras despejam água.

| Guardião | Vida | Seu poder | O que deixa |
|---|---:|---|---|
| [[mob:Dunecaller]] | 100 | Enquanto luta, um [[mob:Dunelurker]] surge do chão ao seu lado a cada 10 segundos, enquanto houver menos de 3 por perto; seus golpes causam lentidão | [[Sunreaver]] |
| [[mob:IronCastellan]] | 140 | Seu escudo apara os golpes vindos de frente; a cada 5 segundos ele golpeia com o escudo, empurrando e enfraquecendo fortemente quem estiver a até 3,5 blocos | [[CastellanSignet]] |
| [[mob:Tidecaller]] | 110 | A cada 7 segundos sua ressaca puxa para perto quem ele vê a até 12 blocos e causa lentidão | [[TidePearl]] |

### Saque do templo soterrado

{{table structures.temple | Item | Chance | Quantidade}}

### Saque da fortaleza caída

{{table structures.fortress | Item | Chance | Quantidade}}

### Saque da cidade submersa

{{table structures.sunken_city | Item | Chance | Quantidade}}

### Saque das câmaras

Os baús das câmaras, os mais ricos do mundo: pergaminhos dos encantamentos raros, diamantes e, às vezes, uma [[MotherEmber]].

{{table structures.vault | Item | Chance | Quantidade}}

## Naufrágios e tesouro enterrado

Cada área de 320 x 320 blocos tem 70 % de chance de conter um naufrágio, em um fundo do mar com 9 a 40 blocos de profundidade. Seu baú, sob o convés da popa, sempre guarda um [[TreasureMap]] além do saque.

O mapa leva a um baú enterrado 2 blocos abaixo do solo, a uma distância de 24 a 72 blocos do naufrágio, em uma praia ou em água rasa quando houver uma por perto. Enquanto você carrega o mapa, o local fica marcado com uma cruz vermelha chamada "X" nos seus mapas. Cave ali para encontrar o baú.

### Baú de naufrágio

{{table structures.shipwreck | Item | Chance | Quantidade}}

### Tesouro enterrado

{{table structures.treasure | Item | Chance | Quantidade}}

## As maravilhas do mar

Os mares dos mundos novos também escondem povoados submersos, cemitérios de navios, buracos azuis, barreiras de corais e mares de sargaços, cada um a poucos quilômetros do próximo, no máximo. Os povoados submersos e os cemitérios têm baús. Veja [[guide:seas|mares e ilhas]].

## O covil da Mãe das Brasas

Cada mundo com masmorras tem um covil, uma grande caverna no nível da lava ao redor de um lago de lava, onde dorme o chefe do jogo. Uma [[DepthsCompass]] aponta para ele. Veja [[guide:ember-mother|a Mãe das Brasas]].

## Como encontrar estruturas

Digite /locate seguido de um nome para encontrar a mais próxima (veja [[guide:commands|comandos]]):

| Estrutura | Comando |
|---|---|
| Vila | /locate village |
| Ruína | /locate ruin |
| Cripta | /locate crypt |
| Santuário | /locate sanctuary |
| Templo soterrado | /locate temple |
| Fortaleza caída | /locate fortress |
| Cidade submersa | /locate sunken_city |
| Naufrágio | /locate shipwreck |
| Povoado submerso | /locate drowned_town |
| Cemitério de navios | /locate ship_graveyard |

Sem comandos, explore: uma vila é adicionada aos seus marcadores quando você chega a menos de 48 blocos dela, uma masmorra a menos de 8 blocos e o covil a menos de 40. O cartógrafo também vende direções para a masmorra mais próxima e informa sobre a grande estrutura mais próxima se souber de uma a até 2048 blocos. /locate busca uma grande estrutura a até 4096 blocos de distância.
