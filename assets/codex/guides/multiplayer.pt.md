# Multijogador

Existem quatro formas de jogar com outras pessoas. O que as diferencia é a máquina onde o mundo roda:

| Forma de jogar | Onde o mundo roda | Como os outros entram |
|---|---|---|
| **Abrir meu mundo para amigos** | Seu computador | Um código |
| **Servidor** | A máquina de quem o hospeda | Um endereço |
| **Realm** | As máquinas do Rustcraft, para você e seus membros | O dono adiciona você |
| **Servidor oficial** | As máquinas do Rustcraft, para todos | Um clique |

Todas, exceto a primeira, são acessadas em **Multijogador** no menu principal, que tem duas abas: *Servidores* e *Realms*. Servidores abertos a qualquer pessoa não exigem conta; as outras três opções exigem uma conta Rustcraft.

## Seu nome e sua skin

Sem conta você joga como Player, e seus mundos solo mantêm seu inventário e posição esteja você conectado ou não. Conectado, outros jogadores veem o nome da sua conta. O botão com seu nome no menu principal abre sua conta.

O botão **Skin** abaixo do modelo no menu principal escolhe uma das skins que vêm com o jogo; trocá-la pede uma conta. Para usar a sua própria, arraste um PNG 64x64 para a janela enquanto a tela de Skin estiver aberta. Os outros jogadores veem sua skin, inclusive uma importada.

## Entrando em um servidor

1. Abra **Multijogador** e depois a aba *Servidores*.
2. Pressione **Adicionar servidor** (Ctrl+N), dê um nome e informe o endereço: um nome de host ou endereço IPv4, com ou sem porta, como play.example.com ou 10.0.0.2:8000. Sem porta, usa-se 8000.
3. Selecione o servidor e pressione **Entrar** (Enter).

Cada servidor mostra seu estado: *Online* com os jogadores (como 3 / 20) e a latência, *Offline*, *Host desconhecido*, *Endereço inválido* ou *Incompatível* (outra versão do jogo). Um servidor que aparece como Offline ainda pode aceitar conexões: ele pode apenas estar ocultando sua porta de status. Use as setas Cima e Baixo para escolher um servidor, Del para removê-lo, F5 para atualizar a lista e Esc para voltar.

Servidores são acessados apenas por IPv4.

### Quando a conexão falha

| Mensagem | O que fazer |
|---|---|
| Não foi possível alcançar "…" | O servidor não respondeu em 10 segundos. Verifique se ele está rodando e se ambas as portas UDP estão abertas. |
| "…" roda outra versão | Entre com a mesma versão do Rustcraft que o servidor. |
| "…" está cheio | O servidor não tem espaço para mais jogadores. Tente novamente mais tarde. |
| "…" recusou você | Na maioria das vezes, já existe um jogador com o seu nome no servidor: entre na sua conta ou tente mais tarde. |
| Seu nome não é aceito | O servidor recusou o nome com o qual você está jogando. |
| Conexão com "…" perdida, "…" parou | O servidor parou de responder ou foi desligado. |
| Desconectado de "…" | O servidor encerrou sua conexão e informa o motivo: você foi expulso ou banido, ou não está na lista de permissões. |

## Contas

Você não precisa de conta para jogar sozinho nem em um servidor aberto a qualquer pessoa. O jogo pede uma conta apenas quando algo exige isso: entrar no servidor oficial ou em um servidor autenticado, abrir a lista de amigos ou trocar de skin. A janela de conta então faz login ou cria a conta e continua com o que você pediu. Você também pode abri-la pelo botão com seu nome no menu principal:

- **Criar conta**: um nome de usuário de 3 a 20 letras, dígitos ou _, e uma senha de pelo menos 10 caracteres. O jogo mostra então um **código de recuperação, uma única vez**. Anote-o: é a única forma de recuperar a conta se você esquecer a senha.
- **Entrar**: uma sessão dura 90 dias após o último uso. O inicializador e rustcraft.dev entram na mesma conta.
- **Esqueceu a senha?**: seu nome de usuário, o código de recuperação e uma nova senha.
- **Sair**, pela mesma janela.

Em um servidor aberto a qualquer pessoa, você é um jogador diferente conectado e desconectado, cada um com seu próprio inventário e posição.

## Convidando amigos

Um mundo de Um jogador aceita até 4 amigos, mesmo quando nenhum de vocês consegue abrir uma porta, como no 4G de um celular.

- No menu do jogo do seu mundo, abra **Amigos** e ative **Abrir meu mundo para amigos**: você recebe um código como K7Q-4PM, que **Copiar código** copia. Desativar isso, ou sair do mundo, encerra o convite.
- Seus amigos pressionam **Entrar com um amigo** na tela Multijogador e digitam o código.
- O mundo fica no seu computador: ele só existe enquanto você joga. Qualquer pessoa com o código pode entrar, então passe-o apenas para amigos.

## Realms

Um Realm é um mundo que o Rustcraft mantém rodando para você e seus membros: ele continua disponível mesmo quando você não está lá. A aba *Realms*, depois que você faz login, lista os Realms dos quais você é dono ou membro. Você não precisa de servidor nem de porta aberta.

- **Entrar** inicia um Realm parado, aguarda até um minuto e conecta. Qualquer membro pode iniciar um Realm.
- Apenas o dono, os operadores e os membros podem entrar. O dono adiciona jogadores pelo nome de usuário (**Membros**), os torna operadores ou membros novamente e os remove.
- **Criar um Realm** (nome, semente opcional, modo de jogo, dificuldade, tipo de mundo) está disponível apenas para contas autorizadas; peça a quem administra os servidores do Rustcraft.
- **Parar** salva e desliga o Realm. **Excluir** o remove da sua lista; seus arquivos são mantidos por 30 dias.
- Um Realm sem ninguém jogando por 10 minutos salva e para sozinho. O Rustcraft roda 3 Realms ao mesmo tempo: quando todos estiverem ocupados, tente mais tarde.

## O servidor oficial

O **Servidor oficial**, no topo da aba *Servidores*, é o servidor público de minijogos: entre na sua conta Rustcraft primeiro. Você chega em **Le Brasier**, uma ilha verde acima das nuvens; as plataformas de salto levam você à ilhota de cada jogo e de volta, com o nome flutuando bem acima. Cada ilhota tem o portal do seu jogo, e seu anfitrião mostra o cartão do jogo com um clique com o botão direito. Atravesse um portal ou digite */play <game>*.

**Com um amigo.** Digite */party invite <name>*; seu amigo digita */party accept*. Quem convidou lidera: quando o líder atravessa um portal, o grupo inteiro vai para o mesmo jogo. Na sala de espera, */start* de todos pula a contagem regressiva, e **Jogar novamente** nos resultados mantém vocês juntos.

**Noite de Jogos.** O líder clica com o botão direito no anfitrião do palco perto do ponto inicial, ou digita */night*: cinco jogos para o grupo, uma votação para o próximo após cada partida e depois uma final entre os dois primeiros. O vencedor usa uma coroa por uma semana.

**Seu perfil.** Pressione **J**, ou digite */profile*: seu nível, seus fragmentos, os desafios diários, o desafio em dupla da semana, os troféus e seus recordes.

**Jogadores de IA.** Quando há poucas pessoas online, jogadores controlados por IA podem preencher as partidas e movimentar Le Brasier. Eles não ganham recompensas nem aparecem em rankings; suas próprias recompensas não mudam.

| Jogo | Em dupla |
|---|---|
| Replica | Copie cinco modelos na sua plataforma; a maior pontuação total vence. |
| The Wall | Desvie das paredes lado a lado; quem vencer duas rodadas leva o jogo. |
| Collapse | Mantenha-se de pé em pisos de neve que desabam sob seus pés, três rodadas. |
| The Maze | Corra o percurso do mês contra o fantasma um do outro. |
| The Pass | Faça uma ponte sobre o vazio e caia no gol do adversário; quem fizer 5 primeiro vence. |
| The Cage | Derrube o outro ou domine o centro; melhor de 7 rodadas. |
| The Descent | Desçam juntos no Abismo e voltem com o saque. |
| Bedwars | Proteja sua cama, compre no vendedor, construa uma ponte e quebre a deles; um duelo base contra base. |
| Skyblock | Expanda sua ilha a partir de um L de grama sobre o vazio: pedregulho do gerador, desafios e encomendas do céu; o nível mais alto vence. |

## Rodando seu próprio servidor

O arquivo de lançamento para Windows e Linux traz o jogo e o servidor dedicado lado a lado: bin/rustcraft-server (bin\rustcraft-server.exe no Windows). Mantenha a pasta data ao lado de bin. Inicie-o em um terminal:

**rustcraft-server --world survival --op YourName**

A opção --op torna você o primeiro operador. Em seguida, abra **duas portas UDP** no firewall e redirecione-as no roteador: a porta do jogo (8000 por padrão) e a seguinte (8001), que responde à lista de servidores. Os jogadores entram pelo seu endereço e porta do jogo.

Pare o servidor com Ctrl+C: ele salva o mundo e os jogadores e depois encerra. O mundo também é salvo a cada 60 segundos e quando um jogador sai.

### Opções do servidor

rustcraft-server --help lista todas elas. A semente, o tipo de mundo, o modo de jogo e a dificuldade se aplicam apenas quando o mundo é criado: um mundo existente mantém os seus.

| Opção | Padrão | O que faz |
|---|---|---|
| --port <port> | 8000 | A porta UDP do jogo. A lista de servidores consulta o status em porta + 1. |
| --world <name> | default | O mundo a carregar de saves/<name>, criado se não existir. |
| --seed <number> | aleatória | A semente de um mundo novo. |
| --world-type <type> | default | Para um mundo novo: default, large-biomes, archipelago ou single-biome. |
| --biome <key> | | O bioma de um mundo de bioma único, como plains. |
| --game-mode <mode> | survival | O modo de jogo dos jogadores de um mundo novo: survival ou creative. |
| --difficulty <level> | normal | Para um mundo novo: peaceful, easy, normal ou hard. |
| --max-players <count> | 64 | O máximo de jogadores simultâneos, de 1 a 64. |
| --max-render-distance <chunks> | 64 | A maior distância de renderização que um jogador pode pedir. Valores altos consomem memória do servidor. |
| --op <name> | | Torna esse jogador operador antes de o servidor iniciar. Pode ser repetida. |
| --auth <mode> | offline | offline aceita qualquer pessoa com o nome que informar; hub aceita apenas jogadores conectados a uma conta Rustcraft. |
| --public-address <host[:port]> | | O endereço que os jogadores digitam para entrar. Necessário com --auth hub. |
| --game-folder-path <path> | veja abaixo | Onde o servidor guarda seus mundos e listas. |

A pasta do jogo guarda os mundos salvos e as listas. Por padrão é ~/.local/share/rustcraft no Linux, %APPDATA%\rustcraft no Windows e ~/Library/Application Support/rustcraft no macOS. Cada mundo é uma pasta dentro de saves/.

### Com Docker

Cada versão vem com uma imagem do servidor. O mundo fica no volume:

**docker run -d --name rustcraft --read-only -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp ghcr.io/rustcraft-dev/rustcraft/rustcraft-server**

Argumentos após o nome da imagem substituem o padrão --world world --port 8000, por exemplo --world survival --seed 42 --max-players 8 --op Alice. Os logs vão para docker logs, e docker stop salva o mundo antes de encerrar.

## Operadores e permissões

Em um servidor dedicado, todos os comandos são para operadores, incluindo os de mods, exceto os abertos a todos: /list, /report, /orders e os do servidor oficial. Qualquer outra pessoa recebe "Você precisa ser operador para usar /…". Em um jogador você é sempre operador. Os comandos estão na [[guide:commands|página de comandos]].

- /op <player> e /deop <player> tornam um jogador operador ou removem essa permissão.
- /kick <player> [reason] desconecta um jogador, que vê o motivo. /ban <player> [reason] também impede sua entrada até /pardon <player>.
- /whitelist on permite apenas a entrada de jogadores na lista de permissões e de operadores. /whitelist add, remove e list gerenciam a lista; /whitelist off volta a permitir qualquer pessoa.

Os nomes são comparados sem diferenciar maiúsculas e minúsculas. Um nome com espaços vai entre aspas: /kick "Bad Guy". O servidor guarda as listas na pasta do jogo como ops.ron, banned.ron e whitelist.ron. Você também pode definir um operador escrevendo ["name"] em ops.ron enquanto o servidor estiver parado.

Em um servidor iniciado com --auth hub, as listas guardam contas em vez de nomes: um operador continua sendo operador mesmo se trocar de nome. Em um **Realm**, o dono gerencia membros e operadores pela aba Realms; lá, /op, /deop, /ban, /pardon e /whitelist apenas informam isso. /kick continua funcionando.

## O que os jogadores compartilham

- **O horário e o clima** são os mesmos para todos. /time e /weather alteram ambos para todo o servidor.
- **A dificuldade** pertence ao mundo.
- **O modo de jogo** pertence a cada jogador: /gamemode altera apenas o seu. Novos jogadores começam no modo de jogo do mundo.
- **Dormir**: uma noite só é pulada quando todos os jogadores vivos online (exceto espectadores de um minijogo) dormem em um [[Bedroll]] ao mesmo tempo; o chat conta quem está dormindo, e qualquer um pode levantar antes da manhã pulando ou se agachando. Cada jogador tem seu próprio ponto de renascimento.
- **Inventário, posição, experiência e conquistas** pertencem a cada jogador, salvos pelo mundo sob seu nome (ou sua conta em um servidor que exige conta).
- **Combate entre jogadores**: golpes, flechas, virotes de besta e machados arremessados ferem outros jogadores, a menos que a regra do mundo *pvp* esteja desativada (ela vem ativada por padrão).
- **Chat**: pressione T, digite e pressione Enter. Todos os jogadores online leem; a resposta de um comando aparece apenas para quem o digitou.

Cada jogador escolhe a distância de renderização, de 1 a 64 chunks, em Configurações > Vídeo ou com O e P. Um servidor pode conceder menos, até o limite de --max-render-distance, e a aba Vídeo informa isso.

## Discord

O servidor oficial do Discord está a um clique, no link *discord* na parte de baixo do menu principal. Enquanto o Discord está aberto no seu computador, seu perfil nele mostra que você joga rustcraft e se está nos menus, em um jogador, no multijogador ou no servidor oficial. Para ocultar isso: **Configurações**, **Interface**, "Status no Discord".
