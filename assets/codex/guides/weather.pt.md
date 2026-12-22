# Dia, noite e clima

Um dia em Rustcraft dura 20 minutos: 10 de noite e depois 10 de dia. De tempos em tempos o céu fecha para chuva ou tempestade.

## O dia

O ciclo começa no pôr do sol:

| No ciclo | O que acontece |
|---|---|
| 0 min | Pôr do sol: a noite começa |
| 5 min | Meia-noite |
| 10 min | Nascer do sol: o dia começa |
| 15 min | Meio-dia |
| 20 min | Pôr do sol novamente |

Um mundo novo começa 75 segundos após o nascer do sol, então seu primeiro dia lhe dá pouco menos de 9 minutos antes de escurecer. Veja [[guide:first-day|seu primeiro dia]].

## Quando as criaturas hostis aparecem

Uma criatura hostil precisa de um local escuro para surgir:

- a céu aberto, somente à noite;
- sob um teto ou no subsolo, a qualquer hora do dia;
- e nunca com uma fonte de luz (uma [[Torch]], um lampião, uma fogueira, uma fornalha acesa, fogo, lava…) a até 8 blocos ao longo de cada eixo.

À noite, [[mob:Stumpling|Stumplings]] surgem na grama, e nas florestas metade deles são [[mob:Bramble|Brambles]]. Acima de y 110, metade das criaturas noturnas são [[mob:GustOwl|Corujas da Rajada]]. [[mob:Drowner|Afogados]] não precisam de escuridão: eles emergem de água com pelo menos 3 blocos de profundidade, com o dobro de frequência à noite. Ao amanhecer, os Stumplings afundam de volta no chão. As outras criaturas hostis permanecem até serem mortas ou até você se afastar bastante (96 blocos).

Sobreviver desde o primeiro minuto de uma noite até o amanhecer concede *Ainda Aqui ao Amanhecer*, mas não se a noite tiver sido pulada dormindo.

## Dormir

Use um [[Bedroll]] para defini-lo como seu ponto de renascimento, a qualquer hora do dia. Usado à noite, você também adormece. Quando todos os jogadores conectados estiverem dormindo, a noite termina imediatamente e o sol nasce.

{{recipe Bedroll}}

Qualquer cor de lã fabrica um saco de dormir daquela cor.

## Clima

Um mundo novo começa com tempo limpo. Depois o clima muda por conta própria:

| Clima | Duração | O que vem depois |
|---|---|---|
| Limpo | 10 a 100 min | Chuva (2 em 3) ou tempestade (1 em 3) |
| Chuva | 5 a 15 min | Limpo |
| Tempestade | 5 a 15 min | Limpo |

### Raios

Durante uma tempestade, raios caem a cada 3 a 15 segundos, a uma distância de 16 a 160 blocos de um jogador. Eles podem ser vistos e ouvidos a até 1500 blocos de distância. O raio é sobretudo visual e sonoro: não incendeia nada. Mas ele busca quem estiver planando com a [[Elytra]] a céu aberto em um de cada quatro raios: a descarga queima por dois corações e, se você sobreviver, suas asas saem transformadas nas [[StormWings]], totalmente carregadas. Uma tempestade carrega as Asas da Tempestade que você estiver usando, enchendo-as em oito segundos.

### Chuva e neve

{{table weather.precipitation | Cai neve em vez de chuva em {biomes}. | Não cai nada em {biomes}. | Em todos os outros lugares chove, e a chuva vira neve acima de cerca de y 122, nos picos altos. | e}}

Chuva e neve são apenas a aparência do clima. Seus efeitos são os mesmos em todos os biomas, inclusive desertos, onde quer que um bloco tenha apenas o céu acima dele.

### No mar

A ondulação do mar aberto cresce com o clima: suave com céu limpo, mais alta na chuva, até um bloco e meio em uma tempestade. O vento também aumenta e os barcos balançam muito, mas continuam sob controle. Perto da costa, a água é mais calma. Veja [[guide:seas|mares e ilhas]].

### O que a chuva faz

A céu aberto, enquanto chove ou há tempestade:

- apaga o fogo em um jogador em chamas, a menos que você ainda esteja na lava;
- apaga blocos de fogo;
- rega plantações, que crescem duas vezes mais rápido, como acontece com água a até 4 blocos. Os dois juntos não aceleram ainda mais. Veja [[guide:farming|agricultura]];
- mata [[mob:Cinderling|Cinderlings]], que então não deixam nada;
- enche uma [[RainCistern]]. Use um [[Bucket]] em uma cisterna cheia para obter um [[WaterBucket]]: água mesmo onde não há nenhuma por perto;
- apaga uma [[Campfire]]. Acenda-a novamente com uma tocha, um [[Flint]] ou [[FlintAndSteel]].

## Comandos

Em um servidor eles exigem um operador; em um mundo para um jogador você sempre pode usá-los. Veja [[guide:commands|comandos]].

| Comando | O que faz |
|---|---|
| /time set day | Avança o relógio até o próximo meio-dia |
| /time set night | Avança o relógio até a próxima meia-noite |
| /weather clear | Limpa o céu |
| /weather rain | Inicia a chuva |
| /weather thunder | Inicia uma tempestade |

O relógio só anda para a frente. Um clima definido por comando dura o mesmo que um clima natural do mesmo tipo.
