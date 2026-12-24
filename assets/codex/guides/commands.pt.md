# Comandos

Os comandos são digitados no bate-papo: pressione **T**, ou **/** para abrir o bate-papo com a barra já digitada. Conforme você digita, o bate-papo sugere nomes de comandos, argumentos e nomes de itens: aceite uma sugestão com **Tab**, navegue entre elas com **Cima** e **Baixo**. Uma linha que ele já sabe estar errada mostra o que o servidor responderia.

## Quem pode usá-los

- **No modo um jogador** você pode executar todos os comandos.
- **Em um servidor**, */list*, */report*, */orders* e os comandos do servidor oficial (*/party*, */profile*, */workshop*) são abertos a todos. Qualquer outro comando, inclusive os adicionados por mods, é para **operadores**; os demais recebem "You must be an operator to use /…". Veja [[guide:multiplayer|multijogador]] para se tornar um.
- A resposta a um comando vai apenas para quem o digitou.

## Todos os comandos

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: avança para a próxima vez em que o relógio marcar esse horário; */time add <hours>* faz horas passarem.
- */give <item> <count> [player]*: entrega itens a você ou ao jogador nomeado.
- */gamemode <survival|creative|adventure|spectator>*: muda seu próprio modo de jogo.
- */spectator*: alterna você para espectador ou de volta para o modo em que estava.
- */gamerule <rule> [true|false]*: liga ou desliga uma regra do mundo, ou mostra seu valor.
- */weather <clear|rain|thunder> [seconds]*: define o clima.
- */difficulty <peaceful|easy|normal|hard>*: define a dificuldade do mundo.
- */locate <place>*: encontra o bioma, vila, masmorra, naufrágio, maravilha do mar ou bioma de caverna mais próximo.
- */tp <x> <y> <z>*: leva você a essas coordenadas; */tp <player>* leva você até um jogador.
- */giant <titan|wyrm|behemoth> [size]*: invoca um gigante à sua frente; */giant kill* derruba o mais próximo. Veja [[guide:giants|os gigantes]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: preenche a caixa entre dois cantos com um bloco ou *air*; */undo* e */redo* desfazem sua última edição e a refazem. Veja [[guide:architect|o modo Arquiteto]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: mudam os blocos sem usar as mãos (veja Construção, abaixo).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: invoca criaturas; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* as remove (veja Criaturas, abaixo).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: agem sobre você ou sobre um jogador (veja Jogadores, abaixo).
- */explode*, */lightning*, */sound*, */title*: para espetáculo (veja abaixo).
- */find <block> [radius]*: informa o bloco mais próximo de um tipo, até 128 blocos de distância; */seed* informa a semente do mundo.
- */agent <on|off>*: no modo um jogador, permite que um programa no seu computador, um agente de IA como o Claude Code, aja no seu mundo como você enquanto você joga: ver onde você está, ler os blocos, construir, executar comandos, escrever no bate-papo. Cada construção dele é uma edição que */undo* desfaz. Fica desligado até você ligar; */agent off*, ou sair do mundo, o desliga.
- */claude <message>*: em um mundo seu, conversa com o Claude, que constrói com você, joga ao seu lado ou assume seus controles quando você pede; sozinho, */claude* abre as conversas dele. É preciso ter o Claude Code no seu computador. Veja [[guide:claude|Claude]].
- */list*: lista os jogadores online. Aberto a todos.
- */report <player> <reason>*: denuncia um jogador aos moderadores do servidor oficial. Aberto a todos.
- */bug [o que correu mal]*: guarda o que o computador sabe de um bug que acabaste de ver, para quem o for procurar: o filme do último minuto e, do lado do servidor (o teu, a solo), todo o jogo desde que abriu, que pode ser repetido passo a passo. Vai para *bug-reports/* da pasta do jogo e não é enviado para lado nenhum. Aberto a todos.
- */op <player>*, */deop <player>*: torna um jogador operador ou remove o cargo.
- */kick <player> [reason]*: desconecta um jogador.
- */ban <player> [reason]*, */pardon <player>*: bane um jogador ou retira o banimento.
- */track lay <layout>*, */track lift [all]*, */track list*: assenta trilhos, os recolhe ou lista os trilhos; */train spawn <car>*, */train remove*, */train list*: coloca um vagão no trilho mais próximo, o remove ou lista os trens. Veja [[guide:trains|os trens]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: gerencia a lista de permissões.
- */transfer <player> <host:port>*: envia um jogador para outro servidor.
- */vehicle <spawn|save|anchor|remove|list> [name]*: lança um veículo a partir de uma planta à sua frente, salva o mais próximo como planta, ancora ou libera, remove ou lista os veículos. Veja [[guide:vehicles|os veículos]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: lista as estações orbitais, leva você até uma, funda uma ou solta o Fio dela. Veja [[guide:orbital-stations|as estações orbitais]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: invoca um desastre, o interrompe ou informa o que está ocorrendo. Veja [[guide:disasters|os desastres]].
- */orders*, */orders take <number>*, */orders drop <number>*: os pedidos do quadro da vila mais próxima de você. Aberto a todos. Veja [[guide:trading|comércio]].
- */reload*: lê os arquivos de conteúdo novamente: blocos, itens, receitas, criaturas.
- */packs*: os pacotes do jogo, quais deles o mundo tem ativos, suas versões e o estado dos mods; */modules*: os módulos oficiais que o mundo tem ligados e desligados, e sua experiência.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: grava a caixa entre os dois cantos como um mapa salvo, em *saved_maps/* da pasta do jogo, para um pacote incluir.
- */party*, */profile*, */workshop*: no servidor oficial (veja abaixo).

Palavras entre *<colchetes angulares>* são obrigatórias; *[reason]* pode ser omitido. *a|b* significa uma das palavras.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

A quantidade é obrigatória e deve ser um número inteiro acima de 0. Os itens vão para você, o jogador que digitou o comando, ou para o jogador nomeado depois: */give oak_log 64 Alice*. O que não couber no seu inventário cai aos seus pés, até mais 36 pilhas; qualquer coisa além disso se perde, e a resposta informa quantos.

### Nomes de itens

O nome de um item é seu nome em inglês em minúsculas, com sublinhados no lugar de espaços: [[OakLog]] é *oak_log*, [[IronIngot]] é *iron_ingot*. Maiúsculas e minúsculas não importam, e *OakLog* também funciona. O bate-papo sugere nomes conforme você digita.

Alguns itens têm um nome de comando diferente do nome exibido:

{{table commands.renamed | Item | Nome de comando}}

Todos os itens estão na [[page:items|página de itens]].

## /time

*/time set day* (ou *noon*) pula para o próximo meio-dia, */time set night* (ou *midnight*) para a próxima meia-noite, *dawn* e *dusk* para 6 e 18 horas; um número é uma hora do dia: */time set 7.5*. */time add 3* faz três horas passarem. A hora é a do lugar onde você está: em um mundo redondo, cada lugar tem a sua (veja [[guide:weather|dia, noite e clima]]). O relógio nunca volta atrás, e em um servidor o horário muda para todos.

## /weather

*/weather clear*, */weather rain* ou */weather thunder* inicia esse clima pela duração normal dele, ou pelos segundos informados (*/weather rain 600*), e depois o ciclo continua como de costume. Aplica-se ao mundo inteiro.

## /gamemode

*/gamemode creative*, */gamemode survival* ou */gamemode adventure* muda apenas o seu próprio modo de jogo. Maiúsculas e minúsculas não importam. Sair do criativo enquanto voa faz você pousar. */spectator* alterna você para espectador, onde você voa através dos blocos sem ser visto e sem tocar em nada; digitado novamente, devolve o modo que você tinha. Veja [[guide:game-modes|modos de jogo]].

## /gamerule

*/gamerule hunger false* desliga uma regra do mundo, *true* a liga novamente; */gamerule hunger* informa seu estado. Todas as regras, exceto *keep_inventory*, vêm ligadas em um mundo novo, a menos que o painel Regras as configure de outra forma, e o mundo as mantém ao ser salvo.

- *hunger*: a comida diminui. Desligada, permanece cheia.
- *natural_regen*: a vida volta sozinha. Desligada, apenas poções curam.
- *fall_damage*: quedas machucam.
- *mob_spawning*: criaturas surgem sozinhas. Desligada, apenas ovos de invocação as trazem.
- *item_drops*: o que é quebrado ou morto larga seus itens, e quem morre larga os seus. Desligada, nada cai e quem morre mantém o inventário.
- *keep_inventory*: desligada por padrão. Ligada, quem morre mantém o inventário e a experiência; o que é quebrado ou morto continua largando itens: */gamerule keep_inventory true*.
- *daylight_cycle*: o dia passa. Desligada, a hora do dia fica parada.
- *weather*: o clima muda sozinho. Desligada, permanece como está.
- *pvp*: jogadores podem se ferir.
- *combat*: como os jogadores lutam com suas armas, *crossed* (cruzando lâminas, o padrão) ou *classic*: */gamerule combat classic*. Classic mantém as regras antigas: golpes apressados, críticos no salto, um instante intocável após cada golpe e um machado que derruba escudos.
- *derailing*: um trem rápido demais em uma curva sai dos [[guide:trains|trilhos]] e quebra o que encontra. Desligada, ele permanece nos trilhos.

Uma regra por família de movimentos, que os jogos da rede oficial definem para si (sem escalar bordas em um percurso de parkour, nada que salve um jogador derrubado de uma arena):

- *sliding*: o deslize, o salto longo a partir dele e o rolamento. Desligada, Deslizar / rolar não faz nada e uma aterrissagem dura machuca na hora.
- *mantling*: uma borda de um ou dois blocos de altura é escalada. Desligada, ela impede você.
- *wall_kicking*: Saltar no ar contra uma parede dá impulso nela.
- *gliding*: as asas abrem. Desligada, não abrem e um planeio as fecha.
- *flapping*: os poderes das asas: as batidas, a investida das [[StormWings]], o pairar das [[VeilWings]] e as batidas de asa de uma serpe montada. Desligada, as asas apenas planam e uma serpe plana para baixo.
- *grappling*: o gancho de um gancho de corrente ou de uma amarra de luz prende. Desligada, não é lançado e uma corrente estendida se solta.
- *ziplining*: os jogadores se penduram nas tirolesas. Desligada, o cabo não é segurado e quem desliza se solta.
- *bouncing*: os cogumelos de impulso jogam você para cima. Desligada, os chapéus deles apenas amortecem a queda.
- *blinking*: as runas de éter (o passo de éter, a coluna ascendente e a ponte de éter). Desligada, nenhuma runa é lançada; uma coluna ou ponte já lançada segue seu curso.
- *climbing*: as [[IceAxe|picaretas de gelo]] cravam nas paredes. Desligada, não cravam e quem escala se solta.
- *air_jumping*: a [[GustAnklet|Tornozeleira de rajada]] salta mais uma vez no ar. Desligada, pressionar Saltar no ar não faz isso.
- *rocketing*: as [[RocketBoots|Botas foguete]] impulsionam enquanto Saltar é mantido no ar. Desligada, não empurram nada.
- *slow_falling*: a [[DownCape|Capa de queda]] segura a queda enquanto Saltar é mantido. Desligada, não segura nada.
- *charged_jumping*: as [[SpringSoles|Solas de mola]] carregam um salto enquanto Agachar é mantido no chão e aumentam o quique. Desligada, o salto é comum.
- *slamming*: os [[AnvilHeels|Saltos de bigorna]] caem com impacto ao pressionar Agachar no ar. Desligada, não fazem isso.
- *gusting*: o [[GustBellows|Fole de rajada]] sopra ao pressionar a tecla de acessório. Desligada, não sopra nada.
- *dashing*: a [[DashBracer|Braçadeira de investida]] avança ao pressionar a tecla de acessório. Desligada, não avança.
- *jetpacking*: a [[Jetpack|mochila a jato]] impulsiona e freia onde você pesa pouco. Desligada, não empurra nada.
- *magnetising*: as [[MagneticBoots|botas magnéticas]] prendem você ao que você encosta flutuando. Desligada, não prendem nada e se soltam.
- *auto_stepping*: nos controles por toque, você sobe um bloco sem saltar. Desligada, você precisa saltar.
- *finger_aiming*: nos controles por toque, é possível mirar blocos com o dedo. Desligada, todos miram com a retícula.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* ou *hard* define a dificuldade do mundo. Peaceful remove todas as criaturas hostis no próximo tick. Como a dificuldade altera o dano dos hostis está na [[guide:combat|página de combate]].

## /locate

*/locate* encontra o local mais próximo de um tipo e responde com suas coordenadas e distância, por exemplo "The nearest village is at 412 -880, 976 blocks away". Uma busca pode levar um instante; a resposta chega quando termina.

| Comando | Encontra | As coordenadas de |
|---|---|---|
| */locate biome <biome>* | Um bioma, em até 4096 blocos | Uma coluna dele (X e Z) |
| */locate village* | Uma vila, em até 4096 blocos | O centro dela (X e Z) |
| */locate ruin* | Uma ruína, em até 2048 blocos | A porta dela (X, Y e Z) |
| */locate crypt* | Uma cripta, em até 2048 blocos | A porta dela (X, Y e Z) |
| */locate sanctuary* | Um santuário, em até 2048 blocos | A porta dele (X, Y e Z) |
| */locate temple* | Um templo soterrado, em até 4096 blocos | A entrada dele (X, Y e Z) |
| */locate fortress* | Uma fortaleza caída, em até 4096 blocos | A entrada dela (X, Y e Z) |
| */locate sunken_city* | Uma cidade submersa, em até 4096 blocos | A entrada dela (X, Y e Z) |
| */locate shipwreck* | Um naufrágio, em até 2048 blocos | O baú dele (X, Y e Z) |
| */locate drowned_town* | Um povoado submerso, em até 4096 blocos | O local dele (X, Y e Z) |
| */locate ship_graveyard* | Um cemitério de navios, em até 4096 blocos | O local dele (X, Y e Z) |
| */locate blue_hole* | Um buraco azul, em até 4096 blocos | O local dele (X, Y e Z) |
| */locate barrier_reef* | Uma barreira de corais, em até 4096 blocos | O local dela (X, Y e Z) |
| */locate sargasso_sea* | Um mar de sargaços, em até 4096 blocos | O local dele (X, Y e Z) |
| */locate lush_caves* | Cavernas verdejantes, em até 2048 blocos | Um ponto nelas (X, Y e Z) |
| */locate crystal_caves* | Cavernas de cristal, em até 2048 blocos | Um ponto nelas (X, Y e Z) |
| */locate basalt_galleries* | Galerias de basalto, em até 2048 blocos | Um ponto nelas (X, Y e Z) |
| */locate limestone_halls* | Salões de calcário, em até 2048 blocos | Um ponto neles (X, Y e Z) |
| */locate glowworm_grottoes* | Grutas de pirilampos, em até 2048 blocos | Um ponto nelas (X, Y e Z) |

- Cavernas verdejantes, cavernas de cristal e galerias de basalto existem apenas em mundos profundos.
- Um mundo criado sem vilas ou masmorras responde que não possui nenhuma.
- As maravilhas do mar existem apenas em mundos que têm os novos mares. Veja [[guide:seas|mares e ilhas]].
- Veja [[guide:structures|estruturas]] para o que vilas e masmorras guardam.

### Chaves de bioma

*/locate biome* recebe a chave de um bioma, como */locate biome jungle*. Um bioma adicionado por um mod é escrito com seu namespace, como *mymod:name*; os do jogo base também podem ser escritos como *rustcraft:jungle*.

{{table commands.biomes | Bioma | Chave}}

## /tp

*/tp 412 70 -880* leva você até lá, com seus pés na altura 70: um X ou Z inteiro é o meio do bloco. Uma coordenada escrita *~* é onde você está, e *~10* ou *~-10* tantos blocos a partir dela: */tp ~ ~50 ~* eleva você em 50 blocos. Escolha uma altura acima do chão, ou você cai dentro dele; as coordenadas que */locate* responde são um bom começo.

*/tp Alice* leva você até onde Alice está, inclusive em uma parede se ela estiver andando em uma; um nome com espaços vai entre aspas: */tp "Bad Guy"*.

## Construção

Estes comandos mudam os blocos como o [[guide:architect|modo Arquiteto]] faz, sem suas ferramentas: cada um é uma edição, que */undo* desfaz. As coordenadas podem ser escritas com *~*, como em */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: depois do bloco, nesta ordem e cada um se você quiser, as células preenchidas (*solid*, *hollow*, *walls*, *outline*), a forma (*cuboid*, *cylinder*, *sphere*) e as células que podem mudar (*all*, *empty* para as que não têm nada, *blocks* para as que têm algo).
- */setblock ~ ~ ~5 oak_door@south*: coloca um bloco; uma porta ou uma cama vem inteira.
- */replace 0 64 0 10 70 10 stone glass*: troca todo bloco de um tipo por outro em uma caixa; *air* funciona dos dois lados.
- */copy 0 64 0 10 70 10*, depois */paste 40 64 0 90 skip_air*: copia uma caixa e depois a coloca com seu canto inferior ali, girada em 90, 180 ou 270 graus, deixando de fora as células vazias se você disser *skip_air*. */cut* copia e depois esvazia.
- */stack 0 64 0 10 70 10 east 3*: repete uma caixa três vezes para *north*, *south*, *east*, *west*, *up* ou *down*.
- */blueprint save hut 0 64 0 10 70 10* guarda uma caixa na pasta do seu jogo, */blueprint load hut* a copia, pronta para */paste* em qualquer mundo, e */blueprint list* lista todas.

Um bloco é nomeado como em */give*, com sua orientação depois de um *@* se tiver uma: *oak_stairs@north*. Vários separados por vírgulas formam uma mistura: *stone,stone,cobblestone* é dois terços pedra.

## Criaturas

- */summon sheep*: uma ovelha onde você mira, ou logo à frente. */summon wolf 3 ~ ~ ~10 tame*: três lobos domesticados dez blocos ao sul. *baby* cria filhotes, e *still* mantém a criatura parada onde está. Até 64 de uma vez; os chefes vêm do jeito próprio, e os gigantes com */giant*.
- */kill hostiles*: remove as criaturas hostis em até 64 blocos, ou no raio que você informar: */kill sheep 20*. *items* limpa o que está no chão. Chefes, montarias com cavaleiro e criaturas domesticadas ficam, e a resposta diz quantas foram poupadas e por quê. Para remover suas próprias criaturas domesticadas também, diga o tipo e adicione *tame*: */kill wolf 8 tame*. As de outros jogadores sempre ficam. O id de uma criatura, que o Claude pode ler, remove apenas aquela.

## Jogadores

- */effect swiftness 60 2*: o efeito, os segundos, o nível e um jogador se não for para você: */effect swiftness 60 2 Alice*. */effect clear* encerra todos.
- */heal*: devolve toda a vida e comida.
- */clear dirt*: remove um item de você, */clear all* tudo exceto os acessórios que você veste.
- */enchant sharpness 3*: encanta o item na sua mão, no nível mais alto se você não disser nenhum.
- */spawnpoint*: você volta aqui quando morre, até dormir em uma cama; */spawnpoint 0 64 0* para outro lugar.

## Para espetáculo

- */explode ~ ~ ~20 6*: uma explosão dessa potência ali, 4 para a de uma TNT, 12 no máximo. */undo* não a conserta.
- */lightning ~10 ~*: atinge o bloco mais alto de uma coluna.
- */sound mob/sheep/cry1*: toca um som para os jogadores ao seu redor, com volume de 0 a 4 se quiser.
- */title The gates open | at midnight*: mostra um título em todas as telas, e depois de *|* uma linha abaixo dele.

## No servidor oficial

Estes são abertos a todos e só funcionam no servidor oficial.

- */party invite Alex*: convida Alex para o seu grupo; Alex responde */party accept*. Quem convidou lidera: quando o líder atravessa um portal, o grupo inteiro vai para o mesmo jogo. */party list* mostra o grupo, */party leave* sai dele e o líder pode dar */party kick* em um membro.
- */profile*: abre o seu perfil: seu nível, seus fragmentos, os desafios e seus recordes.
- */workshop*: abre a Oficina de cosméticos; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* e */workshop unequip <kind>* fazem o mesmo pelo bate-papo.

## /list

*/list* responde com os jogadores online, em ordem alfabética: "2 players online: Alex, Steve". Qualquer um pode executar.

## /report

No servidor oficial, */report Alex insults in the chat* envia uma denúncia sobre Alex, que precisa estar online, aos moderadores; o motivo é obrigatório, com até 200 caracteres. Qualquer um pode executar, algumas vezes por hora. Em outros servidores, responde que só está disponível no servidor oficial. Em qualquer servidor, o bate-papo aceita no máximo 5 mensagens em 10 segundos por jogador.

## Comandos de operador

Estes gerenciam quem pode jogar em um servidor dedicado.

- */op Alex*, */deop Alex*: tornam Alex operador ou removem o cargo.
- */kick Alex too loud*: desconecta Alex, que vê "You were kicked from the server: too loud".
- */ban Alex griefing*: desconecta Alex e recusa sua entrada dali em diante, com o motivo. */pardon Alex* retira o banimento.
- */whitelist on* e */whitelist off*: quando ligada, apenas os jogadores na lista de permissões e os operadores podem entrar. */whitelist add Alex*, */whitelist remove Alex* e */whitelist list* gerenciam a lista.

Os nomes são comparados sem diferenciar maiúsculas de minúsculas. Exceto em */kick*, o jogador não precisa estar online. Um nome que contém espaços vai entre aspas: */ban "Bad Guy"*. Em um Realm, os membros são gerenciados pela aba Realms, e apenas */kick* funciona.
