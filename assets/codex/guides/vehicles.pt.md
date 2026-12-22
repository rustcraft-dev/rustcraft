# Veículos

Barcos, carros, aviões e dirigíveis são construídos bloco a bloco e movidos pela física: um veículo flutua na água que seu casco desloca, roda sobre suas rodas, voa com suas asas. Qualquer bloco pode entrar na construção; algumas peças fazem o veículo se mover.

## Construindo um veículo

1. Coloque um [[VehicleCore|núcleo de veículo]] onde você quiser começar: ele sai da grade do mundo e se torna um veículo de um bloco, ancorado, para não cair enquanto você constrói.
2. Coloque blocos contra ele e contra os blocos já presos a ele: eles pertencem ao veículo, não ao mundo. Quebre-os como qualquer bloco.
3. Coloque um leme onde o piloto senta: ele aponta para a frente do veículo.
4. Use o núcleo (botão direito) com a mão vazia ou uma ferramenta para levantar a âncora: o veículo cai, flutua ou roda. Use-o novamente para baixar a âncora onde estiver. Você ouve a corrente, e uma linha acima da barra de acesso rápido informa o estado atual. Com um bloco na mão, o botão direito coloca o bloco contra o núcleo, como em qualquer outro bloco.

Todas as peças podem ser fabricadas: o navegador de itens mostra como. No Criativo, */vehicle spawn* lança um veículo pronto na sua frente: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* ou *airship*. */vehicle save <name>* salva o veículo mais próximo de você como um projeto, que */vehicle spawn <name>* lança novamente.

## As peças

| Peça | O que faz |
|---|---|
| Leme | O assento do piloto; a frente do veículo é para onde ele aponta |
| Motor | Fornece potência às hélices e rodas; mais motores, mais potência. Queima combustível |
| Hélice | Empurra na direção para onde aponta, no ar e quatro vezes mais forte na água; precisa de um motor |
| Roda | Roda no chão, com o eixo na direção para onde aponta; as que ficam à frente do meio esterçam. Coloque-as nos cantos da camada inferior: elas mantêm o casco um pouco acima do chão |
| Asa | Uma placa plana que gera sustentação e estabiliza quando o ar ou a água passa por ela |
| Flap | Uma asa que o piloto controla: profundor, aileron ou leme conforme a posição |
| Balão | Eleva no ar e mantém a altitude do veículo |
| Propulsor | Empurra com força na direção para onde aponta, sem precisar de motor; queima combustível duas vezes mais rápido |
| Giroscópio | Mantém o veículo nivelado e o gira em torno do eixo vertical |

Enquanto você segura uma peça, o veículo mais próximo mostra como vai se comportar: seu centro de massa (dourado), sua frente (branco), a direção em que cada hélice (verde) e propulsor (laranja) empurra, a sustentação de cada asa (azul) e cada roda.

## Combustível

Motores e propulsores queimam o mesmo que uma fornalha: [[Coal|carvão]], [[Charcoal|carvão vegetal]], tábuas, gravetos, balde de lava. Use um combustível em um motor ou propulsor (botão direito) para colocá-lo no tanque do veículo, que comporta vinte carvões; agache-se para colocar um bloco contra ele em vez disso. Um motor em potência máxima queima um carvão em 80 segundos, como uma fornalha; parado ou ancorado, o veículo não queima nada. Sem combustível, os motores e propulsores param; balões, asas e giroscópios não precisam de combustível. Um veículo lançado por */vehicle spawn* vem com o tanque cheio, e um veículo pilotado no Criativo não queima nada.

## Flutuação

Cada bloco pesa conforme seu material: tábuas flutuam, pedra e ferro afundam. O ar fechado pelo casco também conta: um porão cercado por paredes de todos os lados e aberto apenas em cima faz flutuar um casco pesado, até que um buraco no piso ou nas paredes deixe a água entrar.

## Barcos

Um barco pode ser construído com módulos de casco, cada um uma peça inteira de casco com 3, 5 ou 7 blocos de largura: uma proa, quantas seções você quiser, uma popa. Coloque o primeiro contra o lado de um [[AnchorWinch|molinete da âncora]], o núcleo do barco (usado de mão vazia, ele baixa ou levanta a âncora, como um núcleo de veículo), e cada um dos seguintes contra o anterior. No convés vão um [[HelmSeat|posto de pilotagem]], uma [[ShipWheel|roda do leme]] ou uma [[Wheelhouse|casa do leme]], todos virados para a frente, uma [[Cabin|cabine de convés]] e [[Lifeboat|botes salva-vidas]].

- Um [[OutboardMotor|motor de popa]], preso ao painel de popa, é um motor e uma hélice em um só: queima combustível e gira conforme você vira.
- Um conjunto de [[ShipScrew|hélice e leme]], sob a popa, empurra mais forte que uma hélice comum, mas precisa de motores; seu leme só vira o barco enquanto ele anda. Uma [[ShipFunnel|chaminé]] é um motor que vale por três.
- Um [[SailMast|mastro e vela grande]] não precisa de combustível: acelerar para a frente iça a vela, e o vento do mar leva o barco, melhor com vento de lado, um pouco menos com vento de popa, e nada direto contra o vento. O vento dá a volta devagar ao longo de alguns dias.
- Um [[Foresail|gurupés e velas de proa]], uma bujarrona e uma vela de estai, permite que todas as velas a bordo puxem mais perto do vento: um barco com ele aponta mais alto antes de ficar aproado e anda melhor à bolina.
- O vento aumenta na chuva e sopra mais forte nas tempestades. As velas são rizadas uma vez, depois outra, conforme ele aumenta: descem um pouco e empurram menos, de modo que um barco na tempestade navega com quase a mesma força que em uma boa brisa, e não vira.
- No leme de um barco a vela, a rosa dos ventos no canto mostra de onde vem o vento em relação à proa, a força dele, a mareação (popa rasa, largo, través, bolina folgada, bolina cerrada, aproado), quanto as velas puxam nela e os rizes tomados. A flâmula no topo do mastro tremula com o vento, e o vento risca a água ao seu redor, tanto mais quanto mais forte sopra.

Um corante usado em um casco, uma casa do leme, uma cabine de convés, uma chaminé ou um bote salva-vidas o pinta, um corante por módulo: os corantes azuis dão azul-marinho, branco e cinza-claro dão branco, vermelho, laranja, rosa e magenta dão vermelho, verde e lima dão verde, preto e cinza dão preto, e marrom ou amarelo trazem de volta a madeira envernizada. Os cascos recebem a cor no costado, com uma faixa na linha d'água que se destaca dela; as casas, nas paredes, com um acabamento que combina. A pintura do fundo, os conveses e os latões ficam como estão.

Sob o convés, um barco pode ter cômodos. Os cascos de 5 e 7 blocos de largura têm peças ocas: [[HollowHull|seções de porão]], uma [[HullBulkhead|antepara]] para fechar cada ponta de um porão e uma [[HullCompanion|escotilha com escada]], sempre aberta, por onde você desce e sobe. O porão tem 2 blocos de altura: ande nele, construa nele, ponha ali beliches, baús ou uma casa de máquinas. O ar que ele encerra faz o barco flutuar tão alto quanto um casco cheio, e a quilha lastrada embaixo mantém o barco aprumado. A água não entra pela escotilha, mas um buraco abaixo da linha d'água inunda o porão.

Em mar aberto, uma ondulação passa sob os barcos: eles sobem, descem e balançam com ela, um barco pequeno mais que um navio grande, e mais ainda na chuva e nas tempestades; lagoas e baías estreitas ficam calmas. Um barco em movimento levanta borrifos na proa e deixa uma esteira de espuma que se desfaz atrás dele. Você ouve a água bater no casco, e um casco de madeira ranger enquanto balança.

Os navios grandes são construídos com os cascos de 9 blocos de largura: uma [[GreatBow|proa de navio grande]], [[GreatHull|cascos de navio grande]] e uma [[GreatStern|popa de navio grande]]; e, sob o convés, [[GreatHollowHull|seções de porão de navio grande]], uma [[GreatBulkhead|antepara de navio grande]] e uma [[GreatCompanion|escotilha com escada de navio grande]], cujo porão tem 3 blocos de altura. Nos seus conveses:

- Um [[PassengerDeck|convés de cabines]], com sete blocos de largura e cinco de comprimento, se empilha sobre o teto do que está embaixo: dois ou três formam os conveses de um transatlântico. Uma [[ShipBridge|ponte de comando]] no topo é o leme, com as asas estendidas até os lados do navio.
- Um [[DeckCrane|guindaste de convés]]: use-o de mão vazia e ele iça o que o recipiente em terra mais próximo guarda (um baú no cais, a até 10 blocos de distância e 9 para baixo) para o recipiente a bordo mais próximo, tanto quanto couber; use-o agachado para levar a carga de volta à terra. A lança gira, o gancho desce para buscar a carga e a traz; ele fica ocupado por alguns segundos.
- Uma [[SternRamp|rampa de popa]] fica erguida na popa como uma porta. Use-a para baixá-la: a ponta desce até o cais ou a margem atrás, ou fica suspensa sobre a água. Suba por ela com um carro, pare no convés, e o carro viaja com o navio, aonde quer que ele navegue, até você sair com ele. Use a rampa de novo para erguê-la, se não houver nada no caminho.

O *ferry* e o *liner* são construídos assim: */vehicle spawn ferry*, */vehicle spawn liner*.

## No fundo do mar

Um submarino é construído com cascos resistentes, de 5 blocos de largura e 5 de profundidade: uma [[PressureBow|proa de submarino]], seções de [[PressureHull|casco resistente]], uma [[PressureStern|popa e hélice de submarino]] para fechar o conjunto e, entre elas, [[BallastTank|tanques de lastro]]. Cada seção contém uma sala de 3 blocos de largura e 2 de altura sobre um piso de baterias; seções ligadas pelas pontas a compartilham, e um tanque, a proa ou a popa a fecha. As [[PortholeHull|vigias]] deixam você olhar o mar lá fora, uma [[ConningTower|torre de comando]] traz a vela do submarino e a escotilha, e um [[HelmSeat|posto de pilotagem]] no piso da sala é o leme. O molinete, que é o núcleo, vai no convés.

- **Mergulhar.** No leme, Agachar enche os tanques de lastro: o barco fica mais pesado e desce. Pular os esvazia, e ele sobe. Solte os dois sob a superfície e ele mantém a profundidade: os tanques recebem ou soltam a água necessária, e os lemes de profundidade o seguram na altura em que você soltou. Na superfície, os tanques ficam como estão.
- **A escotilha.** Use a torre de comando para abrir ou fechar a escotilha, atrás da vela, sobre uma escada que desce até a sala. Ela não abre debaixo d'água, e os tanques não enchem enquanto ela está aberta: feche-a antes de mergulhar.
- **Respirar.** O ar da sala fechada fica lá: a tripulação respira a qualquer profundidade e vê o mar pelas vigias.
- **A hélice.** O motor elétrico da popa vale por três motores e queima o combustível do barco; o leme muda a direção.
- **O indicador.** No leme, a linha acima da barra de acesso rápido mostra a profundidade abaixo da superfície e quão cheios estão os tanques.
- Um [[Searchlight|holofote]] no convés lança um facho forte à frente enquanto o barco navega, debaixo d'água a qualquer hora e acima dela à noite. Use-o para apagá-lo ou acendê-lo.

Um [[DivingBell|sino de mergulho]] fica pendurado em um turco no painel de popa de um barco. Use-o para descer o sino no cabo até um bloco acima do fundo, 24 blocos no máximo, e de novo para içá-lo. O sino guarda seu ar a qualquer profundidade: nade para dentro dele para respirar, ou desça pelo cabo.

O *submarine* e o *tender*, que leva um sino de mergulho, são construídos assim: */vehicle spawn submarine*, */vehicle spawn tender*. No terreno de exposição, eles flutuam sobre uma fossa funda o bastante para mergulhar.

## O porto

Um porto é construído com [[QuayStone|pedra de cais]], com uma [[QuayEdge|borda de cais]] ao longo da água e [[Bollard|cabeços de amarração]] nela para amarrar os barcos.

- **Amarrar.** Use um [[MooringLine|cabo de amarração]] em um barco, onde você quer prendê-lo, depois em um cabeço ou em uma [[MooringBuoy|boia de amarração]] a até 24 blocos: uma corda os une. Ela fica frouxa enquanto o barco está quieto e, esticada, o segura contra o vento, a ondulação e os próprios motores. Use-o de novo no barco, ou use o cabeço de mão vazia, para soltar o cabo e recuperá-lo. Um barco aceita até oito cabos. Quebre o cabeço ou a boia, e os cabos presos ali se soltam e caem no lugar.
- **As boias** são colocadas na água: o flutuador delas acompanha a ondulação na superfície.
- Uma [[LighthouseLantern|lanterna de farol]] brilha o tempo todo e, à noite, varre o mar em volta com seu feixe.
- Uma [[Slipway|rampa de lançamento]] é um caminho de madeira engraxada: um barco sobre ela desliza no sentido em que ela foi colocada, afastando-se de quem a colocou, até sair pela ponta para a água.
- Um [[ShipGantry|pórtico de naves]] no alto de uma rampa de lançamento, ao lado do primeiro bloco dela ou um bloco acima, constrói apenas barcos, sobre a rampa, com o que você carrega e o que há nos baús ao lado dele (no Criativo, de graça), e depois os deixa deslizar até a água.

O terreno de exposição dos veículos tem um porto ao longo da sua bacia: um cais com barcos amarrados, uma boia, um farol na ponta e uma rampa de lançamento com seu pórtico.

## Ofícios do mar

O mar também dá sustento:

- Um [[TrawlWinch|pórtico de arrasto]] na popa, virado para a frente: use-o de mão vazia para largar a rede, e de novo para recolhê-la. Enquanto a rede segue atrás e o barco avança em mar aberto, sobre pelo menos 6 blocos de água, peixes do mar (bacalhau, cavala) entram nos baús e porões a bordo: tanto mais quanto mais rápido o barco arrasta e mais funda é a água. Ele não pega nada parado, em lagoas e rios ou sobre os baixios. O *trawler* leva um.
- Um [[CrabPot|covo]] usado sobre a água afunda até o fundo, e uma boia o marca. Sob pelo menos 3 blocos de água, ele se enche devagar de caranguejos e lagostas; use a boia para recolher a captura, e o covo continua no fundo, com isca nova. Peixes do mar, caranguejos e lagostas são cozidos em uma fornalha.
- Uma [[TradePost|capitania do porto]] é um baú que distribui contratos de entrega: a cada dia, ela se enche de [[CargoCrate|caixas de carga]] destinadas a outras capitanias a pelo menos 256 blocos, as mesmas para todos. Coloque-as na capitania de destino (a dica da caixa diz qual é): ela paga em moedas, tanto mais quanto mais longe. Uma rota precisa de duas capitanias, colocadas por jogadores.
- Um [[Lifeboat|bote salva-vidas]] usado de mão vazia é baixado ao lado do navio e vira uma lancha própria, com motor de popa e assento: pilote-o até a terra ou até outro navio, traga-o de volta ao costado e use os berços vazios para içá-lo a bordo de novo.

## Pilotando

Sente-se no leme com o botão direito e saia com **Sair do leme** (F).

| Tecla | No leme |
|---|---|
| Mover para frente, Mover para trás | Acelerador, para frente ou ré (mais lento) |
| Mover para a esquerda, Mover para a direita | Esterçar |
| Pular | Subir: ganhar altitude com balões, puxar o nariz com asas; em um carro, que não tem como subir, o freio |
| Agachar / voar para baixo | Afundar, mergulhar |

Enquanto você pilota, uma linha acima da barra de acesso rápido mostra a velocidade, a altitude e o combustível restante. Em terceira pessoa, a câmera acompanha o veículo inteiro.

Um carro cujas rodas não o sustentam — duas de um lado ou uma em cada ponta — apoia-se no casco: o casco arrasta no chão e o carro mal se move. A linha acima da barra de acesso rápido avisa sobre isso; coloque rodas nos quatro cantos.

Uma asa nivelada gera sustentação como se estivesse levemente inclinada para cima: um avião construído reto decola assim que ganha velocidade suficiente. Puxe para cima para subir antes.

## A bordo

Caminhe em um convés em movimento como se estivesse no chão: você se move junto, ele gira sob seus pés e sua visão gira com ele. Saia pela borda, ou deixe-o inclinar demais, e você volta ao mundo com a velocidade que o veículo tinha.

## Colisões

Quanto mais forte um veículo bate, mais dele se quebra, do ponto de impacto para dentro:

- **Um pouso ou esbarrão** não quebra nada.
- **Uma batida forte** danifica módulos: um [[IronIngot|lingote de ferro]] repara cada um.
- **Uma batida muito forte** arranca peças, começando pelas mais frágeis: vidro e lã antes de madeira, madeira antes de ferro. Elas ficam onde caem: desmonte-as como qualquer veículo, inclusive o que houver em seus baús.
- **Em velocidade máxima**, os módulos se estilhaçam em [[HullPlate|placas de casco]], quatro das quais fundem de volta em um lingote de ferro, e um tanque que ainda contenha propelente explode.

Quem está a bordo também se fere e não sobrevive à colisão mais forte. Pernas de pouso absorvem parte do impacto. Dois veículos que colidem dividem o impacto, e o mais leve sofre mais. No leme de uma nave, um alarme avisa quando frear. Um veículo partido ao meio continua como dois veículos, cada um com a velocidade que tinha.

Um veículo empurra para o lado quem estiver no caminho; acima de 6 blocos por segundo, também causa dano, tanto maior quanto maior a velocidade.

## Bom saber

- Um veículo para onde o mundo ao redor não está carregado e espera.
- Um veículo no mundo é salvo junto com ele, no lugar onde está.
