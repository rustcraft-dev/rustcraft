module: rustcraft:electricity
# Eletricidade

A eletricidade leva energia das máquinas que a produzem até as máquinas que a consomem. Queime combustível em um [[CombustionGenerator|gerador a combustão]], ou aproveite o sol, o vento, a água e as tempestades; passe [[PowerCable|cabos de energia]] até suas máquinas; guarde o excedente em [[Battery|baterias]]. Com ela, [[InductionFurnace|fornalhas de indução]] fundem sem combustível próprio, uma [[Drill|perfuratriz]] escava um poço até o fundo do mundo, e uma [[TeslaCoil|bobina de Tesla]] protege sua base à noite.

A potência é medida em watts (W): o que uma máquina produz ou consome por segundo. A energia é medida em joules (J): o que uma bateria armazena. Valores grandes usam prefixo: 1 kW é 1000 W, 1 kJ é 1000 J. Uma máquina de 1 kW que funciona por um segundo consome 1 kJ.

A maioria das máquinas usa uma [[CopperCoil|bobina de cobre]], feita com oito fios de cobre ao redor de uma barra de ferro.

{{recipe CopperCoil}}

## Redes

- Blocos elétricos que se tocam por uma face ficam conectados: cabo com cabo, cabo com máquina, máquina com máquina. Não há direção para errar.
- Todos os blocos conectados entre si formam uma rede. A cada instante, a rede distribui o que os produtores geram entre os consumidores.
- O sol, o vento e a água fornecem primeiro, de graça. Os geradores queimam combustível apenas para o restante e para carregar as baterias.
- O que os consumidores não usam carrega as baterias. Quando os produtores não dão conta, as baterias cobrem a diferença.
- Quando nem as baterias conseguem cobrir a demanda, cada consumidor recebe a mesma fração do que pede e trabalha na mesma proporção mais devagar: a rede está *com falta de energia*.
- A energia gratuita que nenhum consumidor usa e nenhuma bateria armazena é perdida: a turbina continua girando mesmo assim.
- Um cabo brilha enquanto sua rede transporta energia.
- Uma rede pode ser muito grande, mas não infinita: acima de 32.768 blocos, nada circula nela.
- Nada explode, pega fogo ou quebra por erro de ligação.

{{recipe PowerCable}}

## Produtores

### Gerador a combustão

[[CombustionGenerator]] (1,5 kW): queima qualquer combustível de fornalha. Abra-o (botão direito) e coloque o combustível no espaço dele, ou deixe um [[Funnel|funil]] ao lado alimentá-lo; um funil em cima não entrega nada. Cada combustível rende 20 J por tick que queimaria em uma fornalha: um [[Coal|carvão]] armazena 32 kJ, cerca de 21 segundos em potência máxima. O gerador queima apenas a energia que a rede consome, então um carvão funde tantos itens em uma fornalha de indução quanto em uma fornalha comum (8), só que mais rápido. Ele brilha e solta fumaça enquanto queima.

{{recipe CombustionGenerator}}

### Painel solar

[[SolarPanel]] (150 W): gera energia com a luz do dia: potência total ao meio-dia, menos de manhã e à tarde, nada à noite. A chuva reduz pela metade e a tempestade a um quarto. Precisa de céu aberto: nenhum bloco acima, nem mesmo vidro. Ele verifica o céu a cada 5 segundos. Seis painéis alimentam uma fornalha de indução ao meio-dia.

No [[guide:space|Vazio]], acima de y 1 500, o sol é mais forte: um painel que enxerga o céu gera o dobro da potência do meio-dia, 300 W, em qualquer clima, desde que nenhum planeta faça sombra. Mais perto do Sol gera mais, mais longe gera menos.

{{recipe SolarPanel}}

### Turbina eólica

[[WindTurbine]] (1,2 kW): gera energia com o vento, que aumenta com a altitude: nada no nível do mar (y 62) ou abaixo dele, potência total a 64 blocos acima do mar (y 126) ou mais alto, metade no meio do caminho. O clima define quanto ela recebe ali: 60% da potência em tempo limpo, 90% na chuva, 120% em tempestade. Rajadas lentas variam isso em 20% para cima ou para baixo ao longo de meio minuto.

Seu rotor gira na frente da face que olhava para você quando foi colocada: um disco de 3 blocos de raio, 7 blocos de largura sem os cantos, ao redor da célula diante dessa face. Mantenha esse disco livre de blocos e do disco de outra turbina: duas turbinas lado a lado precisam de 7 blocos entre si. Caso contrário, o rotor não gira: a turbina mostra apenas o cubo central, não gera nada e exibe *Bloqueada*. Ela verifica o disco a cada 2 segundos.

{{recipe WindTurbine}}

### Roda d'água

[[WaterWheel]] (até 1,28 kW): gera energia com água em movimento. Seu eixo aponta para onde você estava ao colocá-la, e a roda, de 3 blocos de diâmetro, fica perpendicular a esse eixo: suas pás mergulham nas 8 células ao redor do bloco da roda, no plano dela. Cada célula com água corrente vale um ponto, e cada célula com água caindo vale dois; água parada (fonte) não vale nada. Cada ponto gera 80 W, então água caindo nas oito células gera 1,28 kW. Ela verifica a água a cada 2 segundos.

{{recipe WaterWheel}}

### Para-raios

[[LightningRod]] (500 kJ por raio): captura raios. Durante uma tempestade, um raio que cairia a até 64 blocos de um para-raios com vista para o céu atinge o para-raios mais próximo (veja [[guide:weather|o clima]]). Seus 500 kJ vão imediatamente para as baterias da rede do para-raios, acima do limite de 2 kW que uma bateria normalmente aceita, até o que elas comportarem; o restante se perde. Um raio enche uma bateria e um quarto de outra: ligue o para-raios a duas delas. O para-raios brilha quente por 5 segundos após um raio. Um para-raios com um bloco acima, ou que receba sinal, não captura nada.

{{recipe LightningRod}}

## Armazenamento

[[Battery]] (400 kJ): recebe e fornece até 2 kW. A frente mostra o nível de carga em quatro barras. Cheia, alimenta uma fornalha de indução por cerca de 8 minutos. Se for quebrada, perde a carga.

{{recipe Battery}}

## Máquinas

### Fornalha de indução

[[InductionFurnace]] (800 W): uma fornalha sem combustível. Em potência máxima funde um item em 5 segundos por 4 kJ, duas vezes mais rápido que uma fornalha comum; com falta de energia, fica mais lenta. Sua interface é como a de uma fornalha, com um medidor de energia onde iria o combustível. Um funil acima a abastece e um funil abaixo a esvazia, como na fornalha; um funil ao lado não entrega nada. Ela brilha enquanto trabalha.

{{recipe InductionFurnace}}

### Perfuratriz

[[Drill]] (2 kW): escava a coluna de 3×3 abaixo dela, uma camada por vez, até o fundo do mundo. Em cada camada escava primeiro as oito células ao redor do centro, do norte no sentido horário, e depois o centro, onde coloca um tubo de perfuração antes de descer. Um bloco custa 1 kJ mais 1,5 kJ por ponto de dureza: terra 1,75 kJ, pedra 3,25 kJ, um segundo e meio em potência máxima. Uma camada de pedra leva cerca de 15 segundos.

O que ela escava vai para o recipiente em cima da perfuratriz, ou para um ao lado: norte, leste, sul e depois oeste. Sem recipiente por perto, cai em cima da perfuratriz. Quebre a perfuratriz e o tubo some junto; o tubo não tem item e não dropa nada.

Ela nunca escava uma camada que não consiga escavar por inteiro. Ela para e informa o motivo:

- quando todos os recipientes estão cheios: *Cheia*;
- ao encontrar água, lava ou um bloco submerso: *Inundada*;
- ao encontrar um bloco indestrutível, como rocha-mãe ou obsidiana: *Bloco indestrutível*;
- ao encontrar um bloco que guarda algo, como baú, fornalha ou máquina elétrica: *Atingiu um recipiente*;
- em um local onde explosões não podem quebrar blocos, como área protegida por mod, portal ou mundo sem dano de explosão a blocos: *Protegida*;
- no fundo do mundo: *Chegou ao fundo*.

Um operador pode proibir perfuratrizes: em um mundo com a regra *drilling* desativada (*/gamerule drilling false*), a perfuratriz não escava nada e não pede energia: *Proibida por regra*.

{{recipe Drill}}

### Bobina de Tesla

[[TeslaCoil]] (2 kW): protege uma base. Carrega uma reserva de 2 kJ em um segundo a partir do vazio. No máximo uma vez por segundo, quando carregada, atinge a criatura hostil mais próxima que enxergar a até 8 blocos do seu topo: um arco elétrico de 6 de dano (3 corações) e um pequeno empurrão, gastando a reserva. Nunca atinge jogadores, aldeões, criaturas domesticadas, chefes ou guardiões.

{{recipe TeslaCoil}}

## Levando energia longe

### Postes e linhas aéreas

Um [[PowerPole|poste de energia]] conduz energia como um cabo e sustenta linhas aéreas. Segure um [[WireSpool|carretel de fio]] e use-o em um poste e depois em outro: uma linha fica suspensa entre eles e une suas redes como se estivessem se tocando. Cada linha consome um carretel.

- Os dois postes podem ficar a até 32 blocos de distância, sem nada sólido no caminho da linha.
- Um poste suporta no máximo 4 linhas. Dois postes encostados já estão conectados.
- Use um carretel em dois postes ligados por uma linha para removê-la: você recupera o carretel.
- Quebre um poste e suas linhas caem, cada uma dropando seu carretel.
- Uma linha conduz energia enquanto os chunks de ambos os postes estiverem carregados.

{{recipe PowerPole}}

{{recipe WireSpool}}

### Disjuntores

Um [[Breaker|disjuntor]] conduz energia como um cabo enquanto está fechado. Use-o (botão direito) para abrir ou fechar. Um sinal o abre enquanto durar; ele fecha de novo quando o sinal some, a menos que você o tenha aberto à mão. Enquanto o sinal o mantém aberto, usá-lo apenas desfaz a abertura manual. Um disjuntor aberto não conecta nada: ele divide a rede em duas, e cada lado funciona por conta própria. Coloque um entre uma parte da base e o resto, e uma alavanca ao lado desliga essa parte.

{{recipe Breaker}}

## O sinal

A eletricidade e o sinal trabalham juntos:

- Um produtor ou máquina que recebe sinal para: o gerador para de queimar, o painel, a turbina ou a roda não geram nada, o para-raios não captura raios, a fornalha de indução para de fundir, a perfuratriz para de escavar, a bobina de Tesla para de carregar e atacar. Uma [[Lever|alavanca]] ao lado de um gerador o desliga.
- Um disjuntor que recebe sinal abre.
- Uma bateria não para. Um [[Gauge|medidor de sinal]] com uma bateria atrás lê o quanto ela está cheia, assim como lê um baú: 0 quando vazia, até 15 quando cheia.

## O multímetro

Segure um [[Multimeter|multímetro]] e mire em um bloco elétrico ao alcance: um cartão no canto superior direito mostra a leitura.

- A máquina: o que é, o que está fazendo, a potência que fornece (+) ou consome (-) e a energia que armazena.
- A rede: potência gerada, solicitada e entregue, energia armazenada em relação à capacidade das baterias, satisfação (a fração do solicitado que foi entregue) e quantos produtores, armazenamentos, consumidores e condutores existem.
- Um gráfico dos últimos 30 segundos: as barras do que foi gerado e as marcas do que foi solicitado.

{{recipe Multimeter}}

## A bordo

Um [[guide:vehicles|veículo]] tem redes próprias. Seus blocos elétricos que se tocam ficam conectados como no mundo e funcionam enquanto ele navega, roda ou voa: cabos, disjuntores, baterias, painéis solares, geradores a combustão e as peças abaixo. As redes de um veículo nunca se unem às do mundo nem às de outro veículo, mesmo quando seus cabos se tocam: apenas um plugue de nave leva energia através da fronteira, em sentido único, da base para a nave.

- Turbinas eólicas, rodas d'água, para-raios, perfuratrizes, bobinas de Tesla, fornalhas de indução, regeneradores de ar e tomadas de cais precisam do mundo ao redor: em um veículo não fazem nada e exibem *Não funciona em veículos*. Um carretel de fio também não estende linhas ali.
- Um painel solar a bordo precisa do céu acima dele, no veículo e no mundo. Ele gera menos conforme o veículo inclina e nada de cabeça para baixo; no Vazio, gera o dobro da potência do meio-dia em qualquer orientação, e nada na sombra de um planeta.
- Um [[CombustionGenerator|gerador a combustão]] a bordo queima do tanque do veículo — o combustível dos motores — e não de um espaço próprio: use um combustível nele (botão direito) e ele vai para o tanque, como em um motor. Enquanto o veículo é pilotado no Criativo, não queima nada.
- Baterias a bordo mantêm a carga quando o mundo é salvo, e uma bateria arrancada em uma colisão mantém a sua.
- Um veículo totalmente fora de chunks carregados fica parado, e suas redes também.

### Motor elétrico

[[ElectricMotor]] (1 kW): aciona hélices e rodas como um [[VehicleEngine|motor]], usando a energia a bordo em vez de combustível. Consome conforme a aceleração pede, até 1 kW, e nada parado ou enquanto o freio segura as rodas; em potência máxima impulsiona tão forte quanto um motor a combustão. Com falta de energia, impulsiona mais fraco na mesma proporção. Motores a combustão e motores elétricos somam potência: os a combustão fornecem primeiro, os elétricos completam. Uma hélice no Vazio, onde não há nada para empurrar, não consome nada.

{{recipe ElectricMotor}}

### Propulsor iônico

[[IonThruster]] (3 kW): empurra o veículo na direção oposta ao bocal usando apenas energia, com um terço da força de um [[VehicleThruster|propulsor]], sem queimar combustível nem ergol e sem precisar de ar: empurra tanto no Vazio quanto no chão. Consome de seus 3 kW conforme o acelerador pede; com falta de energia, empurra mais fraco. Por ser fraco, é feito para cruzeiro no Vazio sem gastar ergol, usando o sol dos painéis: deixe a decolagem para os [[RocketNozzle|bocais de foguete]]. Seu jato brilha em ciano enquanto empurra.

{{recipe IonThruster}}

### Plugue de nave e tomada de cais

Um [[ShipPlug|plugue de nave]] em um veículo o carrega a partir de uma [[ShoreSocket|tomada de cais]] instalada no mundo, em uma rede em terra: um cais, uma plataforma de pouso, uma estação.

- Coloque a tomada onde a nave estaciona, na rede em terra, e o plugue na nave de modo que sua frente encoste na tomada quando estiver atracada. Um plugue colocado contra um bloco aponta para fora dele; uma tomada aponta para você ao ser colocada.
- O plugue fica conectado enquanto o veículo está parado: ancorado ou abaixo de meio bloco por segundo. Depois de conectado, só desconecta acima de um bloco por segundo. Desconectado, exibe *Desconectado*.
- A energia vai em sentido único, da terra para a nave: a tomada puxa até 4 kW da rede em terra, e o plugue entrega às baterias e máquinas a bordo como um gerador, através de um buffer de 8 kJ. A bordo, ela entra depois do sol e antes de os geradores queimarem o tanque. Nada é criado nem perdido no caminho. Uma nave com as baterias cheias não puxa nada: a tomada exibe *Cheia*.
- Uma tomada alimenta um plugue. Suas frentes acendem, com um estalo, enquanto a energia flui. Desconectado, o plugue ainda entrega o que restar no buffer.

{{recipe ShipPlug}}

{{recipe ShoreSocket}}

### No leme

No leme de um veículo com baterias, a linha acima da barra de acesso rápido soma a carga de todas elas, ou avisa que estão vazias. Com motores elétricos ou propulsores iônicos a bordo, exibe *Pouca energia* quando eles recebem menos da metade do que pedem: as baterias estão acabando.

O [[Multimeter|multímetro]] lê os blocos de um veículo da mesma forma que os do mundo: mire em um ao alcance, a bordo ou ao lado dele.

## O que uma máquina informa

| Estado | Significado |
|---|---|
| Funcionando | Está ativa: um produtor fornece, uma máquina recebe tudo o que pede, um cabo ou disjuntor conduz energia. |
| Ociosa | Não tem o que fazer: nada para fundir, uma bobina de Tesla carregada e esperando, um produtor cuja energia ninguém precisa, uma bateria que não recebe nem fornece, um para-raios esperando raios. |
| Sem energia suficiente | Uma máquina que recebe menos do que pede e trabalha mais devagar na mesma proporção. |
| Parada pelo sinal | Está recebendo sinal. |
| Sem combustível | Um gerador sem nada para queimar. |
| Sem céu | Um painel solar ou para-raios com um bloco acima. |
| Noite | Um painel solar durante a noite. |
| Sem vento | Uma turbina eólica no nível do mar ou abaixo. |
| Bloqueada | Uma turbina eólica cujo disco tem um bloco ou o disco de outra turbina. |
| Sem água | Uma roda d'água sem água corrente ou caindo ao redor do eixo. |
| Cheia | Uma bateria na capacidade máxima; uma perfuratriz com recipientes cheios; um [[AirRegenerator|regenerador de ar]] cuja sala está cheia de ar; uma [[ShoreSocket|tomada de cais]] cuja nave não puxa mais. |
| Inundada | Uma perfuratriz que atingiu água, lava ou um bloco submerso. |
| Bloco indestrutível | Uma perfuratriz que atingiu um bloco que nada quebra. |
| Atingiu um recipiente | Uma perfuratriz que atingiu um bloco que guarda algo. |
| Protegida | Uma perfuratriz que atingiu um local onde explosões não quebram blocos. |
| Chegou ao fundo | Uma perfuratriz no fundo do mundo. |
| Carregando | Uma bateria recebendo energia. |
| Descarregando | Uma bateria fornecendo energia. |
| Aberto | Um disjuntor aberto. |
| Não conectado | Não toca nenhum outro bloco elétrico. |
| Rede grande demais | A rede passou do limite: nada circula. |
| Não funciona em veículos | Uma turbina eólica, roda d'água, para-raios, perfuratriz, bobina de Tesla, fornalha de indução, regenerador de ar ou tomada de cais em um veículo: precisa do mundo ao redor e não faz nada ali. |
| Proibida por regra | Uma perfuratriz em um mundo com a regra *drilling* desativada. |
| Não vedado | Um [[AirRegenerator|regenerador de ar]] que não sopra para uma sala vedada: emparedado, a céu aberto ou em uma sala com buraco. Não pede energia. |
| Apenas em veículos | Um [[ShipPlug|plugue de nave]], [[ElectricMotor|motor elétrico]] ou [[IonThruster|propulsor iônico]] no mundo: funciona apenas em veículos e não faz nada aqui. |
| Desconectado | Um [[ShipPlug|plugue de nave]] cuja frente não encosta em nenhuma [[ShoreSocket|tomada de cais]], ou uma tomada sem plugue encostado. Um plugue só conecta enquanto o veículo está parado: ancorado ou quase imóvel. |

## Bom saber

- Apenas os blocos em chunks carregados participam: uma rede que se estende para um chunk não carregado funciona sem o que está lá.
- Água corrente e lava nunca levam embora um bloco elétrico nem o tubo de uma perfuratriz: param contra eles como contra uma parede.
