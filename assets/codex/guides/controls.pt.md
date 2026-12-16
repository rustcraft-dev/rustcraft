# Controles

Rustcraft é jogado com teclado e mouse. Todas as teclas abaixo são padrões: todas, exceto Esc, podem ser alteradas nas configurações, e cada ação pode ter duas teclas.

## Mouse

| Botão | O que faz |
|---|---|
| Botão esquerdo | Quebra o bloco que você mira (mantenha pressionado) ou golpeia uma criatura. Mantido pressionado, golpeia de novo assim que a arma recarregar. |
| Botão direito | Usar: coloca um bloco, abre um baú, fornalha ou [[CraftingTable]], come, conversa com um aldeão, puxa um [[Bow]], ergue um [[Shield]], pendura-se em uma tirolesa, monta um cavalo, um barco ou uma serpe domada, alimenta uma serpe, senta em uma cadeira. |
| Shift esquerdo + botão direito | Coloca um bloco encostado em um baú, fornalha ou outro bloco que você poderia abrir, em vez de abri-lo. No seu próprio [[mob:Donkey]] ou [[mob:Mule]], abre o baú nas costas dele. |
| Roda do mouse | Escolhe o próximo espaço ou o espaço anterior da barra de acesso rápido. Dá a volta do último espaço para o primeiro. |

## Teclas

### Movimento

| Ação | Tecla padrão |
|---|---|
| Mover para frente | W ou Seta para cima |
| Mover para trás | S ou Seta para baixo |
| Mover para a esquerda | A ou Seta para a esquerda |
| Mover para a direita | D ou Seta para a direita |
| Pular | Espaço |
| Correr | Ctrl esquerdo |
| Deslizar / rolar | Z |
| Alternar voo | F, ou pular duas vezes |
| Voar para cima | Espaço |
| Agachar / voar para baixo | Shift esquerdo |
| Usar acessório | V |
| Deixar o leme | F |
| Roda de magias | R |

### Interface

| Ação | Tecla padrão |
|---|---|
| Pausar | Esc |
| Inventário | E |
| Soltar item | Q |
| Trocar de mão | X |
| Chat | T |
| Contador de FPS | F8 |
| Mapa | M |
| Aproximar o mapa | = |
| Afastar o mapa | - |

### Visão

| Ação | Tecla padrão |
|---|---|
| Visão da câmera | F5 |
| Zoom | C |
| Diminuir distância de renderização | O |
| Aumentar distância de renderização | P |

### Depuração

| Ação | Tecla padrão |
|---|---|
| Sobreposição de depuração | F3 |
| Bordas de chunk | F4 |
| Contorno de bloco | F6 |
| Depuração de raycast | F7 |
| Recarregar chunks | F10 |

### O que algumas delas fazem

- **Correr**: pressione enquanto anda para frente, ou toque duas vezes rápido na tecla de mover para frente; a corrida dura enquanto você continuar avançando. Você não pode correr com 6 de comida ou menos.
- **Pular** (Espaço) ainda funciona um décimo de segundo depois que você sai de uma borda, e um pulo pressionado logo antes de aterrissar pula assim que você toca o chão. Usando as [[CramponSoles]], pressionado no ar contra uma parede, ele **impulsiona** você para cima e para longe dela, duas vezes antes de tocar o chão novamente. Usando as [[GripGloves]], corra ou pule em direção a uma borda de um ou dois blocos de altura com espaço em cima, e você **escala** até ela sozinho, mantendo parte da velocidade. Usando a [[Elytra]] nas costas, pressionado durante a queda ele a abre, e pressionado enquanto plana ele **bate as asas**, para cima e para frente, três vezes antes de pousar ou pegar uma térmica (veja [[Elytra]]). As [[StormWings]] batem as asas do mesmo jeito; as [[VeilWings]] não batem: segure Pular enquanto plana com elas para **pairar**, por três segundos antes de pousar.
- **Agachar** (Shift esquerdo): você anda devagar e não pode cair de uma borda, mesmo pressionado durante uma corrida. A mesma tecla mergulha na água, voa para baixo no Criativo, desmonta de um cavalo ou barco e levanta você de uma cadeira. No leme de um [[guide:vehicles|veículo]] ou navio ela desce, e **Deixar o leme** (F) tira você de lá. Planando com as [[StormWings]] com carga cheia, ela **avança em disparada** reto para onde você olha.
- **Deslizar / rolar** (Z): usando as [[KneePads]], pressionado bem na hora em que você cai de uma queda que causa dano, ele faz você **rolar** para frente: a queda machuca metade do normal e você sai correndo mais rápido que uma corrida normal. Usando as [[SlideGreaves]], pressionado enquanto corre, ele **desliza**: abaixado, você mantém a velocidade por cerca de um segundo, e mais tempo descendo uma ladeira, até soltar, agachar ou desacelerar para caminhada; diferente de agachar, um deslize pode levar você para fora de uma borda. Pule durante um deslize para um **salto longo**, um décimo mais rápido. No chão com uma arma corpo a corpo na mão e sem deslize para iniciar, ele **esquiva**: um passo rápido para o lado, veja [[guide:combat|combate]].
- **Usar acessório** (V) usa o que você equipa no espaço de acessório ativo do inventário, mostrado ao lado da barra de acesso rápido com a tecla dele: um gancho ou uma runa. Um gancho, uma runa ou as picaretas de gelo segurados na mão não fazem nada; o botão direito coloca um deles no espaço correspondente, se esse espaço estiver livre.
- **Gancho com corrente**: usando um [[ChainGrapple]] no espaço ativo, Usar acessório lança o gancho na direção em que você olha; ele se prende ao primeiro bloco sólido em até 18 blocos (ou, se o seu olhar não atingir nada, no ponto mais próximo logo ao lado), e uma marca com a distância aparece no ponto onde ele se prenderia. O gancho segura sozinho e você balança embaixo dele. Segure a tecla e a corrente puxa você; solte a tecla e a corrente mantém você onde está. Mover para frente, esquerda e direita empurram o balanço nessa direção, Mover para trás acalma o balanço e Agachar solta mais corrente. Pular solta o gancho, com um pequeno salto, e você segue voando com a velocidade do balanço, podendo abrir suas asas dali. O [[LightTether]], seu nível superior, segue as mesmas regras e alcança 28 blocos.
- **Runas**: usando uma runa de éter no espaço ativo, Usar acessório a conjura, e o espaço ao lado da barra de acesso rápido mostra o tempo de recarga: a [[EtherStepRune]] avança você 5 blocos na direção em que olha, a [[RisingColumnRune]] ergue uma coluna de luz que levanta você, e a [[EtherBridgeRune]] cria lajes de luz sob seus pés sobre o vazio. Veja [[guide:runes|as runas]].
- **Picaretas de gelo**: usando as [[IceAxe|picaretas de gelo]] em um espaço de acessório passivo, no ar, segure Pular e pressione contra qualquer parede para cravar nela e escalar: Mover para frente sobe, Mover para trás desce, Mover para a esquerda e para a direita deslocam ao longo dela, Agachar (ou nenhuma tecla) mantém você pendurado parado, e Pular impulsiona você para longe. Escalar consome seu vigor, a barra acima da direita da barra de acesso rápido, que só se recupera no chão; sem vigor, você escorrega e depois solta. Veja [[guide:ice-axes|as picaretas de gelo]].
- **Serpes**: no Abismo, alimente uma serpe com três frutas-lanterna e ela será sua; o botão direito então monta nela. Mover para frente a faz voar para onde você olha, para cima ou para baixo, Pular bate as asas, Agachar a faz descer e, no chão, faz você desmontar. Veja [[guide:wyverns|as serpes]].
- **Tirolesa**: um [[ZiplineCable]] usado em um [[ZiplinePost]] e depois em outro poste a até 48 blocos de distância e à vista do topo dele estica um cabo entre os dois. Embaixo de um cabo, o botão direito pendura você nele: você desliza pelo próprio peso, mais rápido descendo, mais devagar subindo, até parar e deslizar de volta; um cabo nivelado mantém você parado. Mover para frente e para trás puxam você ao longo dele com as mãos, na direção em que você olha. Pular ou Agachar solta com a velocidade do deslize, direto para um voo planado ou um gancho. Você para nos postes e se solta quando um poste é quebrado.
- **Cogumelo saltador**: pouse no chapéu vermelho de um cogumelo gigante da selva, um [[BounceMushroomCap]], e ele lança você cerca de 14 blocos para cima, mais alto quanto maior a queda, mantendo sua velocidade horizontal; a queda nunca causa dano. Pular em um chapéu também quica, assim como planar. Segure Agachar ao pousar para ficar nele.
- **Rios de vento**: lá no alto do céu, perto das nuvens, longos tubos de vento fluem pelo mundo, desenhados como rastros correndo por eles. Plane para dentro de um e ele carrega você a cerca de 18 blocos por segundo, sustentando seu peso e mantendo você perto do centro; você ouve o rugido dele enquanto está dentro. Eles são iguais em todo mundo da mesma semente, e não existem nos mapas da rede oficial.
- **Impulso**: a velocidade obtida de um voo planado, um portal, um golpe, um rolamento ou um balanço é mantida no ar e ao pousar. O chão a traz de volta à velocidade de corrida em cerca de um segundo, mais rápido se você andar contra ela; na velocidade de caminhada nada desliza.
- Servidores e os jogos da rede oficial podem desativar movimentos: veja */gamerule* em [[guide:commands|comandos]].
- **Alternar voo** (F) só funciona no [[guide:game-modes|Criativo]]; tocar Pular duas vezes rápido também alterna, como no Minecraft. Espaço tanto pula quanto voa para cima: as duas ações compartilham a tecla de propósito.
- **Trocar de mão** (X) troca o que você segura com a mão secundária, a esquerda: segure uma tocha ali enquanto minera e clique com o botão direito com a picareta para colocá-la. Com o inventário aberto, X sobre um espaço troca esse espaço com a mão secundária.
- **Soltar item** (Q) joga fora um item do que você segura; com Ctrl, a pilha inteira.
- **Visão da câmera** (F5) alterna de primeira pessoa para terceira pessoa atrás de você, depois na sua frente e volta para primeira pessoa.
- **Zoom** (C) aproxima a visão enquanto você segura a tecla.
- **Chat** (T) também é onde os comandos são digitados, após uma /. Enquanto você digita um comando, Tab aceita a sugestão mostrada e as setas para cima e para baixo escolhem outra. Veja [[guide:commands|Comandos]].
- **Pausar** (Esc) abre o menu do jogo: configurações, seu progresso e conquistas, salvar e sair.

## Barra de acesso rápido

A barra de acesso rápido é a fileira de 9 espaços na parte inferior da tela. O que estiver no espaço selecionado é o que você usa. As teclas numéricas de 1 a 9 escolhem um espaço, e a roda do mouse percorre todos eles. O nome do item aparece acima da barra de acesso rápido por um instante quando você muda de espaço. As teclas numéricas são fixas: não podem ser remapeadas.

Seu inventário tem 36 espaços ao todo: os 9 da barra de acesso rápido e mais 27 acima deles.

## No inventário

| Gesto | O que faz |
|---|---|
| Clique esquerdo | Pega ou larga uma pilha inteira. |
| Clique direito | Pega metade de uma pilha (arredondado para cima) ou larga um item da pilha que você segura. |
| Arrastar uma pilha segurada sobre espaços | Com o botão esquerdo, distribui igualmente; com o botão direito, coloca um item em cada espaço. |
| Clique duplo | Junta todas as pilhas daquele item no cursor. Com Shift, move todas elas. |
| Shift + clique | Move a pilha para a outra parte do inventário ou para o espaço de armadura adequado. Em um resultado de fabricação, fabrica o máximo possível. |
| 1-9 sobre um espaço | Troca com aquele espaço da barra de acesso rápido. Sobre um resultado de fabricação, fabrica direto para aquele espaço. |
| Q sobre um espaço | Joga fora um item; Ctrl + Q joga fora a pilha inteira. |
| Clicar fora do painel segurando uma pilha | Com o botão esquerdo, joga a pilha fora; com o botão direito, um item. |

Os **Ajustes de inventário**, ativados por padrão, adicionam dois gestos: Shift + arrastar move cada pilha por onde você passar, e girar a roda do mouse sobre uma pilha move os itens um por vez. Eles podem ser desativados na aba Controles.

O navegador de itens ao lado do inventário tem suas próprias teclas sobre um item: R mostra suas receitas, U seus usos, A o adiciona aos favoritos e Ctrl + clique preenche a grade de fabricação com a receita dele. Em uma janela estreita, o navegador vira uma gaveta que B abre e fecha.

## O navegador de itens

| Tecla | O que faz |
|---|---|
| / ou Ctrl + F, com inventário aberto | Pesquisa os itens. Seta para baixo vai para o primeiro resultado, Enter age sobre ele (Shift + Enter: como Shift + clique), Esc limpa ou sai da pesquisa. |
| R, U sobre qualquer espaço de item | Suas receitas, seus usos. No navegador no Sobrevivência, clique esquerdo mostra as receitas e clique direito mostra os usos. Esc volta. |
| A sobre qualquer espaço de item | Adiciona ou remove o item dos favoritos. |
| + Preencher grade | Preenche a grade de fabricação com a receita mostrada (Shift: o máximo de vezes possível), ou coloca o fantasma de uma receita para a qual faltam ingredientes. |
| B | Abre ou fecha a gaveta do navegador em uma janela pequena. |

No Criativo, um clique esquerdo em um item pega uma pilha, um clique direito pega mais um, Shift + clique coloca uma pilha no inventário e um clique esquerdo na lista ou na lixeira destrói a pilha que você segura.

## Sem o mouse no inventário

As setas movem entre os espaços, Enter pega ou coloca uma pilha, Espaço pega metade ou coloca um, e Shift + Enter move a pilha entre a mochila e a barra de acesso rápido.

## Chat, diário e mapa

| Tecla | O que faz |
|---|---|
| T | Abre o chat. / abre já com a barra digitada. |
| Enter, Esc | Enviar, fechar. |
| Seta para cima, Seta para baixo no chat | Recupera as mensagens que você enviou. |
| Page Up, Page Down, roda do mouse | Rola o chat. |
| F1 | Abre ou fecha o Diário: seu progresso, o Códice, o mapa e as regras do mundo. |
| M | Abre ou fecha o mapa do mundo, uma aba do Diário. = e -, ou a roda do mouse, dão zoom; arraste para movê-lo; Espaço centraliza em você. |

O minimapa é mostrado ou ocultado em Configurações > Interface.

## Em tela sensível ao toque

Os controles de toque aparecem no primeiro toque e somem na primeira tecla ou botão do mouse. Configurações > Controles então mostra os ajustes deles no lugar das teclas.

| Ação | Dedos |
|---|---|
| Andar | Polegar esquerdo, em qualquer lugar à esquerda: quanto mais longe empurrar, mais rápido. |
| Correr | Empurre além do anel; puxe de volta para andar. |
| Subir um bloco | Ande contra ele (Configurações > Controles > Subir blocos) ou Pular. |
| Olhar | Arraste na direita, ou a partir de Quebrar, Usar e Pular enquanto estão pressionados. |
| Quebrar, golpear | Segure Quebrar (Golpear com uma arma), ou mantenha um dedo parado no mundo. |
| Usar, colocar, falar | Usar (ele diz o que faz), ou um toque no mundo. |
| Selecionar um espaço | Toque nele. |
| Soltar um item, a pilha | Toque, ou segure, Soltar, em Mais. |
| Zoom | Afaste dois dedos na direita, ou Zoom em Mais. |
| Abrir o mapa | Toque no minimapa. |
| Mover uma pilha para o baú, mochila ou barra de acesso rápido | Mover e depois toque na pilha. |
| Metade de uma pilha | Segure um dedo sobre ela. |

A mira é a Mira central por padrão: cada toque age sobre o que está no meio da tela. Com Dedo, um toque quebra ou coloca no bloco sob o dedo, com uma ferramenta, um bloco ou a mão vazia; uma arma mantém a mira central, assim como todos nos jogos contra outros jogadores.

## Alterando uma tecla

Abra **Configurações** pelo menu principal ou pelo menu do jogo (Esc) e vá para a aba **Controles**. As ações são listadas em quatro grupos — Movimento, Interface, Visão e Depuração — cada uma com uma tecla **Primária** e uma **Secundária**.

1. Clique em um espaço de tecla, ou selecione-o e pressione Enter ou Espaço. Ele mostra "Pressione uma tecla...".
2. Pressione a nova tecla. Esc cancela. Shift, Ctrl e Alt também podem ser atribuídos.
3. Para limpar um espaço, clique com o botão direito nele ou pressione Delete ou Backspace sobre ele.

As alterações são salvas na hora. Uma tecla atribuída a duas ações é permitida, mas ambas as linhas a mostram em vermelho com um aviso, assim como uma tecla que também seleciona um espaço da barra de acesso rápido. O campo de busca no topo (Ctrl + F) encontra ações por nome, grupo ou tecla. **Restaurar padrões**, ao lado de Voltar, devolve as teclas padrão a todas as ações após sua confirmação.

A mesma aba traz o controle deslizante de **Sensibilidade do mouse** e a opção **Ajustes de inventário**. Os botões do mouse não podem ser remapeados.

## Veja também

- [[guide:first-day|Seu primeiro dia]]
- [[guide:combat|Combate]]: golpes, recarga, acertos críticos e escudos.
- [[guide:commands|Comandos]]
