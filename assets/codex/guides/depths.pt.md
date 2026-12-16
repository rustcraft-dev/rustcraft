# As profundezas

O subsolo é dividido em três camadas, cada uma mais difícil que a anterior. Quanto mais fundo você vai, mais fortes e numerosos são os hostis, e melhor é o que eles derrubam. Na primeira vez em que você alcança uma camada, o nome dela aparece na tela e você desbloqueia uma [[page:achievements|conquista]].

## Dois tipos de mundo

Um **mundo novo** é profundo: a pedra dá lugar à rocha sombria abaixo de y 0 e desce até a rocha matriz em y -64. Um mundo salvo antes de o subsolo profundo chegar permanece **raso**, como foi gerado: rocha matriz em y 0. As camadas, a lava e os minérios ficam em alturas diferentes em cada um.

| | Mundo novo | Mundo antigo |
|---|---|---|
| Rocha matriz | y -64, irregular até -60 | y 0 |
| Cavernas mais baixas | y -59 | y 6 |
| Lagos de lava | toda caverna em y -54 e abaixo | toda caverna em y 10 e abaixo |
| [[Gloomrock]] | abaixo de y 0, misturada com pedra entre -2 e 0 | nenhuma |
| Biomas de caverna | y 46 até -56 | nenhum |

As cavernas são escavadas em andares com cerca de 48 blocos de distância entre si. Abaixo de y 48 elas se abrem em câmaras, e em um mundo novo se alargam em grandes cavernas abaixo de y 0. A rocha matriz não pode ser quebrada. Caia abaixo de y -114 e você sai do mundo e morre.

## As três camadas

Um lugar só conta como subsolo com terreno real sobre ele: água, folhas e plantas não escondem o céu, então o fundo de um lago não faz parte de nenhuma camada.

| Camada | Mundo novo | Mundo antigo | Força dos hostis |
|---|---|---|---:|
| As Cavernas | abaixo de y 50 | abaixo de y 50 | 100 % |
| As Profundezas | abaixo de y 0 | abaixo de y 20 | 150 % |
| A Fornalha | abaixo de y -40 | abaixo de y 12 | 200 % |

### O que a força muda

Um hostil mantém a força da camada em que surgiu. A força multiplica, arredondada para cima:

- sua vida, o dano de seus golpes e a experiência que ele dá;
- quantos hostis podem estar perto de você ao mesmo tempo: 10, depois 15, depois 20 em um raio de 64 blocos;
- a frequência com que surgem: uma tentativa de surgimento a cada 2 segundos nas Cavernas, uma mais 50 % de chance de uma segunda nas Profundezas, duas na Fornalha;
- quantas vezes o saque dele é rolado quando você o mata: uma vez nas Cavernas, uma vez mais 50 % de chance de duas nas Profundezas, duas vezes na Fornalha;
- quantos guardas uma [[guide:structures|masmorra]] pode abrigar.

Além disso, um abate lá embaixo pode derrubar um bônus:

| Camada | Bônus de saque |
|---|---|
| As Cavernas | nenhum |
| As Profundezas | [[IronIngot]], 1 em 8 |
| A Fornalha | [[GoldIngot]], 1 em 6, e [[Diamond]], 1 em 20 |

### Os hostis das cavernas, camada por camada

Vida, dano de um golpe na dificuldade Normal e experiência:

{{table depths.hostiles | Hostil | As Cavernas | As Profundezas | A Fornalha | {health} HP • {damage} dano • {xp} XP}}

Sob um teto e abaixo de y 50, os hostis usuais são [[mob:Gnawer|Roedores]] (em bandos de 2 a 4) e [[mob:Roller|Roladores]]. Das Profundezas para baixo, 1 em cada 3 surgimentos é um [[mob:Cinderling]], que arremessa brasas que incendeiam você.

## Biomas de caverna

Em um mundo novo, as cavernas abaixo de y 46 pertencem a um de cinco biomas, ou a nenhum: dois ficam acima de y 0 e três abaixo dele. Encontre o mais próximo com /locate e o nome dele: limestone_halls, glowworm_grottoes, lush_caves, crystal_caves ou basalt_galleries (veja [[guide:commands|comandos]]). As cavernas entre eles têm suas próprias agulhas de rocha.

### Salões de calcário

De y 0 a 46: salões de calcário pálido dispostos em camadas, com estalactites pendendo dos tetos e estalagmites erguendo-se do chão, pilares onde duas se encontraram e poças de água cristalina.

### Grutas de pirilampos

De y 0 a 46: grutas de ardósia cujos tetos pendem com os fios azuis dos pirilampos, sobre poças paradas.

### Cavernas exuberantes

Cavernas úmidas forradas de [[Moss]] no chão e no teto, com poças d'água no solo, cogumelos gigantes brilhantes, arbustos floridos e [[CaveVine|cipós de caverna]] de até 6 blocos pendendo do teto, alguns deles com uma lanterna que ilumina a caverna. [[mob:Mossback|Costas-de-musgo]] pacíficos pastam aqui; eles surgem com a caverna e derrubam musgo e às vezes couro. O musgo faz poções durarem mais no [[page:alchemy|alambique]], e o cipó de caverna prepara veneno arremessável.

### Cavernas de cristal

Cavernas com paredes de [[Geodestone]], atravessadas por veios de [[Glowcrystal]] brilhante, com feixes de cristal altos como árvores e [[CrystalCluster|aglomerados de cristal]] no chão e no teto. O cristal de uma caverna é violeta, azul-celeste ou rosa. Cristais e aglomerados quebram com qualquer coisa e dão [[CrystalShard|fragmentos de cristal]]. [[mob:Shardling|Fragmentinhos]] guardam essas cavernas: alguns já estão lá quando a caverna é encontrada, e mais surgem no escuro sobre pedra-geodo. O brilho dos cristais impede que hostis surjam perto deles.

### Galerias de basalto

Apenas abaixo de y -18, perto da lava: galerias de [[Basalt]] em degraus e pilares, cortadas por veios de [[Magma]] brilhante, com poças de lava no chão. [[mob:Slagcrawler|Rastejadores de escória]] surgem no escuro sobre basalto e magma; a mordida deles queima. Ficar em cima de magma queima você, a menos que esteja agachado. Magma é o ingrediente da poção de resistência ao fogo.

## Perigos

- **Lava** causa 4 de dano na hora e mais 4 a cada meio segundo em que você fica nela, reduz sua velocidade a um passo lento e deixa você queimando por 15 s depois de sair. Água apaga o fogo, mas não enquanto você ainda estiver na lava.
- **Fogo** deixa você queimando por 4 s, causando 1 de dano por segundo. Brasas de Cinzeiro e mordidas de Rastejador de escória também queimam.
- **Água**: você tem 15 s de ar e depois perde 2 de vida por segundo.
- **Quedas** causam 1 de dano por bloco além de 3, e a armadura não as amortece.

## Como se preparar

- **Luz.** Qualquer fonte de luz a até 8 blocos, em cada eixo, impede o surgimento de hostis: coloque uma [[Torch]] ou [[Lantern]] pelo caminho e deixe terreno seguro atrás de você.
- **Armadura.** Cada ponto de armadura reduz em 4 % golpes de criaturas, flechas, fogo e lava. Um conjunto completo de ferro reduz em 60 %. Veja [[page:armour|armadura]] e [[guide:combat|combate]].
- **Resistência ao fogo.** A [[FireResistancePotion]] (base neutra e magma) bloqueia todo dano de fogo, lava e magma por 3 minutos: beba antes da Fornalha.
- **Respiração aquática.** A [[WaterBreathingPotion]] (base neutra e [[Kelp]]) mantém seu ar cheio por 3 minutos.
- **Visão noturna.** A [[NightVisionPotion]] (base neutra e [[RawGlowfin]]) ilumina o mundo por 3 minutos.
- **Água.** Um [[WaterBucket]] apaga o fogo. Uma fonte de lava tocada pela água vira obsidiana; lava corrente vira pedregulho. Água também mata Cinzeiros.
- **Uma picareta capaz de minerar o caminho de volta.** Ouro e diamantes precisam de uma picareta de ferro; veja [[guide:ores|minérios]].
- **Um ponto de renascimento.** Use um saco de dormir antes de descer: você volta para ele se morrer. Veja [[guide:health|vida]].

Lá embaixo, no nível da lava, espera a Mãe das Brasas, em seu covil. Uma [[DepthsCompass]] aponta para lá. Veja [[guide:ember-mother|a Mãe das Brasas]].
