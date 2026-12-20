module: space
# Estações orbitais

Uma estação é uma base que gira ao redor da Terra. Construa-a no espaço aberto, bem acima do solo, com qualquer bloco do jogo; funde-a com um [[OrbitalCore|núcleo orbital]] e, a partir daí, ela percorre sua órbita com tudo o que há dentro, enquanto você vive a bordo. Veja [[guide:living-in-space|Viver no espaço]] para o ar e o traje.

## Fundar uma estação

1. Crie um [[OrbitalCore|núcleo orbital]] no solo: ferro, vidro e cobre.
2. Suba até o espaço aberto, além da Voûte e antes do anel de asteroides, e construa lá. Tudo o que você quiser na estação precisa tocar o núcleo, face a face, por meio de outros blocos: paredes, pisos, baús, máquinas.
3. Clique com o botão direito no núcleo. A tela **Fundar uma estação** pede um nome e uma órbita, e mostra para cada órbita quanto dura uma volta, qual é a velocidade da estação e quanto tempo de cada volta ela passa na sombra da Terra.
4. Pressione **Fundar**. Cada bloco ligado ao núcleo passa a fazer parte da estação, junto com o que os baús, fornalhas e baterias guardam. Você, os outros jogadores por perto e as naves ao lado seguem junto, na velocidade em que estavam: nada parece se mover, mas você agora está a bordo.

Uma estação comporta até 50.000 blocos, dentro de 256 blocos do seu núcleo em cada direção. Quando não puder ser fundada, a tela informa o motivo: perto demais do solo, perto demais do anel ou de um planeta, fora do espaço aberto ou grande demais.

## As três órbitas

- **Baixa**: um círculo ao redor da Terra passando pelo ponto onde você a fundou, próximo ao plano do equador. Quanto mais baixa a estação, mais curta é sua volta.
- **Polar**: um círculo pelo mesmo ponto que passa sobre os dois polos: ela vê a Terra inteira passar por baixo.
- **Fixa**: a estação gira junto com a Terra e permanece sobre o mesmo ponto do solo, em qualquer altitude. Sobre uma Terra que não gira, ela fica parada.

A parcela na sombra importa para os [[SolarPanel|painéis solares]]: uma estação na sombra da Terra não gera energia com eles. As baterias seguram a carga nesse período.

## Viver a bordo

Dentro de si mesma, uma estação funciona como o mundo comum: baús, fornalhas, plantações, energia, sinal e o modo Arquiteto funcionam como no solo. Nada tem peso e não há ar, como em todo o espaço aberto: vede as salas e encha-as de ar, use um traje do lado de fora e voe com uma mochila a jato. A Terra e o sol passam conforme a estação viaja: na maioria das órbitas, a Terra esconde o sol durante parte de cada volta.

Quebrar o núcleo não desfaz a estação: ela continua em sua órbita.

## Peso a bordo: o gerador de gravidade

Um [[GravityGenerator|gerador de gravidade]] dá a uma sala selada o peso do chão. Fabrique-o com ferro, cobre e uma [[Battery|bateria]], coloque-o numa parede da sala, com a face voltada para dentro, e alimente-o com energia.

- Seu peso puxa sempre para baixo, para onde quer que a estação vá: construa pisos, não paredes onde ficar de pé.
- Ele consome 2 kW para cada 1 000 células da sala. Mal alimentada, a sala pesa menos, na mesma proporção; sem energia, nada.
- A sala precisa estar selada: abra uma porta ou quebre uma parede, e ela não pesa mais nada até ser fechada de novo. Numa estação, uma sala pode ter até 32 768 células, oito vezes o que pode ter no chão ou no espaço aberto: um salão, um hangar.
- Um [[GravityCrystal|cristal de gravidade]] próximo ainda vence sobre ele. Jogadores, animais e itens soltos o sentem; o HUD mostra quanto você pesa onde é menos que no chão.

## Hangares

Um hangar deixa as naves entrarem e saírem sem perder o ar.

- Os **painéis de hangar** ([[HangarPanel|painel de hangar]]) formam a porta. Painéis unidos face a face são uma só porta, de qualquer tamanho, até 1 024 painéis. Um sinal em qualquer um deles, alavanca, botão ou fio, recolhe todos de uma vez: um painel recolhido é só uma moldura fina que jogadores, naves e o ar atravessam. Quando o sinal para, a porta volta, mas nunca sobre um jogador ou uma nave: ela espera o caminho ficar livre.
- As **cortinas de ar** ([[HangarCurtain|cortina de ar]]) seguram o ar. Ligue-as a uma rede elétrica como qualquer máquina: alimentado, cada bloco é uma lâmina de luz pálida que mantém o ar do cômodo, enquanto jogadores, naves e itens a atravessam. Sem energia, ou parada pelo sinal, uma cortina é só uma abertura. Cada bloco consome 100 W.

Coloque uma parede de cortinas logo atrás da porta: abra os painéis, e o hangar mantém o ar enquanto uma nave atravessa a cortina. Feche-os de novo antes que a energia acabe.

## O Fio

Uma estação fixa paira sobre o mesmo lugar do chão o dia todo: um cabo pode uni-los, o Fio, visto do chão, do espaço e da estação.

- Coloque uma [[OrbitalAnchor|âncora orbital]] dentro de uma estação fixa e uma [[GroundAnchor|âncora de solo]] no chão bem debaixo dela, a menos de 32 blocos do lugar sobre o qual ela paira. Qualquer uma pode vir primeiro: a segunda colocada estica o cabo, uma linha de luz do chão até a estação.
- A âncora de solo precisa do céu aberto: nenhum bloco acima dela até o topo do mundo, pois o cabo sobe reto pelo ar. Ela só segura no chão da Terra, nem no céu nem em outro mundo.
- Uma estação segura um só fio, e uma âncora de solo uma só estação. Uma estação que gira em torno da Terra não segura nenhum: seu cabo varreria o chão.
- Colocada onde nenhuma estação fixa paira, uma âncora de solo diz onde paira a mais próxima. Quebre qualquer âncora e o fio some até ser colocado de novo.
- A âncora orbital custa o cabo inteiro: um núcleo orbital, blocos de diamante e blocos de ferro.

Com o cabo esticado, ele transporta:

- Clique com o botão direito em qualquer âncora e uma cabine sobe o Fio até a estação, ou desce até o chão, em cerca de meio minuto, pelo céu e pelo espaço sem tela de carregamento. Os jogadores de pé sobre a âncora ou bem ao lado dela vão junto, até cinco por cabine.
- Ninguém desce no meio do caminho: a cabine segura você e lhe dá ar. Ela desacelera onde o céu dá lugar ao espaço e ao chegar, e todos são deixados de pé junto à âncora do outro lado, ou sobre ela se nada os segura ao lado, sem um arranhão.
- Uma [[ThreadDock|doca do Fio]] colocada encostada numa âncora (agache para colocar um bloco encostado nela) é um baú de duas partes. O que as duas fileiras de cima guardam segue pelo Fio, até 64 itens por segundo, para a última fileira das docas encostadas na âncora da outra ponta, onde fica: nada dessa fileira é mandado de volta. Enquanto a doca de lá estiver cheia, ou não houver nenhuma, a carga espera.

## Voltar

Saia da estação voando para fora dela, com uma mochila a jato ou uma nave, para longe o bastante dos seus blocos: você volta ao espaço aberto, ainda se movendo junto com a estação. De lá, desça para a Terra como em qualquer viagem espacial. Para voltar à estação, voe até ela como até uma nave: ao chegar perto, você está a bordo novamente.
