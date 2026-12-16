module: rustcraft:magic
# Runas

Runas de éter são tábuas de pedra entalhadas com um glifo brilhante. Equipe uma no espaço de acessório ativo do inventário e pressione a tecla de acessório (V) para lançar seu feitiço de passagem: um passo pelo ar, uma coluna de luz que ergue você ou uma ponte de luz sobre o vazio. Uma runa segurada na mão não faz nada: o botão direito a coloca no espaço ativo, se estiver livre. Uma runa é um acessório: ela nunca se desgasta e descansa um instante antes de poder ser lançada de novo, o que é mostrado no seu espaço ao lado da barra de acesso rápido.

## Fragmentos de éter

Toda runa, assim como o [[LightTether]], é feita de [[EtherShard|fragmentos de éter]]: quatro [[CrystalShard|fragmentos de cristal]] ao redor de uma [[Feather]] fazem dois. Fragmentos de cristal vêm de [[Glowcrystal]], nas cavernas de cristal.

{{recipe EtherShard}}

## As três runas

| Runa | O que faz | Descanso |
|---|---|---|
| [[EtherStepRune]] | Leva você 5 blocos na direção do seu olhar, em um piscar | 1,2 s |
| [[RisingColumnRune]] | Ergue uma coluna de luz aos seus pés por 6 segundos | 10 s |
| [[EtherBridgeRune]] | Coloca lajes de luz sob seus pés sobre o vazio por 5 segundos | 8 s |

### Runa do Passo de Éter

{{recipe EtherStepRune}}

- Você avança 5 blocos para onde olha, para cima e para baixo também, e mantém a velocidade que tinha: um passo durante uma queda continua caindo, um passo durante uma corrida continua correndo.
- Ele para antes de uma parede e nunca atravessa um portal. Contra uma parede, não é lançado e não entra em descanso.
- Segurar a tecla lança apenas uma vez: pressione de novo para o próximo passo.
- Um passo para baixo conta na altura da sua queda; um passo para cima não reduz nada dela.

### Runa da Coluna Ascendente

{{recipe RisingColumnRune}}

- A coluna fica onde você a lançou, com 2 blocos de raio e 20 de altura, por 6 segundos, e se desfaz em direção ao topo.
- Andar nela ergue você a cerca de 6 blocos por segundo. Agache-se para descer devagar. Uma queda dentro dela nunca machuca.
- Planar para dentro dela ergue você como uma corrente térmica e devolve às suas asas suas batidas.
- Qualquer um pode subir na sua coluna, não apenas você.

### Runa da Ponte de Éter

{{recipe EtherBridgeRune}}

- Por 5 segundos, onde quer que você ande sobre o vazio, uma laje de luz é colocada sob seus pés, na altura de onde você lançou a ponte: caminhe sobre uma ravina e ela sustenta você.
- Cada laje desaparece 3 segundos depois que você sai dela. Fique sobre ela e ela permanece.
- Um pulo pousa de volta na ponte; uma laje nunca é colocada dentro de um bloco, apenas no ar.
- Lajes não podem ser mineradas nem coletadas, e nenhum salvamento as guarda.

## O laço de luz

{{recipe LightTether}}

O [[ChainGrapple|gancho de corrente]] refeito em luz. Ele é equipado no espaço ativo, arremessado e usado da mesma forma, com a tecla de acessório (veja [[guide:controls|os controles]]), sob as mesmas regras, mas seu feixe alcança até **28 blocos** de distância, contra 18 da corrente. Ele puxa tão rápido quanto a corrente.

## Bom saber

- A coluna e a ponte ficam alinhadas ao "para cima" do mundo: sob a atração de um [[GravityCrystal|cristal de gravidade]] elas não são lançadas e não entram em descanso. O passo de éter funciona qualquer que seja a atração.
- Nenhuma runa é lançada enquanto você voa no Criativo.
- Servidores e os jogos da rede oficial podem desativar as runas: a regra *blinking* de */gamerule*, em [[guide:commands|comandos]]. Uma coluna ou uma ponte já lançada segue até o fim.
