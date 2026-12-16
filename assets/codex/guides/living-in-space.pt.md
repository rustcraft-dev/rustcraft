module: space
# Vivendo no espaço

Lá em cima, na [[guide:space|Voûte e no Vazio]], não há ar para respirar. Com um traje espacial, um foguete próprio e uma sala vedada, um jogador no Sobrevivência pode subir, pousar na Pâle e permanecer lá. Nada disso altera o mundo abaixo de y 1 000.

## O ar

O ar fica rarefeito conforme seu peso diminui. Um pouco acima de y 1 000, já é rarefeito demais para respirar: sua barra de ar se esgota como debaixo d'água e você começa a sufocar. Acontece o mesmo no Vazio e na Pâle, que não tem ar próprio. Volte para baixo do ar rarefeito e você respira de novo. No Criativo, o ar nunca acaba.

## O traje espacial

Vista as quatro peças — o [[SpaceHelmet|capacete espacial]], o [[SpaceSuit|traje espacial]], as [[SpaceTrousers|calças espaciais]] e as [[SpaceBoots|botas espaciais]] — e o traje carrega um cilindro com cinco minutos de ar. Elas são fabricadas com cobre, ferro, vidro, lã e couro, e oferecem menos proteção que uma armadura de ferro.

- Onde você não pode respirar, você respira pelo cilindro, e sua barra de ar permanece cheia enquanto ele durar. Uma barra acima da barra de acesso rápido mostra o nível; abaixo de um quarto, ela fica vermelha e um alarme toca uma vez.
- Em qualquer lugar com ar respirável — no chão, em uma sala cheia ou em uma cabine vedada — o cilindro se enche de novo em poucos segundos.
- Três peças não formam um traje: elas não carregam cilindro.

## Salas vedadas

Uma sala fechada de todos os lados retém ar. Todo bloco inteiro veda, assim como vidro, painéis de vidro e portas ou alçapões fechados; lajes, escadas, tochas e escadas de mão deixam abertura. Uma sala pode conter até 4 096 células de ar.

- O [[AirGenerator|gerador de ar]] queima [[Ice|gelo]] e neve como uma fornalha queima carvão, e enche a sala onde está: uma sala grande em menos de dois minutos, com cada bloco de gelo queimando por vinte segundos. A tela dele mostra quantas células a sala tem e o quanto está cheia, ou avisa que não está vedada.
- O [[AirRegenerator|regenerador de ar]] enche a sala usando [[guide:electricity|energia]] em vez de gelo: ele consome 1 kW e adiciona metade do ar de um gerador de ar, enchendo uma sala grande em menos de quatro minutos, ou mais devagar se a rede estiver sem energia suficiente. A saída de ar fica voltada para você ao posicioná-lo e sopra para a sala à frente, ou para uma ao lado se aquela célula estiver fechada por parede. Ele precisa de uma sala vedada: em uma sala cheia de ar não pede energia, e sem sala vedada mostra *Não vedada*. A bordo de uma nave ou estação, ele enche as salas do casco da mesma forma.
- Quando a sala estiver cheia, tire o capacete: você respira o ar dela e o cilindro recarrega.
- Quebre uma parede, ou abra uma porta para o vazio, e a sala vaza: o ar escapa com um sibilo, e os itens no chão são arrastados na direção do buraco.
- Uma porta entre duas salas compartilha o ar delas quando se abre.

## A câmara de descompressão

Construa uma sala pequena entre duas portas, uma para a base e outra para o vazio, e coloque uma [[AirPump|bomba de ar]] na parede dela, com a traseira voltada para a câmara e a frente para a base. Enquanto o sinal a alimentar (uma alavanca, um botão), ela transfere o ar da câmara para a base.

1. Dentro da câmara, feche a porta interna e acione a bomba até a câmara ficar vazia.
2. Abra a porta externa: nada vaza, pois não havia mais ar. Saia, ou entre e feche-a.
3. Abra a porta interna: a câmara recebe um pouco do ar da base, que o gerador repõe.

## Vivendo lá em cima

- **Comida.** Plantações, frutas e mudas só crescem onde o ar é respirável. Uma estufa é terra arada sob vidro em uma sala cheia de ar, com uma lanterna para iluminar: as plantações crescem como no chão.
- **Dormir.** Uma cama só funciona onde o ar é respirável.
- **Ressurgir.** Use um [[RespawnBeacon|farol de ressurgimento]] para voltar sobre ele quando morrer, a qualquer hora e em qualquer lugar. Seu cilindro volta cheio quando você ressurge. Se quebrá-lo, você volta ao ponto de surgimento.

## Foguetes

Um foguete é um [[guide:vehicles|veículo]] que deixa o chão. Lá em cima na Voûte, o ar deixa de sustentar asas, hélices, balões e propulsores comuns; no Vazio, apenas bocais de foguete impulsionam.

- O [[RocketNozzle|bocal de foguete]] empurra na direção oposta à sua boca, com o dobro da força de um propulsor comum, no ar e no Vazio. Ele queima [[Ergol|ergol]].
- O [[ManeuveringThruster|propulsor de manobra]] é um bocal pequeno, com um quarto da força: nas laterais de uma nave, ele a empurra para os lados, para cima, para baixo ou para trás.
- [[ErgolTank|Tanques de ergol]] guardam o ergol: clique com o botão direito em um com ergol na mão para despejá-lo dentro. O ergol pesa: um foguete cheio é mais pesado que um vazio, e um pesado demais não sai da plataforma.
- O ergol é destilado no [[Still|alambique]], que funciona como uma fornalha: carvão, carvão vegetal ou quatro algas rendem um ergol.
- A [[VehicleCockpit|cabine]] é um leme sob vidro: o piloto respira, o cilindro do traje recarrega e os instrumentos mostram a subida, o peso sentido em g e o ergol restante.
- O [[LandingGear|trem de pouso magnético]] prende a nave onde ela pousa: pouse devagar, solte os controles e, após meio segundo, ele trava firme, no chão, na Pâle ou em uma rocha. Qualquer aceleração o solta.
- O [[VehicleParachute|paraquedas]] se abre sozinho quando a nave cai rápido pelo ar e a desacelera. Não faz nada no Vazio.
- A velocidade de um veículo chega no máximo a 60 blocos por segundo no mundo, perto do chão de um planeta e entre os asteroides, e a 120 no espaço aberto. Na velocidade máxima, os bocais queimam apenas o necessário para sustentar o peso.

Coloque uma peça contra um piso e ela aponta para cima; contra um teto, aponta para baixo: os bocais vão embaixo do foguete, com as bocas para baixo.

## Voando no espaço

Onde o mundo quase não pesa mais, o leme de uma nave com um [[VehicleGyroscope|giroscópio]] ou um [[ManeuveringRing|anel de manobra]] pilota de outra forma. Uma nave que impulsiona nas seis direções voa assim no ar também. As teclas da nave ficam nas configurações de controles.

- **O mouse gira a nave**: você olha para onde o nariz dela vai, e ela acompanha. Duas teclas fazem a rolagem. Segure a tecla de visão livre para olhar ao redor sem girar a nave.
- **As teclas de movimento a impulsionam**: frente, trás e lados; Pular empurra para cima, Agachar para baixo. Nada freia uma nave no Vazio: ela continua seguindo quando você solta.
- **Os estabilizadores** fazem a frenagem: quando você não comanda nada, os jatos param a nave. Desligue-os para derivar sem queimar ergol.
- **A trava** seleciona o corpo mais próximo do centro da sua visão: a Terra, um planeta ou outra nave. Os estabilizadores então igualam o curso dele: solte tudo e você fica parado ao lado dele. A mesma tecla solta a trava.
- **A cabine** tem três telas: a força de impulso da nave em cada direção, o curso dela e a bateria, o ergol e o porão. A até 60 blocos de um conector ou porta de acoplagem, a tela do meio vira uma mira: leve o ponto ao centro com as teclas indicadas e aproxime-se até poder travar o conector. A barra de acesso rápido fica oculta enquanto você voa.
- **Os instrumentos**, no canto inferior direito quando você pilota de outro assento ou vê a nave por fora, mostram sua nave e a força dos jatos em cada direção, sua velocidade em relação à referência, a distância e o ergol. Na visão, o anel verde indica para onde você vai, e o vermelho, de onde você vem.
- Uma nave só vai nas direções em que seus jatos empurram. O [[ManeuveringRing|anel de manobra]] dá as seis de uma vez, e o [[SlimManeuveringRing|anel fino]] serve para uma nave leve. Solte tudo: ela para e fica imóvel.
- **Para pousar**, segure Agachar: perto do chão, a nave desce devagar e se alinha de pé sozinha. Depois, **Sair do leme** (F) tira você do assento.

## O Sparrow

O Sparrow é um primeiro foguete que voa em todas as direções. No Criativo, */vehicle spawn sparrow* lança um cheio de ergol, o melhor modelo para construir o seu:

1. No meio, uma seção de serviço: a bateria e os giroscópios que mantêm a nave reta. Embaixo dela, o núcleo do veículo.
2. Acima, a cápsula da tripulação, cujo assento é vedado.
3. De cada lado, um tanque fino sob seu cone de nariz, com dois paraquedas.
4. Doze bocais, bocas para baixo: quatro sob cada tanque e quatro no meio. Em cada tanque, um bocal empurra para frente e um freia.
5. Propulsores de manobra para ir para os lados e para baixo.
6. Quatro pernas de pouso, que se recolhem em voo.

Encha os tanques, sente-se na cápsula, levante a âncora e segure Pular para subir. No espaço, trave a Pâle, acelere para frente, freie a tempo e desça suavemente sobre as pernas.

## Naves grandes

- Os **módulos de nave** ocupam vários blocos e se encaixam ponta a ponta. Os grandes motores de foguete e o propulsor iônico precisam de energia além do ergol, ou no lugar dele: encoste-os no casco de uma nave que tenha uma seção de serviço.
- A **visão de energia da nave** (vírgula por padrão) mostra a energia da nave mais próxima através do casco: verde gera, azul armazena, laranja consome, vermelho indica falta.
- No Criativo, */vehicle spawn albatross* lança um foguete alto, e */vehicle spawn kestrel*, uma nave rápida.

- **Onde um módulo encaixa** aparece antes de colocá-lo: verde onde há espaço, vermelho onde não há. Ele se alinha ao módulo em que você mira; agache para posicioná-lo livremente. Com o **espelho de construção** ligado (N por padrão), cada módulo vem com seu gêmeo do outro lado da nave.
- Um pouso brusco **danifica módulos** antes de arrancá-los. Um módulo avariado não funciona e corta a energia que passava por ele: clique nele com o botão direito usando um [[IronIngot|lingote de ferro]] para repará-lo.
- Quando a energia falta, o ar é atendido primeiro, depois os instrumentos e os motores por último.
- Os grandes motores **aquecem** a nave, o nuclear mais do que todos. Quentes demais, ficam limitados a um terço até esfriar. Um [[Radiator|radiador]] a resfria: dois permitem que um motor nuclear funcione continuamente.

## Estágios

Um foguete que descarta o que já esvaziou voa mais alto. No Criativo, */vehicle spawn condor* lança um.

- O [[SolidBooster|propulsor sólido]] não precisa de ergol nem de energia. Aceso, queima no máximo por quarenta segundos, e só descartá-lo o apaga. Prenda-o na lateral do casco com um [[SlimDecoupler|desacoplador fino]].
- O [[Decoupler|desacoplador]] vai entre dois estágios. Um motor acima dele espera: só acende depois que o estágio abaixo dele se solta.
- **Uma tecla faz tudo** (B por padrão, no leme): acende os propulsores, depois os descarta e então descarta o estágio abaixo de você. Os instrumentos contam os estágios restantes.

## Estações

Os módulos de uma estação são salas pelas quais você caminha, com iluminação própria. Coloque um no espaço aberto e ele fica onde está; depois continue a partir das extremidades dele.

- O [[Habitat|habitat]] produz o próprio ar com energia e enche as salas ao redor. O [[Corridor|corredor]], a [[Junction|junção]] com seus quatro lados e o [[Dome|domo de vidro]] se conectam a ele.
- A [[Airlock|câmara de descompressão]] e a [[DockingPort|porta de acoplagem]] fecham suas aberturas com uma cortina de ar: você atravessa, o ar não, enquanto houver energia.
- **Para acoplar**, aproxime-se devagar com a porta da sua nave voltada para a da estação e solte os controles: a até dois blocos, elas se atraem. Suas baterias e tanques recarregam a partir dos da estação. Qualquer aceleração solta.
- O [[SolarArray|painel solar composto]] gera três vezes a energia de uma asa solar, e a [[Truss|treliça]] o afasta do casco.
- No Criativo, */vehicle spawn haven* lança uma estação, e */vehicle spawn swift*, uma nave auxiliar que acopla nela.

## Porões e conectores

- Uma nave transporta o que seus baús guardam: clique com o botão direito em um a bordo para abri-lo, inclusive em voo. O [[CargoHold|porão de carga]] comporta 108 pilhas em seus dois compartimentos. O que uma nave carrega pesa um pouco, cai fora quando o baú quebra e permanece a bordo quando o mundo é salvo.
- O [[Connector|conector]] liga uma nave a uma base. Aproxime-se com as bocas frente a frente: elas se atraem, os anéis ficam amarelos e a **tecla de conector** (H por padrão, no leme) os trava. Os anéis ficam verdes, e nenhuma aceleração solta a trava.
- **Na base**, coloque um conector no chão, com a boca para cima, e passe [[Pipe|tubos]] dele até seus baús, seus [[Accumulator|acumuladores]] e uma estação com tanques. Os tubos transportam tudo.
- **Depois de travado**, a mesma tecla, ou um clique direito em um conector, mostra ambos os lados. Clique em um item para enviar uma pilha, com Shift para enviar tudo dele, ou carregue e descarregue tudo: vinte itens por segundo passam, e continuam passando depois que você fecha a tela.
- **Energia e ergol** fluem sozinhos: uma base abastece sua nave, e duas naves dividem por igual. Você também pode escolher apenas receber ou apenas enviar. Um acumulador enche uma seção de serviço em um minuto, e uma base com tanques vazios abre as células de ergol dos seus baús.
- **Para partir**, pressione a tecla novamente nessa tela, ou clique em Soltar.
- No Criativo, */vehicle spawn pelican* lança um cargueiro com porão e conector sob a barriga: pouse-o sobre o conector de uma base e pressione a tecla.

## O pórtico

O [[ShipGantry|pórtico de naves]] constrói uma nave inteira a partir de um projeto, à frente dele: uma nave do jogo ou uma planta que você salvou. Clique nele com o botão direito, escolha um projeto e pressione Construir. Ele pega as peças de você enquanto estiver por perto e dos baús ao lado, e aguarda pelo que faltar. Construa o mesmo projeto novamente para continuar uma nave inacabada ou reparar uma que perdeu peças. O **relatório de voo** dele mostra a força de impulso do projeto em cada uma das seis direções, destacando em vermelho as que faltam; um clique adiciona o anel que fornece essas direções.

## Bom saber

- A regra de mundo *vacuum* desativa tudo isso: o ar pode ser respirado em todo lugar e uma cama funciona em qualquer lugar. Construtores no Criativo e minijogos usam essa regra.
- As salas só são monitoradas lá em cima, onde o ar livre não pode ser respirado: no chão, toda sala tem ar.
