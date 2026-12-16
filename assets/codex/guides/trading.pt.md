module: rustcraft:villages
# Aldeões e comércio

Toda vila tem aldeões de oito profissões: fazendeiros, ferreiros, cartógrafos, pescadores,
pastores, bibliotecários, curandeiros e pedreiros. Eles compram o que você tem de sobra por [[Coin|Moedas]]
e vendem comida, ferramentas, armaduras, lã, livros, poções, pedra e o caminho para a masmorra mais próxima.

## Como negociar

- Use um aldeão (clique direito) para abrir as ofertas dele.
- Uma troca retira o custo do seu inventário e entrega a mercadoria. Ela é recusada se você
  não puder pagar.
- A janela de comércio fecha se você se afastar mais de **5 blocos**.
- Sua primeira troca concede a conquista [[page:achievements|Um Preço Justo]].

### Moedas

Moedas são o único dinheiro, e nada as fabrica. Ganhe-as vendendo para aldeões ou encontre-as:
baús de naufrágio guardam de 2 a 9 metade das vezes, baús de tesouro enterrado guardam de 8 a 24,
e um tesouro de pesca pode render 4 moedas. Veja [[guide:structures|estruturas]] e [[guide:fishing|pesca]].

### Estoque e reposição

Cada oferta tem um estoque: quantas vezes o aldeão a faz em um dia. Quando acaba, a oferta
espera. Todo aldeão repõe todas as suas ofertas **ao nascer do sol**. O estoque é contado por
aldeão, então dois ferreiros vendem o dobro de espadas.

### Níveis

Um aldeão ganha experiência a cada troca, mais nas ofertas de níveis mais altos, e sobe de
**Novato** para Aprendiz, Oficial, Especialista e **Mestre**. Cada nível desbloqueia as ofertas
daquele nível: a janela de comércio mostra o nível do aldeão, a experiência dele e as ofertas
ainda bloqueadas. A ordem das ofertas abaixo é a dos seus níveis.

## As ofertas

{{table trading.offers | Você dá | Você recebe | Por dia | Direções para a masmorra mais próxima}}

### Direções para uma masmorra

A última oferta do cartógrafo não dá nenhum item: ela informa no chat onde está a masmorra mais
próxima, de qualquer tipo (ruína, cripta ou santuário), procurada a até 2048 blocos. A resposta
diz o tipo, a distância, um dos oito pontos cardeais e, para criptas e santuários, quantos blocos
para cima ou para baixo. Por exemplo: *"A masmorra mais próxima é uma cripta, 100 blocos ao norte,
40 blocos abaixo"*.

Em um mundo sem masmorras a resposta é *"Nenhuma masmorra é conhecida neste mundo"*. Leia mais
sobre masmorras em [[guide:structures|estruturas]].

## Aldeões

- De dia, o aldeão caminha ao redor de casa e descansa entre as caminhadas. **À noite ele vai
  para casa e fica lá.** Ele atravessa portas e fica parado enquanto negocia.
- Nada pode ferir um aldeão: golpes, flechas e poções arremessáveis não o afetam. Criaturas
  hostis ignoram aldeões e caçam apenas jogadores.

### Profissões e estações de trabalho

Cada casa pequena ou grande de uma vila recebe um aldeão, nascido dentro dela, com sua estação
de trabalho. As profissões se revezam na ordem em que as casas são construídas. Cada uma tem sua
estação de trabalho: a composteira do fazendeiro, a bancada de ferraria do ferreiro, a mesa de
cartas do cartógrafo, o defumador de peixe do pescador, o tear do pastor, a escrivaninha do
bibliotecário, a mesa de remédios do curandeiro e a serra de pedra do pedreiro. Outras
construções, como a forja, o celeiro ou as plantações, não têm aldeão.

### Uma vila que cresce

De dia, dois aldeões próximos têm um filho quando uma cama da vila não tem nenhum aldeão morando
perto dela, no máximo uma vez a cada dois dias cada. A criança nasce adulta, ao lado da cama
livre, e assume a profissão de uma estação de trabalho da vila que esteja sem aldeão, ou então a
de um dos pais. Construa camas e estações de trabalho em uma vila e ela crescerá.

## O quadro de pedidos

Ao lado do poço de toda vila fica um quadro de pedidos. Use-o (clique direito) para ler os três
pedidos publicados hoje, entregar os que você concluiu e ver sua reputação. Aceite um pedido com
**/orders take <number>** junto ao quadro; **/orders** lista os seus e **/orders drop <number>**
abandona um. Você pode manter no máximo três.

- **Entregar**: leve a mercadoria até o quadro, que a recolhe.
- **Derrotar**: derrote criaturas de um tipo depois que o pedido for aceito.
- **Explorar**: vá até um lugar e depois volte. O chat avisa quando você chegar lá.

Um pedido paga moedas e **reputação**. Com 15 de reputação, e depois com 40, os quadros publicam
pedidos maiores e mais bem pagos.
