# Gigantes

Três famílias de criaturas muito maiores do que qualquer outra, de 8 a 128 blocos: o [[mob:Titan]], o [[mob:EmberWyrm]] e o [[mob:Behemoth]]. Cada uma aparece em qualquer tamanho, a mesma criatura em escala, para que você possa ver qual tamanho funciona melhor. Um gigante transforma a terra por onde passa: os pés de um titã esmagam a floresta, o sopro de um wyrm a incendeia e a investida de um beemote abre uma estrada no meio dela. Por enquanto, eles nunca surgem sozinhos: alguém precisa trazê-los.

## Trazendo um gigante

- */giant titan*, */giant wyrm* ou */giant behemoth*, seguido de um tamanho em blocos se você quiser, traz um gigante a uma vez e meia o tamanho dele à sua frente, olhando para você; um wyrm surge no ar ali. Sem um tamanho, ele usa o tamanho do seu modelo. O tamanho fica entre 8 e 128.
- */giant kill* derruba o gigante mais próximo de você: ele cai e deixa o que normalmente deixa, como se tivesse sido derrotado.
- Esses são comandos de operador em um servidor; no modo um jogador você pode usá-los. Veja [[guide:commands|comandos]].
- No Criativo, cada família tem quatro ovos de invocação na aba Criaturas, do menor ao maior:

{{table giants.eggs | Gigante | Ovo | Tamanho | Vida}}

O tamanho de um titã ou de um beemote é a sua altura em pé; o de um wyrm, sua envergadura. A vida dele cresce mais rápido do que o tamanho: duas vezes maior, quase três vezes mais difícil de derrubar.

## Sentidos de longe

- Um gigante é visto tão longe quanto o terreno, e ainda mais longe conforme seu tamanho: ele aparece acima do horizonte dos chunks que você enxerga.
- Os passos dele fazem sua visão tremer, com mais força quanto maior ele for e mais perto você estiver. Você os ouve um instante depois de senti-los, pois o som leva tempo para chegar; a voz dele alcança até oito vezes o seu tamanho.
- Enquanto ele luta, os jogadores por perto veem a barra dele: nome, tamanho e vida.

## O que eles quebram

Um gigante passa por plantas, folhas e madeira, e quebra vidro e tudo o que quebra ao toque. A partir de 24 blocos, esmaga o solo também (terra, areia, cascalho); a partir de 48, a pedra, mas nunca rocha matriz, obsidiana nem o que guarda itens (baús, fornalhas). A partir de 40 blocos, suas pegadas afundam no chão. Nada que ele quebra deixa itens.

A regra *giant_breaking* do mundo (Regras avançadas, ou */gamerule giant_breaking false*) mantém o mundo intacto: os gigantes então não quebram nada, não incendeiam nada e não formam marcos de pedra, embora seus golpes continuem causando dano.

## O Titã de Pedra

Neutro: ele vaga longe e para para olhar ao redor. Volta-se contra quem o atacar ou ficar aos seus pés por 3 segundos, e ruge. Então escolhe o golpe conforme a sua distância:

- aos seus pés, ele **pisoteia**: ergue bem alto o pé e o bate no chão, abrindo uma cratera e lançando você para cima;
- um pouco mais longe, ele **varre** com o punho na altura do joelho, esmagando tudo no caminho e arremessando você para longe;
- mais longe ainda, ele **arremessa** uma rocha: arranca-a do chão à sua frente, deixando um buraco, e a rocha explode onde cai.

Cada golpe demora para vir, ainda mais quanto maior for o titã: observe o pé, o braço, as mãos no chão e saia do caminho. Derrotado, ele cai para a frente, achatando as árvores sob si, e seu corpo se torna um marco de pedra, um longo monte de pedra, pedregulho e cascalho coberto de grama, com minérios no coração: ferro, ouro a partir de 32 blocos e diamantes a partir de 64.

## O Wyrm das Brasas

Hostil: ele circula alto sobre o lugar onde foi trazido e caça qualquer jogador em Sobrevivência que se aproxime. Ele ruge e faz **voos rasantes**: mergulha para passar baixo sobre você e **cospe fogo** ao passar, um cone que incendeia as árvores e o chão e queima quem estiver nele, depois sobe e faz a volta para a próxima investida. O fogo então se espalha sozinho.

Após três investidas, ele **pousa** em um terreno elevado perto de você: a rajada de suas asas joga você para trás, ele morde se você estiver ao alcance, ruge e decola novamente. No chão é a hora de atacá-lo. Abaixo da metade da vida, ele volta mais cedo. Derrotado, ele cai do céu, abre uma cratera onde atinge o chão e achata as árvores onde repousa.

## O Beemote de Pedra

Territorial: ele pasta e trota. Volta-se contra quem o atacar ou chegar perto demais, e ruge, raspando o chão. Então **investe** em linha reta para onde você estava, muito mais rápido do que anda, abrindo uma estrada através de tudo o que seu tamanho consegue quebrar e jogando para cima e para longe quem encontrar.

Uma investida que bate no que ele não consegue quebrar, ou em uma subida íngreme demais, o **atordoa** por alguns segundos: é o seu momento de fraqueza, quando seus golpes causam o dobro de dano. Um beemote pequeno fica atordoado com um morro de terra; um maior, apenas com pedra ou um penhasco. Derrotado, ele cai de lado.

## O que eles deixam

Um gigante derrotado deixa ferro, além de ouro a partir de 32 blocos e diamantes a partir de 64, em maior quantidade quanto maior ele for, e muita experiência. Os jogadores perto dele quando ele cai contam como tendo-o derrotado. Um titã deixa também seu marco de pedra.

## Bom saber

- Um gigante não luta contra ninguém em um mundo Pacífico, nem contra um jogador no Criativo.
- Os golpes dele ficam mais fortes quanto maior ele for, mas nenhum golpe tira mais de 36 pontos de vida antes da dificuldade entrar na conta: um jogador com armadura completa sobrevive a um.
- Um gigante nunca desaparece sozinho. Quando o mundo é carregado novamente, ele esquece a luta e recomeça calmo.
