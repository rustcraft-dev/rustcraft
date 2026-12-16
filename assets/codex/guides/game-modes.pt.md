# Modos de jogo

Um mundo é criado com um modo de jogo, uma dificuldade e um tipo de mundo, todos escolhidos na caixa **Novo mundo** da tela de Um jogador (Ctrl + N). O modo de jogo e a dificuldade podem ser alterados depois com um comando; o tipo de mundo não pode.

## Sobrevivência e Criativo

Há dois modos de jogo principais. Sobrevivência é o padrão.

|  | Sobrevivência | Criativo |
|---|---|---|
| Dano | Quedas, criaturas, fogo, lava, afogamento e fome machucam você | Nada machuca você |
| Fome e ar | A comida diminui, o ar acaba debaixo d'água | Nunca |
| Vida | Só se recupera enquanto a comida estiver em 18 ou mais | Recupera-se sozinha, 1 ponto a cada 4 s |
| Voo | Não | Sim, F ou pular duas vezes alterna; blocos param você como a pé |
| Itens | Minerados, fabricados, encontrados | Retirados do navegador de itens ao lado do inventário |
| Encantamento e bigorna | Custam níveis de experiência | Grátis |
| Arcos e bestas | Usam uma flecha ou virote por disparo | Não precisam de munição |
| Efeitos de criaturas | Veneno, lentidão e outros se aplicam | Nunca; poções ainda funcionam |
| Morte | Você derruba tudo o que carrega | Você não derruba nada |
| Conquistas | Desbloqueadas | Não desbloqueadas; apenas o tempo de jogo é contado |

No Criativo, o catálogo do navegador de itens fornece itens: um clique coloca uma pilha inteira no cursor, um clique direito coloca um item e Shift + clique coloca uma pilha inteira no seu inventário. Uma pilha solta de volta no catálogo é destruída. Trocar do Criativo para o Sobrevivência enquanto voa coloca você de volta no chão.

### Aventura

Um terceiro modo, Aventura, é o Sobrevivência no qual você não quebra nem coloca blocos: nada de baldes, fogo, arar ou plantar também. Portas, alavancas, botões e cadeiras continuam funcionando. É o modo dos mapas da rede oficial.

### Espectador

Um quarto modo, Espectador, permite explorar sem ser visto: você sempre voa, atravessa blocos, ninguém vê você e você não toca em nada. Você não quebra, coloca nem usa blocos, não golpeia nem é golpeado e não pega nada; criaturas ignoram você. **/spectator** ativa esse modo, e usá-lo de novo volta ao modo que você tinha antes.

### Trocando de modo

Digite **/gamemode creative**, **/gamemode survival** ou **/gamemode adventure** (ou **/gamemode spectator**) no chat (T). Isso altera apenas o seu próprio modo. Em um mundo de um jogador você sempre pode usá-lo; em um servidor, precisa de permissões de operador. Veja [[guide:commands|Comandos]].

O modo de cada jogador é salvo com ele. O modo escolhido para o mundo é aquele em que novos jogadores começam.

## Dificuldade

A dificuldade pertence ao mundo e vale para todos nele. Ela muda a força com que criaturas hostis golpeiam e se elas existem ou não. Normal é o padrão.

| Dificuldade | O que faz |
|---|---|
| Pacífico | Sem criaturas hostis. As que já estão no mundo são removidas. A Mãe das Brasas nunca desperta. |
| Fácil | Um golpe de *d* causa metade disso mais 1, arredondado para baixo, e nunca mais que *d*. |
| Normal | Os golpes causam seu dano total. |
| Difícil | Os golpes causam metade a mais de dano, arredondado para baixo. |

Em que se tornam os golpes de alguns hostis, em pontos de vida (você tem 20):

{{table game-modes.blows | Criatura | Fácil | Normal | Difícil}}

Hostis também batem mais forte quanto mais fundo você vai: veja [[guide:depths|As profundezas]]. Armadura reduz esses golpes (veja [[page:armour|Armadura]]). A dificuldade não muda quedas, fogo, afogamento ou fome.

Altere-a com **/difficulty peaceful**, **easy**, **normal** ou **hard**. No Pacífico, os hostis somem no próximo tick.

## Tipos de mundo

| Tipo | Como o mundo se parece |
|---|---|
| Padrão | Continentes, mares e todos os biomas em seu tamanho usual. |
| Biomas grandes | Biomas duas vezes maiores, e os continentes junto com eles. |
| Arquipélago | Ilhas espalhadas por um mar amplo. |
| Bioma único | Um único bioma em toda parte. |

Veja [[page:biomes|os biomas]] para cada um deles.

A caixa Novo mundo oferece Padrão, Biomas grandes e Arquipélago. Um mundo de bioma único é criado por um servidor dedicado, ao gerar o mundo:

**rustcraft-server --world-type single-biome --biome desert**

O bioma é indicado pela sua chave, como **plains**, **jungle** ou **ice_spikes**. As opções **--world-type**, **--game-mode** e **--difficulty** do servidor só se aplicam ao mundo que ele cria: um mundo existente mantém as próprias. Veja [[guide:multiplayer|Multijogador]].

O campo de semente da caixa Novo mundo aceita um número de 0 a 4294967295; deixado vazio, a semente é aleatória.

## Veja também

- [[guide:first-day|Seu primeiro dia]] no Sobrevivência
- [[guide:health|Vida e fome]]
- [[guide:controls|Controles]]
