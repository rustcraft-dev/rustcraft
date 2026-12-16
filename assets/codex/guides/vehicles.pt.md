# Veículos

Barcos, carros, aviões e dirigíveis são construídos bloco a bloco e movidos pela física: um veículo flutua na água que seu casco desloca, roda sobre suas rodas, voa com suas asas. Qualquer bloco pode entrar na construção; algumas peças fazem o veículo se mover.

## Construindo um veículo

1. Coloque um [[VehicleCore|núcleo de veículo]] onde você quiser começar: ele sai da grade do mundo e se torna um veículo de um bloco, ancorado, para não cair enquanto você constrói.
2. Coloque blocos contra ele e contra os blocos já presos a ele: eles pertencem ao veículo, não ao mundo. Quebre-os como qualquer bloco.
3. Coloque um leme onde o piloto senta: ele aponta para a frente do veículo.
4. Use o núcleo (botão direito) com a mão vazia ou uma ferramenta para levantar a âncora: o veículo cai, flutua ou roda. Use-o novamente para baixar a âncora onde estiver. Você ouve a corrente, e uma linha acima da barra de acesso rápido informa o estado atual. Com um bloco na mão, o botão direito coloca o bloco contra o núcleo, como em qualquer outro bloco.

Todas as peças podem ser fabricadas: o navegador de itens mostra como. No Criativo, */vehicle spawn* lança um veículo pronto na sua frente: *raft*, *motorboat*, *buggy*, *biplane* ou *airship*. */vehicle save <name>* salva o veículo mais próximo de você como um projeto, que */vehicle spawn <name>* lança novamente.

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
- **Uma batida forte** danifica módulos: uma [[IronIngot|barra de ferro]] repara cada um.
- **Uma batida muito forte** arranca peças, começando pelas mais frágeis: vidro e lã antes de madeira, madeira antes de ferro. Elas ficam onde caem: desmonte-as como qualquer veículo, inclusive o que houver em seus baús.
- **Em velocidade máxima**, os módulos se estilhaçam em [[HullPlate|placas de casco]], quatro das quais fundem de volta em uma barra de ferro, e um tanque que ainda contenha ergol explode.

Quem está a bordo também se fere e não sobrevive à colisão mais forte. Pernas de pouso absorvem parte do impacto. Dois veículos que colidem dividem o impacto, e o mais leve sofre mais. No leme de uma nave, um alarme avisa quando frear. Um veículo partido ao meio continua como dois veículos, cada um com a velocidade que tinha.

Um veículo empurra para o lado quem estiver no caminho; acima de 6 blocos por segundo, também causa dano, tanto maior quanto maior a velocidade.

## Bom saber

- Um veículo para onde o mundo ao redor não está carregado e espera.
- Um veículo no mundo é salvo junto com ele, no lugar onde está.
