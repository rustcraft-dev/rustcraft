# Vida e fome

Na sobrevivência você tem **10 corações** (20 pontos de vida) e **10 coxas** de comida (20 pontos). A comida é o que recupera a vida, e tudo o que você faz a consome aos poucos. No criativo você não sofre dano e nunca sente fome.

## Vida

A vida volta sozinha, **1 ponto a cada 4 segundos**, mas apenas enquanto sua comida estiver em **18 ou mais** (9 coxas cheias). Cada ponto curado assim custa 6 de exaustão, então curar-se é o que esvazia uma barra de comida cheia mais rápido. Abaixo de 18 de comida, nada cura você além de poções e efeitos de alimentos.

- Uma [[HealingPotion]] dá 4 pontos de uma vez por nível; uma [[RegenerationPotion]] cura ao longo do tempo.
- [[FishChowder]] dá [[effect:Regeneration]] II por 10 s, [[GrilledGlowfin]] dá [[effect:Regeneration]] I por 8 s. Veja [[page:effects|efeitos de estado]].

### Invulnerabilidade

Depois de um golpe você ignora os próximos por **0,5 segundos**. O vazio, a fome extrema e o veneno não esperam: eles machucam você mesmo assim.

## Fome

A fome tem duas partes. **Comida** é a fileira de coxas que você vê. **Saturação** é uma reserva oculta por cima dela, gasta primeiro. Você começa, e renasce, com a comida cheia e 5 de saturação.

Seus esforços se acumulam como **exaustão**. A cada 4 de exaustão, você perde 1 ponto de saturação, ou 1 ponto de comida quando a saturação acaba.

| O que você faz | Exaustão |
|---|---:|
| Correr no chão | 0,1 por bloco |
| Mover-se na água ou lava | 0,01 por bloco |
| Pular | 0,05 |
| Pular correndo | 0,2 |
| Quebrar um bloco | 0,005 |
| Um golpe que acerta uma criatura | 0,1 |
| Sofrer dano | 0,1 por golpe |
| Curar 1 ponto de vida | 6 |

Andar não custa nada, nem voar. Correr 40 blocos custa um ponto de saturação ou de comida.

### Correr e passar fome

- Você precisa de **7 de comida ou mais** para correr: com 6 ou menos (3 coxas) você não consegue.
- Sem **nenhuma comida**, você passa fome: 1 de dano a cada 4 segundos. A fome **pode matar você**.

## Comer

Segure a comida e mantenha pressionado o botão de usar (clique direito) por 1,6 segundos: um item por uso. Solte antes do fim e nada é comido.

- Você não pode comer com a barra de comida cheia, a menos que o alimento também conceda um efeito.
- A comida vai até 20. A saturação sobe, mas nunca acima da sua comida: coma quando a barra estiver baixa para aproveitar tudo.
- Sopas e ensopados como [[MushroomSoup]] devolvem a [[Bowl]].
- Um [[MilkBucket]] remove todos os efeitos de estado e devolve o [[Bucket]]. Não pode ser bebido quando você não tem nenhum efeito.

O que cada alimento restaura está na [[page:food|página de alimentos]].

## Quedas

Uma queda de 3 blocos ou menos não faz mal. Além disso, você sofre **1 ponto por bloco**, arredondado para o bloco mais próximo, então uma queda de 23 blocos mata você com vida cheia. A armadura não amortece a queda. Em The Pass uma queda machuca duas vezes e meia mais: 12 blocos matam.

{{table health.falls | Queda (blocos) | Dano | Corações | Todos os 10}}

- Cair na água, subir em uma [[Ladder]] ou voar zera a queda.
- Montar um [[mob:Horse]] reduz em 3 blocos a sua queda.
- Uma queda fere os animais e as criaturas hostis como fere você, exceto [[mob:Cat]] e [[mob:Chicken]]. Sua montaria sofre o mesmo dano que você.
- Usando as [[KneePads]], pressionar Deslizar / rolar bem na hora de pousar, um pouco antes ou depois, faz você **rolar** para a frente: os blocos além dos 3 seguros contam metade, e o rolamento transforma parte da queda em velocidade. Veja [[guide:controls|Controles]].
- Uma queda fatal dentro de 3 segundos após um golpe de uma criatura é atribuída a ela: "jogou você de um penhasco".

## Ar e afogamento

Você segura a respiração por **15 segundos**, mostrados como 10 bolhas de 1,5 s cada. O ar só acaba enquanto seus *olhos* estão na água ou na lava, e volta em 2,5 s assim que você respira de novo. Sem ar restante, você sofre **2 de dano por segundo**.

Uma [[WaterBreathingPotion]] impede o ar de acabar. Agachar-se abaixa seus olhos, então pode colocar sua cabeça sob uma superfície acima da qual você normalmente respiraria.

## Fogo, lava e magma

| Fonte | Dano | Queimando depois |
|---|---|---|
| Tocar no fogo | 1 na hora, depois 1 por segundo enquanto queima | Pelo menos 4 s |
| Lava | 4 na hora, depois 4 a cada 0,5 s enquanto estiver nela | Pelo menos 15 s |
| [[Magma]] | Igual a tocar no fogo, enquanto estiver em cima sem se agachar | Pelo menos 4 s |

- A lava também reduz sua velocidade para 30%.
- Tocar na água apaga o fogo, assim como a chuva sobre a sua cabeça a céu aberto. Nenhum dos dois funciona enquanto você ainda estiver na lava.
- A armadura reduz o dano de fogo e lava.
- Uma [[FireResistancePotion]] deixa você imune a fogo, lava e magma.

## O vazio

Cair abaixo de **Y -114**, 50 blocos abaixo do fundo do mundo, mata você na hora na sobrevivência, não importa sua vida ou armadura. No criativo você é simplesmente levado de volta ao ponto inicial do mundo.

## Morte

A tela de morte diz o que matou você:

| Causa | Mensagem |
|---|---|
| Uma queda | Você bateu no chão com muita força |
| Uma queda dentro de 3 s de um golpe de uma criatura | Um(a) … jogou você de um penhasco |
| Uma criatura | Um(a) … pegou você |
| Uma flecha | … atirou em você, ou Uma flecha pegou você |
| Fogo ou queimadura | Você virou cinzas |
| Lava | Você tentou nadar na lava |
| Sem ar | Você ficou sem ar |
| Sem comida | Você morreu de fome |
| O vazio | Você caiu para fora do mundo |

O veneno sozinho nunca mata: ele para em 1 ponto de vida.

### O que você deixa cair

- Tudo o que carregava: cada espaço do inventário, sua armadura, a grade de fabricação e a pilha no cursor. Fica onde você morreu por **5 minutos** e depois desaparece.
- Toda a sua experiência é perdida. Um orbe valendo **metade dela**, no máximo 400 pontos, fica onde você morreu.
- O local da sua morte fica marcado como um marcador no seu mapa.
- No criativo, nada cai.

## Renascimento e o saco de dormir

Você volta com vida cheia, comida cheia, 5 de saturação e ar cheio, sem queimar e sem efeitos de estado.

Você renasce no seu [[Bedroll]] se tiver usado um, ou no ponto inicial do mundo. Um saco de dormir é uma cama de dois blocos de comprimento, com o travesseiro voltado para longe de você. Usá-lo, de dia ou de noite, define-o como seu ponto de renascimento ("Ponto de renascimento definido"). Se ele tiver sido quebrado depois disso, você volta ao ponto inicial do mundo e é avisado.

À noite ou em uma tempestade, usar um saco de dormir também faz você se deitar nele, a menos que um monstro esteja por perto ou outro jogador esteja dormindo nele, e a tela escurece conforme você adormece. Pule ou agache-se para levantar antes de amanhecer; sofrer dano também acorda você. Quando todos os jogadores vivos conectados estiverem dormindo, o tempo avança para o amanhecer, a tempestade passa e todos se levantam ao lado da cama. Uma noite dormida não conta para a conquista "Ainda Aqui ao Amanhecer".

## Dicas

- Mantenha sua comida em 18 ou mais antes de uma luta, ou você não se curará entre os golpes.
- Carne assada enche muito mais do que carne crua: cozinhe-a em uma [[page:smelting|fornalha]].
- Despeje água em uma queda longa, ou desça por uma escada, em vez de pular. Veja também [[guide:combat|combate]] para armaduras e [[guide:depths|as profundezas]] para os lagos de lava.
