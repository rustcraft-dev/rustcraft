module: rustcraft:bosses
# A Mãe das Brasas

{{table ember-mother.facts | Vida | {health}, +{extra} por jogador extra | Golpe | 7, a cada 1,5 s | Brasa | 2, e queimadura | Experiência | 500 | Saque | [[EmberHeart]], 10 a 12 [[MotherEmber]], [[Elytra]] | Onde | Seu covil, no nível da lava}}

A [[mob:EmberMother]] dorme em uma ilha em um lago de lava, em uma caverna no fundo do mundo. Existe uma em todo mundo que tem masmorras e, depois de derrotada, ela nunca mais volta. Ela é a luta mais difícil do jogo: venha com sua melhor armadura e resistência ao fogo.

## Como encontrar o covil

Fabrique uma [[DepthsCompass]]: a agulha dela aponta para o covil. Ela gira sem parar em um mundo sem covil e quando você está a menos de 4 blocos do centro do covil. Obter uma concede a conquista [[page:achievements|Ela Aponta para Baixo]].

{{recipe DepthsCompass}}

- O covil fica a algumas centenas de blocos do centro do mundo: uma das suas coordenadas, x ou z, está entre 320 e 704 blocos de 0. Ele fica sob terreno elevado.
- Seu piso está no nível da lava: y -54 em um mundo novo (y 10 em um mundo anterior ao subsolo profundo). Cave na direção da agulha ou siga as cavernas, que se abrem para o covil onde o encontram. Veja [[guide:depths|as profundezas]] para o que espera pelo caminho.
- Chegar a menos de 40 blocos dele o marca no seu mapa. Entrar nele concede [[page:achievements|À Porta Dela]].

## O covil

- Uma caverna redonda com 30 blocos de raio e 16 de altura, com paredes irregulares que chegam a 36 blocos.
- No meio, um lago de lava com cerca de 12 blocos de raio, com uma ilha de 4 blocos onde ela dorme. Uma passarela de 3 blocos de largura cruza o lago a partir de dois lados opostos (leste e oeste).
- O chão ao redor do lago é de obsidiana e ardósia.
- Oito braseiros, uma [[Campfire]] sobre um pilar de [[HewnStone]], formam um anel a 25 blocos do centro.
- Nenhuma criatura surge lá dentro além dos Cinderlings que ela chama.

## Despertar e adormecer

- Ela desperta quando um jogador no modo sobrevivência entra no covil. Jogadores no modo criativo não a despertam, e ela nunca desperta no Pacífico.
- Adormecida, nada a fere.
- Se ninguém ficar lá dentro por **5 segundos**, ela volta a dormir, **totalmente curada**, e seus Cinderlings, brasas e fogos desaparecem. Sair para se curar custa a luta.
- A barra de vida dela aparece para todo jogador dentro do covil ou a até 6 blocos dele.

### Vida e jogadores

{{table ember-mother.health | Ela tem {health} de vida, mais {extra} para cada jogador além do primeiro, contando o maior número de jogadores que estiveram lá dentro ao mesmo tempo desde que ela despertou. Mais jogadores também permitem que ela chame mais Cinderlings.}}

{{table ember-mother.scaling | Jogadores | Vida | Cinderlings ao mesmo tempo | {players} ou mais | {health} +{extra} cada}}

## Fase 1: o cerco

Enquanto tem mais da metade da vida, ela luta à distância em ciclos de 15 segundos.

- Por 9 segundos ela paira na margem, fora do lago, a cerca de 9 blocos do jogador mais próximo. A cada 2,25 segundos ela lança uma salva de **3 brasas**: uma em você e duas a até 1,5 bloco de você.
- Uma brasa causa **2** de dano (no Normal), coloca você em chamas por 3 segundos e depois aplica Queimadura I por 6 segundos. Um escudo erguido na direção dela bloqueia tudo.
- Nos últimos **6 segundos** de cada ciclo ela desce ao chão e descansa. Essa é a sua janela para golpes corpo a corpo.
- A cada 8 segundos ela chama um [[mob:Cinderling]] do lago, a menos que já haja o suficiente fora dele (veja a tabela acima).

### Cinderlings

Eles pairam a 2 blocos de altura, mantêm cerca de 6 blocos de distância e lançam suas próprias brasas. Têm 10 de vida. Tocar água os mata na hora. Mate-os entre as salvas dela, ou eles se acumulam durante a luta.

## Fase 2: fúria

Abaixo da metade da vida ela para de chamar Cinderlings e avança contra você.

- Ela investe a 3,8 blocos por segundo e segue você até 10 blocos acima do chão, então pilares não salvam você.
- Ao alcance (2,4 blocos) ela golpeia causando **7** de dano com forte repulsão, a cada 1,5 segundo. O golpe dela derruba um escudo erguido por 5 segundos.
- A cada 2,5 segundos ela incendeia até 10 células do chão de 1,5 a 5 blocos ao redor dela. No máximo 40 fogos dela ardem ao mesmo tempo; os mais antigos se apagam.
- Se você estiver a mais de 6 blocos de distância, ela ainda lança salvas de brasas em você.

### O tempo todo

- Golpes não a empurram para trás.
- Ela destrói todo bloco no caminho acima do piso, exceto baús, barris, fornalhas, alambiques e rocha matriz. Você não pode cercá-la com paredes.
- Ela permanece a até 24 blocos do centro do covil.

### Dano por dificuldade

| Ataque | Fácil | Normal | Difícil |
|---|---:|---:|---:|
| Golpe dela | 4 | 7 | 10 |
| Brasa dela | 2 | 2 | 3 |

A armadura absorve sua parcela de ambos. Veja [[guide:combat|combate]].

## Como enfrentá-la

### O que levar

- **Armadura:** um conjunto completo de diamante ([[DiamondChestplate]] e o restante) absorve 76 % de cada golpe; o de ferro, 60 %. Veja [[page:armour|armadura]].
- **[[FireResistancePotion|Poções de Resistência ao Fogo]]:** tornam você imune à lava, ao fogo e à queimadura das brasas dela (não aos 2 de dano do impacto em si). Uma dura 180 segundos, ou 360 preparada com [[Moss]]. Leve várias. Veja [[page:alchemy|alquimia]].
- **[[HealingPotion|Poções de Cura]]** e [[RegenerationPotion|Poções de Regeneração]], já que você não pode sair para se curar sem que ela se cure também.
- **Comida** que sustente bem, como [[Stew]] ou [[RoastBeef]]: a vida só se regenera sozinha com a barra de fome quase cheia.
- **Um [[Bow]] e bastante [[Arrow|Flechas]]**, para a primeira fase, quando ela se mantém afastada.
- **Um [[Shield]]** para bloquear as brasas e os golpes dela; cada golpe bloqueado o derruba por 5 segundos.
- **Sua melhor espada**, como uma [[DiamondSword]], com Afiamento se puder, e uma [[StrengthPotion]] para a fúria.
- **Um [[WaterBucket]]**: mata qualquer Cinderling que tocar, e água despejada sobre lava parada a transforma em obsidiana.
- **Um [[Bedroll]]** colocado perto do covil, para você voltar por perto se morrer. Seus itens caem onde você tombou e somem após 5 minutos.

### Táticas

1. Beba resistência ao fogo antes de entrar e fique na margem, fora da passarela.
2. Na primeira fase, erga o escudo contra as salvas dela e atire com o arco.
3. Quando ela pousar para descansar, corra e golpeie até ela levantar voo.
4. Mate cada Cinderling assim que aparecer, antes que o próximo se junte a ele.
5. Na fúria, continue se afastando dos fogos dela, golpeie após cada golpe dela e beba cura cedo. Não dá para fugir dela por muito tempo: termine a luta.

## Recompensas

- Ela deixa o [[EmberHeart]], um bloco que emite luz 12, e um orbe de **500 de experiência**.
- Ela deixa de dez a doze [[MotherEmber]]s: em uma [[Anvil]], cada uma tempera uma ferramenta de
  diamante ou uma peça de armadura de diamante em equipamento forjado em brasa, que dura o dobro
  e nunca queima. Um conjunto completo reduz pela metade o dano de fogo e lava. Veja
  [[guide:progression|Progressão]].
- Ela deixa suas asas, a [[Elytra]]: vestidas no espaço das costas, permitem planar e nunca se
  desgastam. Pressione Pular enquanto cai para abri-las e novamente enquanto plana para bater as
  asas, três vezes; o ar quente sobre lava, fogo e magma ergue você e devolve as batidas.
- Toda a lava do covil se transforma em [[Obsidian]].
- Seus Cinderlings, brasas e fogos desaparecem.
- Todo jogador dentro do covil vê uma mensagem de vitória e conquista [[page:achievements|A Última Brasa]].
- Ela nunca mais volta naquele mundo.
