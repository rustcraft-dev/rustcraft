module: rustcraft:disasters
# Desastres naturais

Três desastres podem atingir o mundo: um tornado, uma erupção vulcânica e um tsunami. Eles destroem o terreno de verdade, e o que deixam permanece: uma cicatriz de árvores arrancadas, uma nova montanha, uma praia de areia terra adentro. Por enquanto, apenas um operador pode invocá-los, com */disaster*.

## Como invocar um

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: invoca um à sua frente. Um tornado se forma a cerca de 140 blocos de distância, um vulcão a cerca de 120.
- *[power]*: de 1 a 5, sendo 3 o padrão. A potência de um tornado é sua classificação, de EF1 a EF5.
- *[distance]*: quão longe à frente, em blocos.
- *[seconds]*: inicia o desastre já avançado nesse número de segundos, para ver um momento posterior imediatamente.
- */disaster list*: o que está em andamento, em que ponto está e a que distância.
- */disaster stop*: encerra todos os desastres imediatamente. A lava esfria, o mar volta ao seu nível e o que foi quebrado continua quebrado.

No máximo três ocorrem ao mesmo tempo. Uma barra no topo da tela mostra o nome do mais próximo. Um mundo sem o módulo de desastres recusa o comando.

## Cada um em cinco atos

Todo desastre passa por um presságio, uma ascensão, um auge, um declínio e uma cicatriz, seu rescaldo. O céu escurece sobre ele, o chão treme por perto e você o ouve chegar de longe.

## O tornado

- O presságio: as nuvens baixam e giram acima do lugar onde ele vai se formar.
- Ele toca o solo e segue de volta na direção de onde você o invocou, passando ao seu lado.
- O vento arranca o que alcança, começando pelo mais frágil: folhas, plantas e vidro, depois madeira e terra. Em EF4 e EF5 ele arranca pedra também. Ele raspa a grama do chão no seu caminho.
- O que ele arranca gira ao redor do funil e cai mais adiante, em pilhas de blocos.
- Ele puxa jogadores e criaturas para o núcleo e os arremessa para o alto. Fique fora do caminho dele.

## A erupção

- O presságio: o chão ribomba e fissuras de magma brilham onde o vulcão vai se erguer.
- Uma explosão abre a chaminé e arremessa blocos, e então a montanha cresce, de basalto e [[Cinder]], com uma cratera no topo.
- No auge, uma coluna de cinzas se eleva, raios caem dentro dela, bombas de magma chovem ao redor e rios de lava descem pelas encostas. A lava que alcança água vira obsidiana.
- Fluxos piroclásticos descem pelo cone: queimam as folhas, carbonizam os troncos em [[CharredLog|troncos carbonizados]], ateiam fogo ao que queima e queimam quem alcançarem.
- [[VolcanicAsh|Cinza vulcânica]] cai sobre a terra ao redor e se acumula nela.
- Na cicatriz, a lava endurece em basalto. A nova montanha permanece.

## O tsunami

- Precisa de mar aberto: pelo menos 6 blocos de profundidade por 32 blocos, a até 300 blocos de distância. Ele procura à sua frente primeiro e depois ao redor. Sem mar aberto, é recusado.
- O presságio: o mar recua. O fundo do mar fica exposto, com naufrágios e barcos na areia.
- Então a onda chega à costa. Ela sobe pelos vales, contorna colinas e quebra o que alcança: quanto mais rápida e profunda a água, mais ela destrói. A madeira flutua e é levada por ela.
- Na onda você nada e pode se afogar, e a correnteza o arrasta.
- A ressaca puxa a água de volta para o mar. Na cicatriz, a areia cobre o chão inundado e a água permanece nas depressões fundas o bastante para retê-la.

## O que eles poupam

- Rocha matriz e os blocos que nenhuma explosão quebra.
- Tudo, quando a regra *blast_breaking* está desativada: os desastres então não quebram nada, embora o vulcão ainda cresça.
- Baús e outros contêineres que eles quebram deixam cair o que guardavam.
