# Combate

Um golpe só causa dano total depois que sua arma recarrega. Espere entre os ataques, golpeie enquanto cai para um acerto crítico e deixe a armadura e o escudo absorverem o que as criaturas devolvem. Cada arma está listada na [[page:weapons|página de armas]], e cada peça de armadura na [[page:armour|página de armaduras]].

## Corpo a corpo

Clique com o botão esquerdo em uma criatura ao alcance para acertá-la. Uma espada, uma [[Spear]], a maça e uma [[Dagger]] apenas golpeiam: elas não quebram nenhum bloco além de camas. O dano de um golpe é calculado em quatro etapas:

1. **O dano da arma**: 1 com as mãos vazias ou com qualquer coisa que não seja uma arma, mais 1 por nível de Afiamento.
2. **Efeitos**: [[effect:Strength]] soma 3 por nível, [[effect:Weakness]] subtrai 2 por nível, nunca abaixo de 1.
3. **A recarga**: um golpe completo causa todo o dano, um golpe apressado apenas um quinto. No meio-termo, ele cresce com o quadrado da carga: metade recarregado dá 40%.
4. **Um acerto crítico** multiplica o resultado por 1,5. Todo golpe causa pelo menos 1.

### Armas e recarga

Segurar o botão ataca novamente assim que a arma recarregar. Trocar para outro item reinicia a recarga do zero. A mão vazia recarrega em 0,4 s.

{{table combat.melee | Arma | Dano | Recarga | Dano por segundo | Desgaste por golpe | Durabilidade | Nenhum | Nunca desgasta}}

Espadas causam 4, machados 6 e as outras ferramentas 2, mais 1 para pedra ou bronze, 2 para ferro e 3 para diamante; madeira e ouro não somam nada. A picareta representa também a pá e a enxada, que batem igual.

### Acertos críticos

Um golpe com pelo menos 90% de recarga enquanto você está **caindo** (no ar, descendo, sem voar nem nadar) é crítico: **x1,5 de dano**. Pule e acerte na descida.

### Varreduras

Um golpe de espada com pelo menos 90% de recarga enquanto você está **no chão** também faz uma varredura: toda outra criatura a até 2 blocos do alvo, e à sua frente, sofre um terço do dano (pelo menos 1).

### Alcance e repulsão

- Você alcança criaturas a **3 blocos** dos seus olhos, ou **5 com uma lança**.
- Um golpe completo empurra a criatura a 6 blocos por segundo; um golpe apressado, à metade disso. A maça arremessa 2,2 vezes mais longe.
- Uma criatura atingida não pode sofrer dano novamente por 0,5 s, e um animal atingido foge por 5 s.
- Um golpe em outro jogador é avaliado onde a sua tela o mostrava, até 300 ms atrás: seu ping não faz você errar um jogador que acertou na tela. Se ele sofre dano, apara com escudo ou ainda está protegido de um golpe é avaliado no estado atual, e um jogador que entrou atrás de uma parede ou saiu do alcance nesse tempo não é atingido.
- Um golpe confirmado pelo servidor segura a imagem por um instante, mais tempo em um golpe crítico, um escudo derrubado ou um golpe mortal, e solta faíscas no lado atingido: brancas, douradas para um golpe crítico, azuis para um golpe parado por escudo e lascas de madeira para um escudo derrubado. Um golpe que você recebe mostra a direção como uma marca vermelha ao redor da mira. Cada arma faz um sibilo ao balançar e deixa um rastro da lâmina, na cor da sua equipe, e o golpe soa conforme a armadura que acerta.
- A casca do [[mob:Stumpling]] apara golpes pela frente. Um machado derruba a guarda dele por 4 segundos, e machados causam 1,5 vez o seu dano nele.

### Desgaste das armas

Cada golpe que acerta desgasta uma espada, a maça ou a [[Dagger]] em 1, e qualquer outra ferramenta em 2: um machado ou uma picareta usados como arma se desgastam duas vezes mais rápido. A lança e o machado de arremesso nunca se desgastam. Conserte armas gastas na [[Anvil]] (veja [[page:enchanting|encantamento e bigorna]]).

## Lâminas cruzadas

A regra /gamerule combat escolhe como os jogadores lutam: **crossed** (o padrão) ou **classic**. Tudo acima são as regras clássicas; em lâminas cruzadas, que todo mundo usa a menos que um operador defina classic, as armas funcionam assim.

### Cadência

- Não existem golpes apressados: um clique só golpeia quando a arma estiver recarregada, sempre com dano total. Um clique até 0,15 s antes é guardado e golpeia assim que possível.
- O medidor de recarga sob a mira fica **dourado** quando cheio, por 0,25 s: um golpe nessa janela encadeia. O terceiro golpe encadeado é um **finalizador**: ele prepara por 0,12 s, o que o inimigo vê, arremessa duas vezes mais longe e para cima, atordoa por mais tempo, e seu próximo golpe espera 0,2 s a mais.
- Um golpe no ar após 0,25 s de queda ou salto é **aéreo**: x1,25 de dano. Críticos de pulo não existem mais.

### Golpe carregado

Segure o botão por 0,26 s para carregar o golpe carregado da sua arma; a lâmina brilha em dourado para todos. Solte após 0,44 s de carga, 0,7 s segurando no total, e ele golpeia assim que a arma recarregar (veja Arsenal abaixo; a espada faz uma **estocada**: um passo de esgrimista de um bloco e meio pelo chão, seguido de um golpe pesado, x1,35 de dano, arremesso de 8 blocos por segundo, 45 de postura; solte no ar e a estocada é cancelada). Solte antes e apenas o primeiro golpe acerta. Erguer a guarda enquanto carrega é uma **finta**: custa 15 de postura.

Enquanto carrega, você anda a cerca de dois terços da sua velocidade, exceto com uma lança. Sua arma recua na mão e o medidor sob a mira enche em âmbar; quando carregada, o medidor fica dourado, a arma treme e um clique soa. Enquanto seu clique estiver quebrando o bloco que você mira, como um machado em uma árvore, você minera e nada carrega.

### Guarda e aparo

- Segure o botão de usar com uma espada, uma lança ou uma adaga e sem escudo na mão secundária para erguer sua **guarda**: sobe na hora, **reduz à metade o dano** de todo golpe vindo da sua metade frontal, sem atordoar você, e você anda a um terço da sua velocidade. Ela não para projéteis.
- Uma guarda erguida **0,17 s ou menos** antes de um golpe é um **aparo perfeito**: ainda metade do dano, mas sem perder postura, com um clarão dourado e um tilintar, e o atacante cambaleia por 0,6 s. Seu próximo golpe nele em até 1,1 s é uma **riposta**: x1,5 de dano.
- Um escudo para o dano por inteiro. Ele também sobe na hora e perde metade da postura. Seu aparo perfeito não faz ninguém cambalear, mas devolve uma flecha pelo caminho de onde veio.
- Contra criaturas também, a guarda reduz o golpe à metade e o escudo o para; um aparo perfeito faz a criatura esperar antes de atacar de novo.

### Postura

Sua postura tem 100 pontos, mostrados sob o medidor de recarga enquanto não estiver cheia. Cada golpe que sua guarda recebe a drena: 18 para um golpe simples, 30 para um finalizador, 45 para uma estocada, 35 para um talho, 40 para um mergulho ou um golpe pesado de uma criatura; um machado drena 1,6 vez mais, e um escudo metade. Dois talhos de machado quebram uma guarda cheia: nenhuma outra arma faz isso em dois golpes. Ela se recupera a 28 por segundo após 0,9 s fora da guarda. Em 0, sua **guarda quebra**: você cambaleia por 0,95 s, um golpe em você em até 1,3 s é uma riposta, e sua postura volta para 55. Isso substitui os 5 segundos em que um escudo ficava derrubado.

### Atordoamento de golpe

Um jogador atingido por outro não tem momento intocável: em vez disso, fica **atordoado**, por 0,23 s após um golpe simples, 0,52 s após um finalizador e 0,48 s após um golpe carregado. Atordoado ou cambaleando, ele não pode atacar, defender ou deslizar, e se move devagar. Cada golpe de uma sequência causa 15% menos do que o anterior (x0,85, x0,72...), até que o alvo volte ao chão e não esteja mais atordoado. Os golpes de criaturas, quedas e fogo ainda deixam um momento intocável.

### Repulsão viva

- Um golpe **soma** o empurrão ao movimento que você já tinha em vez de substituí-lo: correr na direção do inimigo reduz parte dele, um golpe no ar sobre outro arremessa mais longe. Um golpe simples arremessa cerca de um bloco e um quarto, um finalizador cerca de nove. Agachar-se não reduz mais à metade.
- Arremessado, segure uma direção para curvar o lançamento: a favor você voa um quinto mais longe, contra um quinto mais curto, para o lado um pouco naquela direção.
- **Recuperação**: arremessado, pressione a tecla de deslizar e rolar menos de 0,22 s antes de cair no chão e você já se levanta em um rolamento, na direção que segurar, saindo do atordoamento, encerrando a sequência de golpes e ganhando 0,22 s intocável. Não precisa de joelheiras. Também reduz a queda à metade, mas não em The Pass, onde nada amortece uma queda.
- **Impacto na parede**: arremessado contra uma parede a mais de 6,5 blocos por segundo (um finalizador, um golpe carregado, a maça), você se espatifa nela em poeira e estilhaços: caído por 0,65 s, incapaz de se mover ou atacar, e o próximo golpe que sofrer em até 1,1 s é uma riposta. Criaturas arremessadas contra uma parede pelos seus golpes também se espatifam: ficam paradas por um instante e sofrem x1,5 do seu próximo golpe.

### Golpes de embalo

- **Embalo**: um golpe desferido correndo em direção ao inimigo bate mais forte e arremessa mais longe, em até 30%: nada andando, mais quanto mais rápido você for na direção dele, tudo a partir de 16 blocos por segundo (um deslize ladeira abaixo, um impulso das Asas da Tempestade, um balanço do gancho). Um golpe em até 0,4 s após um chute na parede ganha pelo menos 15%. Um golpe que ganha 10% ou mais explode em brasas quentes com um baque mais pesado. A estocada da espada é o próprio avanço e não ganha mais nada.
- **Esquiva**: no chão com uma espada, um machado, uma lança, a maça ou uma adaga, a tecla de deslizar e rolar dá um passo de 3 blocos (2 com adaga) na direção que você segurar, ou para trás se não segurar nada, e nenhum golpe de jogador acerta você por 0,15 s. Você pode esquivar saindo da guarda, não enquanto atordoado, e uma vez a cada 0,65 s. Correr ao apertar a tecla ainda desliza, quando você usa as Grevas Deslizantes. Não precisa de acessório; onde deslizes são proibidos, a esquiva também é.
- **Rasteira**: deslizar contra um jogador derruba-o, uma vez por deslize: 2 de dano, erguido no ar e atordoado por 0,4 s.
- **Mergulho**: no ar, pelo menos um bloco e meio acima do chão, segure agachar e clique com uma arma corpo a corpo: você mergulha reto para baixo a 24 blocos por segundo. Onde você pousar, uma onda de choque sacode todo jogador e criatura a até 2,8 blocos: x1,2 do dano da sua arma (7 com uma espada de ferro), 40 de postura de uma guarda, 0,56 s de atordoamento, arremessados para cima e para longe. Nenhuma guarda faz aparo perfeito nisso. Depois você se recupera por 0,26 s, incapaz de atacar, defender ou esquivar. Um pulo de terreno plano é baixo demais para mergulhar.

### Arsenal

Cada arma tem seu próprio ataque rápido, golpe carregado, mergulho e botão de usar:

- **Espada**: leve, leve, finalizador; carregado, a estocada. Um golpe completo no chão também varre os jogadores ao lado do alvo e à sua frente: um terço do dano em cada um.
- **Machado**: carregado, um **talho** (x1,25 de dano, 35 de postura, 56 com o peso do machado): dois quebram uma guarda cheia. Seu mergulho é um impacto no chão, que drena uma guarda como seus golpes. O botão de usar **engancha** em vez de defender: uma guarda ou escudo erguido à sua frente é puxado para o lado por 1,5 s, uma vez a cada 2,5 s.
- **Lança**: ataques rápidos alcançam 5 blocos; carregado, uma **investida** cujo dano cresce com sua velocidade na direção do inimigo, até o dobro a 13 blocos por segundo (metade a mais correndo). Seu mergulho é um **mergulho perfurante**: x1,5 de dano a até 2 blocos. Sua guarda longa empurra para trás quem a acerta.
- **Maça**: golpes lentos que arremessam 2,2 vezes mais longe; carregado, um **tremor** que sacode todo jogador e criatura a até 3 blocos dos seus pés (x0,8 de dano, arremessados para cima), apenas no chão. Seu mergulho **esmaga** com mais força de lugares mais altos: +10% por bloco caído além de um bloco e meio, até o dobro. Não tem guarda (um escudo ainda sobe), mas mantém os pés firmes durante o golpe: da carga até 0,35 s após o golpe, os golpes que você sofre machucam, mas não atordoam nem arremessam você.
- **[[Dagger]]**: rápida (0,3 s), leve e **duas vezes mais forte pelas costas**: um golpe dentro de 60° diretamente atrás do inimigo. Carregada, ela é **arremessada**: x1,5 de dano onde acerta, e cai ali como item para ser pega de novo. Seu mergulho é igual ao da espada, e sua esquiva dá um passo de 2 blocos.
- **Escudo na mão**: um toque **golpeia com o escudo**: pouco dano, um empurrão, e o inimigo cambaleia por 0,25 s.
- **Mão vazia**: um toque **empurra**: 1 ponto e um grande empurrão, o suficiente para jogar um inimigo de uma borda.

### Para o público

- **Barras de duelo**: quando dois jogadores trocam golpes a até 8 blocos um do outro por 3 segundos, sem mais ninguém na luta, barras aparecem no topo da tela: nome, vida e postura de cada um, e os golpes encadeados (a partir de 2, com no máximo 1,5 s entre eles). Elas somem 4 segundos após a última troca. Você vê o seu próprio duelo, senão o do jogador que está assistindo, senão o mais próximo a até 32 blocos.
- **Destaques**: uma linha à esquerda da tela por 4 segundos diz quem fez o quê em quem: um aparo perfeito respondido por uma riposta em até 1,5 s, uma guarda quebrada, um impacto na parede, um mergulho e uma queda para fora (um jogador jogado de uma borda que cai 4 blocos). Você vê aqueles em que participa, os do jogador que assiste e os que ocorrem a até 32 blocos.
- **Câmera de duelo**: quando a câmera de espectador de um minijogo acompanha um jogador em um duelo, ela enquadra os dois lutadores de lado, aproxima-se por um instante após um aparo perfeito e desacelera no golpe mortal.
- **Câmera de abate**: derrubado por outro jogador, você revê os últimos 3 segundos pelos olhos dele antes da tela de morte. Pule ou clique para pular.
- **[[mob:TrainingDummy|Boneco de treino]]**: um boneco do seu ovo de invocação, no Criativo, que nunca cai e mostra acima da barra de acesso rápido o dano de cada golpe e como você manteve o ritmo da janela dourada. Agache-se e clique com o botão direito nele para fazê-lo revidar devagar, para praticar sua guarda e seu aparo.
- **Duelo**: na sala de espera de The Cage, a opção **Regras: Duelo** transforma uma partida de dois jogadores em um duelo sob lâminas cruzadas: melhor de 3 rodadas, sem repulsão para cair e sem centro para tomar, vida que não volta, e a rodada é vencida pelo último de pé ou, ao fim do tempo, por quem tiver mais vida. O painel lateral conta os duelos vencidos por cada jogador.

## Armas à distância

Segure o botão de usar (clique direito) para puxar, solte para atirar.

### Arco

Um [[Bow]] fica totalmente tensionado após 1 segundo; solto antes de 0,15 s, não atira nada. A flecha voa a até 42 blocos por segundo e cai em curva. Cada nível de Força do Arco soma 1 de dano. Cada disparo usa uma [[Arrow]] e desgasta o arco em 1. Enquanto tensiona, você anda a 40% da sua velocidade.

{{table combat.arrows | Tensão | Dano da flecha}}

### Besta

Uma [[Crossbow]] leva 1,25 s para carregar e só atira quando totalmente carregada. Seu [[Bolt]] sempre causa **11 de dano** e atravessa 2 criaturas antes de parar em uma terceira.

### Machado de arremesso

O [[ThrowingAxe]] é puxado para trás por até 0,6 s e arremessado: 4 de dano em um arremesso rápido, 8 em um completo. Ele cai no chão como item, para ser pego de novo. No corpo a corpo, acerta por 5 no ritmo de um machado.

### Poções arremessáveis

[[SplashPoisonPotion]], [[SplashSlownessPotion]] e [[SplashWeaknessPotion]] são arremessadas como o machado de arremesso (0,6 s para um arremesso completo) e estouram onde caem. Elas não causam dano por si mesmas: todos a até 4 blocos recebem o efeito, completo no centro e metade na borda. Veja [[page:alchemy|alquimia]].

Flechas, virotes e machados arremessados acertam jogadores e criaturas, e um escudo os para. No criativo, atirar não consome munição.

## Escudo

Segure o botão de usar para erguer um [[Shield]]. Ele leva 0,25 s para subir e, enquanto está erguido, você anda pela metade da velocidade e não pode correr.

- Ele para todo golpe e disparo vindo da sua **metade frontal**, medida no plano do chão.
- Ele se desgasta conforme o dano que para (pelo menos 1 por golpe): 336 pontos no total.
- A investida de um [[mob:Roller]] ou o golpe da [[mob:EmberMother]] derruba o escudo por 5 segundos.
- Ele só funciona **em uma mão**: na principal, ou na **mão secundária** enquanto a principal segura uma espada, um machado, uma lança, a maça, uma adaga ou nada, para que você possa lutar e bloquear ao mesmo tempo. Deixado em outro lugar da barra de acesso rápido, não faz nada.
- Ele não pode ser erguido enquanto você monta, tensiona um arco ou segura comida.

## Armadura

Cada ponto de armadura absorve **4%** de um golpe. Cada nível de Proteção em qualquer peça soma mais 1%. Pontos de armadura contam até 20, e o total nunca passa de 90%. O que é absorvido abaixo de um ponto inteiro é levado para o próximo golpe, então a redução é exata no longo prazo.

{{table combat.armour | Material | Capacete | Peitoral | Calças | Botas | Conjunto completo | Absorvido | Couro | Bronze | Ferro | Diamante}}

Um conjunto completo de diamante com Proteção III nas quatro peças absorve 76 + 12 = 88% de um golpe.

### Durabilidade

Cada golpe que a armadura reduz desgasta em 1 cada peça que você veste.

{{table combat.durability | Material | Capacete | Peitoral | Calças | Botas | Couro | Bronze | Ferro | Diamante}}

### O que a armadura não reduz

A armadura absorve golpes e arremessos de criaturas, flechas, fogo e lava. Ela não faz **nada** contra quedas, vazio, afogamento, fome ou veneno. Veja [[guide:health|vida e fome]].

## Criaturas hostis e dificuldade

A dificuldade do mundo muda a força dos ataques hostis. No **Pacífico** não há nenhum. **Fácil** reduz o golpe aproximadamente à metade (metade mais 1), **Difícil** soma mais metade. No subsolo, um hostil nascido nas Profundezas é 1,5 vez mais forte e um nascido na Fornalha duas vezes mais forte, antes da dificuldade ser aplicada (veja [[guide:depths|as profundezas]]).

{{table combat.strikes | Criatura | Fácil | Normal | Difícil}}

Dano de um golpe na superfície, em pontos de vida (2 por coração), antes da armadura. Cada criatura está descrita na [[page:creatures|página de criaturas]].

## Experiência

Uma criatura que você mata deixa um orbe de experiência. Apenas hostis, o [[mob:Mossback]] e peixes dão experiência: outros animais e aldeões não dão nada. Hostis nascidos nas Profundezas dão 1,5 vez mais; na Fornalha, o dobro.

{{table combat.experience | Criatura | Experiência}}

Gaste experiência na [[EngravingTable]] e na [[Anvil]].

## Montando para a batalha

Enquanto você monta um [[mob:Horse]], um [[mob:Donkey|burro]] ou uma [[mob:Mule|mula]], sua montaria absorve metade de cada golpe que uma criatura mirar em você, arredondado para cima, e você sofre o restante: um golpe de 3 machuca a montaria em 2 e você em 1. Um escudo não pode ser erguido na sela. Veja [[guide:animals|domar, criar e montar]].
