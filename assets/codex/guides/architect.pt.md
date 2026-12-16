# O modo Arquiteto

O modo Arquiteto molda o mundo em grandes traços: um piso, uma parede, uma caixa de pedra, uma cúpula de vidro, um buraco em uma colina, uma construção copiada e colocada novamente mais adiante. Ele é para **operadores** no modo **Criativo**: no modo um jogador, esse é você. Pressione **Tab** para ligá-lo e desligá-lo; um painel no canto superior esquerdo mostra suas configurações e teclas.

Enquanto está ligado, os botões do mouse desenham em vez de quebrar e colocar, e o alcance é longo: cerca de 128 blocos.

## Desenhando uma caixa

- **Clique com o botão direito duas vezes** constrói. O primeiro clique começa na face para a qual você mira; mova a mira e a caixa cresce sobre o plano dessa face, em verde; o segundo clique a coloca, com o bloco na sua mão.
- **Clique com o botão esquerdo duas vezes** escava, em vermelho: os blocos da caixa viram ar.
- **Alt e dois cliques** selecionam, em azul, sem mudar nada.
- Entre os dois cliques, a **roda do mouse** engrossa a caixa: para cima eleva uma construção ou aprofunda uma escavação, para baixo faz o inverso. Com **Ctrl** ela move 8 blocos por passo.
- O outro botão cancela o desenho.

Sob a mira, o tamanho da caixa e a contagem de blocos aparecem enquanto você desenha. Uma edição suporta no máximo 2.097.152 blocos: uma caixa maior aparece em vermelho e é recusada.

## A seleção

A última caixa desenhada é a seleção, contornada em azul. Mire em um dos lados dela e gire a roda do mouse: esse lado é empurrado para fora ou puxado para dentro, e uma cruz o marca. Depois, com **Alt** e uma letra:

- **Alt+F** preenche com o bloco na mão, **Alt+D** (ou **Delete**) limpa.
- **Alt+R** substitui, dentro dela, todo bloco igual ao que você mira pelo bloco na mão, ou por ar quando sua mão está vazia.
- **Alt+C** copia, **Alt+X** recorta, **Alt+V** cola: a cópia segue sua mira em laranja, a roda gira um quarto de volta por vez, um clique direito a coloca quantas vezes você quiser, e um clique esquerdo encerra a colagem.
- **Alt+E** empilha: cópias dela se alinham na direção em que você olha, a roda conta quantas (até 64) e um clique direito as coloca. Um muro mais longo, uma torre mais alta, uma fileira de pilares.
- **Alt+Q** esquece a seleção.

As letras são as que o seu teclado imprime: em um teclado AZERTY, **Alt+Z** é a tecla marcada Z.

## Formas, preenchimentos e máscaras

- **Alt+S** muda a forma desenhada na caixa: uma caixa, um cilindro em pé ou uma esfera. O desenho mostra seus anéis.
- **Alt+H** muda o preenchimento: sólido, oco (uma casca de um bloco de espessura), paredes (sem piso nem teto) ou arestas (uma armação).
- **Alt+M** muda a máscara: sobre tudo, apenas no ar (o que já existe permanece) ou apenas sobre blocos (o ar continua ar: uma colina revestida com outra pedra).
- **Alt+B** mistura todos os blocos da sua barra de acesso rápido, ao acaso, para um chão de pedra e cascalho ou uma parede de tijolos gastos.
- **Alt+A** escolhe se uma colagem coloca o ar dela também, esvaziando o que cobre (uma cópia exata, o padrão), ou deixa o que já está lá.

Escavar e limpar respeitam a forma, mas sempre esvaziam tudo dentro dela.

## Plantas

Uma planta é uma construção guardada em um arquivo seu, que você pode colocar em qualquer outro mundo: outro dos seus mundos ou um servidor onde você seja operador.

- Selecione a construção (**Alt** e dois cliques), depois **Alt+P** abre suas plantas. Digite um nome e pressione **Enter**: a seleção é salva como está, com os blocos virados como estão, incluindo ar. A área de transferência não muda.
- Em outro mundo, **Alt+P**, depois **Colocar** ao lado de uma planta: ela segue sua mira em laranja como uma colagem, a roda a gira e um clique direito a coloca quantas vezes você quiser. **Alt+Z** desfaz.
- Uma planta é um arquivo da pasta *blueprints* da pasta do jogo, com o nome dela como nome de arquivo: copie-o para compartilhar com um amigo, que o coloca na pasta dele. Ela também é um mapa salvo, que um pacote pode colocar a partir da pasta *maps*.
- Blocos que o mundo onde você a coloca não possui (os de um pacote ausente) ficam vazios, e o jogo diz quais são. Baús são colocados vazios, e nada além de blocos é mantido.

**Delete** pede confirmação antes de remover uma planta de vez.

## Desfazer e refazer

**Alt+Z** desfaz sua última edição, **Alt+Y** a refaz. O servidor guarda suas últimas 32 edições enquanto você fica no mundo; cada operador desfaz apenas as próprias. Uma edição grande é aplicada ao longo de alguns segundos: o painel mostra o progresso, e suas próximas ordens aguardam por ela.

## No bate-papo

- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape]* preenche a caixa entre dois cantos: *~* marca sua própria posição, *~3* três blocos a partir dela. *air* limpa. Exemplo: */fill ~ ~-1 ~ ~10 ~-1 ~10 stone*.
- */undo* e */redo* desfazem e refazem, como **Alt+Z** e **Alt+Y**.

Veja [[guide:commands|comandos]] para os outros.
