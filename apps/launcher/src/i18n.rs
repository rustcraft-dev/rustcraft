//! The launcher's texts in English, French and Brazilian Portuguese.
//! Every field of `Texts` has a value in each language.

use crate::config::Language;

macro_rules! texts {
    ($($key:ident: $en:literal, $fr:literal, $pt:literal;)*) => {
        pub struct Texts {
            $(pub $key: &'static str,)*
        }

        pub static EN: Texts = Texts { $($key: $en,)* };
        pub static FR: Texts = Texts { $($key: $fr,)* };

        pub static PT: Texts = Texts { $($key: $pt,)* };

        /// Every text in all languages, for the tests.
        #[cfg(test)]
        pub fn pairs() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
            vec![$((stringify!($key), $en, $fr, $pt),)*]
        }
    };
}

texts! {
    launcher: "Launcher", "Launcher", "Inicializador";
    nav_wiki: "Wiki ↗", "Wiki ↗", "Wiki ↗";
    nav_discord: "Discord ↗", "Discord ↗", "Discord ↗";
    nav_settings: "Settings", "Réglages", "Configurações";
    tab_play: "Play", "Jouer", "Jogar";
    tab_installations: "Installations", "Installations", "Instalações";
    tab_patch_notes: "Release notes", "Notes de version", "Notas da versão";
    account_signed_in: "rustcraft account", "Compte rustcraft", "Conta rustcraft";
    not_signed_in: "Not signed in", "Non connecté", "Você não entrou";
    friends_open_hint: "Your friends, their requests and the players blocked", "Tes amis, leurs demandes et les joueurs bloqués", "Seus amigos, seus pedidos e os jogadores bloqueados";
    friend_show: "Show in my friends", "Voir dans mes amis", "Mostrar nos meus amigos";
    copy_name: "Copy the name", "Copier le pseudo", "Copiar nome";
    name_copied: "{} copied", "{} copié", "{} copiado";
    join: "Join", "Rejoindre", "Entrar";
    join_hint: "Play the official server and join {}", "Jouer au serveur officiel et rejoindre {}", "Jogar no servidor oficial e entrar com {}";
    join_hint_test: "Play the test server and join {}", "Jouer au serveur de test et rejoindre {}", "Jogar no servidor de teste e entrar com {}";
    downloading_version: "{} · {} %", "{} · {} %", "{} · {} %";
    show_download: "Show this download", "Voir ce téléchargement", "Mostrar este download";
    launcher_update: "Update the launcher to {}", "Mettre à jour le launcher en {}", "Atualizar o inicializador para {}";
    restart_to_update: "Restart to update", "Redémarrer pour mettre à jour", "Reiniciar para atualizar";
    restart_after_game: "Close the game first: the launcher restarts only when you ask.", "Ferme d'abord le jeu : le launcher ne redémarre que si tu le demandes.", "Feche o jogo primeiro. O inicializador só reinicia quando você pedir.";
    download_launcher: "Download the launcher {}", "Télécharger le launcher {}", "Baixar o inicializador {}";
    download_launcher_hint: "This launcher's folder cannot be written: replace it by hand.", "Le dossier de ce launcher n'est pas modifiable : remplace-le à la main.", "A pasta do inicializador está protegida contra gravação. Substitua-o manualmente.";
    startup_checking: "Looking for updates…", "Recherche de mises à jour…", "Buscando atualizações…";
    startup_downloading: "Downloading the update {} · {} %", "Téléchargement de la mise à jour {} · {} %", "Baixando a atualização {} · {} %";
    startup_verifying: "Checking the update {}", "Vérification de la mise à jour {}", "Verificando a atualização {}";
    startup_restarting: "Starting the launcher {}", "Démarrage du launcher {}", "Iniciando o inicializador {}";
    update_rolled_back: "The launcher {} did not start: back to {}", "Le launcher {} n'a pas démarré : retour au {}", "O inicializador {} não abriu. Voltando para a versão {}";
    auto_update: "Update the launcher automatically", "Mettre à jour le launcher automatiquement", "Atualizar o inicializador automaticamente";
    auto_update_hint: "At start, a new launcher is downloaded, checked and opened in place of this one. Off, it is only offered.", "Au démarrage, un nouveau launcher est téléchargé, vérifié et ouvert à la place de celui-ci. Désactivé, il est seulement proposé.", "Ao abrir, o inicializador baixa, verifica e aplica a atualização. Com a opção desativada, ele só oferece a atualização.";
    auto_update_unavailable: "This launcher cannot replace itself (a build of a developer, or a folder it cannot write): new launchers are only offered.", "Ce launcher ne peut pas se remplacer (build de développement, ou dossier non modifiable) : les nouveaux launchers sont seulement proposés.", "Este inicializador não pode se atualizar porque é uma versão de desenvolvimento ou sua pasta está protegida. As novas versões ainda serão oferecidas.";
    move_to_applications: "Drag rustcraft launcher into Applications, then open it from there: run from here, it cannot update itself.", "Glisse rustcraft launcher dans Applications, puis ouvre-le de là : lancé d'ici, il ne peut pas se mettre à jour.", "Arraste o rustcraft launcher para a pasta Aplicativos e abra-o por lá para receber atualizações.";
    offline: "Offline: last known versions", "Hors ligne : dernières versions connues", "Offline: últimas versões conhecidas";
    play: "PLAY", "JOUER", "JOGAR";
    install: "INSTALL", "INSTALLER", "INSTALAR";
    update: "UPDATE", "METTRE À JOUR", "ATUALIZAR";
    playing: "PLAYING", "EN JEU", "JOGANDO";
    size_to_download: "{} to download", "{} à télécharger", "{} para baixar";
    downloading_progress: "Downloading {} % · {} / {}", "Téléchargement {} % · {} / {}", "Baixando {} % · {} / {}";
    stage_verify: "Checking the SHA-256", "Vérification du SHA-256", "Verificando o SHA-256";
    stage_unpack: "Unpacking", "Décompression", "Descompactando";
    cancel: "Cancel", "Annuler", "Cancelar";
    resumes_later: "An interrupted download resumes where it stopped.", "Un téléchargement interrompu reprend où il s'était arrêté.", "Se o download for interrompido, ele continua de onde parou.";
    read_patch_notes: "Read the release notes", "Lire les notes de version", "Ler as notas da versão";
    manage_installations: "Manage installations", "Gérer les installations", "Gerenciar instalações";
    channel_stable: "Stable", "Stable", "Estável";
    channel_nightly: "Nightly", "Nightly", "Experimental";
    channel_older: "Older version", "Ancienne version", "Versão antiga";
    older_versions: "Older versions", "Anciennes versions", "Versões antigas";
    older_range: "{} to {} · {} versions", "{} à {} · {} versions", "{} a {} · {} versões";
    older_shortcut_hint: "Every version of the game since the first, played alone, each in its own folder", "Toutes les versions du jeu depuis la première, en solo, chacune dans son propre dossier", "Todas as versões do jogo desde a primeira, para um jogador, cada uma em sua própria pasta";
    solo: "solo", "solo", "solo";
    play_older: "PLAY {}", "JOUER À {}", "JOGAR {}";
    older_solo_only: "An older version plays alone: no official server, no friend to join.", "Une ancienne version se joue en solo : ni serveur officiel, ni ami à rejoindre.", "Uma versão antiga é só para um jogador: sem servidor oficial nem amigos para entrar.";
    older_banner_before: "Older version: solo only. The official server and friends did not exist yet. Your worlds of this version stay in its folder.", "Ancienne version : solo seulement. Le serveur officiel et les amis n'existaient pas encore. Tes mondes de cette version restent dans son dossier.", "Versão antiga: só para um jogador. O servidor oficial e os amigos ainda não existiam. Seus mundos desta versão ficam na pasta dela.";
    older_banner_after: "Older version: solo only. Its official server and accounts no longer run. Your worlds of this version stay in its folder.", "Ancienne version : solo seulement. Son serveur officiel et ses comptes ne tournent plus. Tes mondes de cette version restent dans son dossier.", "Versão antiga: só para um jogador. O servidor oficial e as contas dela não funcionam mais. Seus mundos desta versão ficam na pasta dela.";
    older_back: "← Installations", "← Installations", "← Instalações";
    older_show_unavailable: "Show the unavailable versions", "Afficher les versions indisponibles", "Mostrar as versões indisponíveis";
    older_released: "released on {}", "sortie le {}", "lançada em {}";
    older_signed: "Signed by the Forge · worlds in a folder of its own", "Signée par la Forge · mondes dans un dossier à part", "Assinada pela Forge · mundos numa pasta própria";
    older_unavailable: "unavailable", "indisponible", "indisponível";
    older_not_for_system: "No build for this system", "Pas de build pour ce système", "Sem versão para este sistema";
    older_full_notes: "Full notes", "Notes complètes", "Notas completas";
    older_none: "No older version is listed yet.", "Aucune ancienne version n'est encore listée.", "Nenhuma versão antiga na lista ainda.";
    older_folder_apart: "An older version always keeps its worlds apart.", "Une ancienne version garde toujours ses mondes à part.", "Uma versão antiga sempre guarda seus mundos à parte.";
    older_patched: "Patched to build or start again: {}", "Corrigée pour se construire ou démarrer à nouveau : {}", "Corrigida para compilar ou abrir de novo: {}";
    reading_index: "Reading the list of versions…", "Lecture de la liste des versions…", "Carregando a lista de versões…";
    no_version_for_installation: "No version to play for this installation.", "Aucune version à jouer pour cette installation.", "Nenhuma versão para jogar para esta instalação.";
    search_installations: "Search installations", "Chercher une installation", "Pesquisar instalações";
    sort_by: "Sort by", "Trier par", "Ordenar por";
    sort_last_played: "Last played", "Dernière partie", "Última vez que jogou";
    sort_name: "Name", "Nom", "Nome";
    new_installation: "New installation", "Nouvelle installation", "Nova instalação";
    no_installation_found: "No installation matches.", "Aucune installation ne correspond.", "Nenhuma instalação encontrada.";
    downloading_percent: "downloading {} %", "téléchargement {} %", "baixando {} %";
    last_played: "played {}", "jouée {}", "Última sessão {}";
    never_played: "never played", "jamais lancée", "Nunca jogou";
    no_version_yet: "no version yet", "pas encore de version", "Ainda sem versão";
    play_short: "Play", "Jouer", "Jogar";
    playing_short: "Playing", "En jeu", "Jogando";
    section_shortcuts: "Shortcuts", "Raccourcis", "Atalhos";
    section_installations: "My installations", "Mes installations", "Minhas instalações";
    shortcut_hint: "Plays the newest version of its channel. The first game of a version adds an installation of it to My installations.", "Joue la dernière version de son canal. La première partie d'une version en ajoute une installation à Mes installations.", "Abre a versão mais recente do canal. Ao jogar pela primeira vez, a versão aparece em Minhas instalações.";
    no_installation_yet: "Play a shortcut, or make an installation: it comes here.", "Joue un raccourci, ou crée une installation : elle apparaîtra ici.", "Abra um atalho ou crie uma instalação para vê-la aqui.";
    remove_old_nightly: "Remove an old nightly", "Retirer une ancienne nightly", "Remover uma versão experimental antiga";
    remove_old_nightlies: "Remove {} old nightlies", "Retirer {} anciennes nightlies", "Remover {} versões experimentais antigas";
    remove_old_nightlies_hint: "Not played for more than two weeks", "Pas jouées depuis plus de deux semaines", "Sem jogar há mais de duas semanas";
    remove_nightlies_title: "Remove the old nightlies?", "Retirer les anciennes nightlies ?", "Remover as versões experimentais antigas?";
    remove_nightlies_body: "Their worlds stay in the folder they played in. Their versions can then go with Make room.", "Leurs mondes restent dans le dossier où elles jouaient. Leurs versions pourront ensuite partir avec Faire de la place.", "Seus mundos ficam nas pastas onde você jogou. Depois, use Liberar espaço para remover essas versões.";
    open_folder: "Open the game folder", "Ouvrir le dossier du jeu", "Abrir pasta do jogo";
    more_actions: "More actions", "Plus d'actions", "Mais ações";
    edit: "Edit", "Modifier", "Editar";
    duplicate: "Duplicate", "Dupliquer", "Duplicar";
    copy_of: "{} (copy)", "{} (copie)", "{} (cópia)";
    delete: "Delete", "Supprimer", "Excluir";
    edit_installation: "Edit installation", "Modifier l'installation", "Editar instalação";
    new_installation_name: "My installation", "Mon installation", "Minha instalação";
    icon: "Icon", "Icône", "Ícone";
    name: "Name", "Nom", "Nome";
    version: "Version", "Version", "Versão";
    choose_version: "Choose a version", "Choisir une version", "Escolher versão";
    installed: "installed", "installée", "instalado";
    game_folder: "Game folder", "Dossier du jeu", "Pasta do jogo";
    folder_own: "Its own folder", "Un dossier à elle", "Uma pasta própria";
    folder_copy: "Its own folder, with a copy of the game folder's worlds", "Un dossier à elle, avec une copie des mondes du dossier du jeu", "Uma pasta própria com uma cópia dos mundos";
    folder_share: "The folder of another installation", "Le dossier d'une autre installation", "Pasta de outra instalação";
    folder_default: "The game's default folder", "Le dossier par défaut du jeu", "Pasta padrão do jogo";
    more_options: "More options", "Plus d'options", "Mais opções";
    game_arguments: "Game arguments", "Arguments du jeu", "Argumentos do jogo";
    before_older_worlds: "Before this version opens older worlds", "Avant que cette version ouvre des mondes plus anciens", "Antes de abrir mundos de versões anteriores";
    policy_ask: "Ask", "Demander", "Perguntar";
    policy_backup: "Back them up", "Les sauvegarder", "Criar backup";
    policy_play: "Play without a backup", "Jouer sans sauvegarde", "Jogar sem um backup";
    save: "Save", "Enregistrer", "Salvar";
    create: "Create", "Créer", "Criar";
    worlds_copied: "{} worlds copied", "{} mondes copiés", "{} mundos copiados";
    copy_failed: "Copy failed", "La copie a échoué", "A cópia falhou";
    all_patch_notes: "← All release notes", "← Toutes les notes", "← Todas as notas da versão";
    newer: "Newer →", "Plus récente →", "Mais recente →";
    older: "← Older", "← Plus ancienne", "← Mais antiga";
    news_of_nightly: "What's new in the nightly of {}", "Nouveautés de la nightly du {}", "Novidades na versão experimental de {}";
    news_of_version: "What's new in {}", "Nouveautés de la {}", "O que há de novo em {}";
    release_page: "Release page", "Page de la version", "Página da versão";
    notes_unreachable: "The notes cannot be read", "Les notes sont illisibles", "Não foi possível carregar as notas";
    no_notes: "No notes to read yet.", "Pas encore de notes à lire.", "Ainda não há notas para ler.";
    index_unreachable: "The list of versions cannot be read", "La liste des versions est illisible", "Não foi possível carregar a lista de versões";
    protocol_changed: "This version changes the network protocol: it only joins servers that speak it too.", "Cette version change le protocole réseau : elle ne rejoint que les serveurs qui le parlent aussi.", "Esta versão altera o protocolo de rede e só se conecta a servidores que usam o mesmo protocolo.";
    settings_launcher: "Launcher", "Launcher", "Inicializador";
    settings_folder: "Files", "Fichiers", "Arquivos";
    settings_about: "About", "À propos", "Sobre";
    language: "Language", "Langue", "Idioma";
    language_system: "System", "Système", "Idioma do sistema";
    show_nightly: "Show nightly builds", "Afficher les nightlies", "Mostrar versões experimentais";
    reduced_motion: "Reduced animations", "Animations réduites", "Reduzir animações";
    reduced_motion_hint: "Buttons, pages and windows change at once, without transitions.", "Les boutons, pages et fenêtres changent d'un coup, sans transition.", "Botões, páginas e janelas mudam sem transições.";
    show_nightly_hint: "In the release notes and the versions of an installation.", "Dans les notes de version et les versions d'une installation.", "Nas notas da versão e na lista de versões de uma instalação.";
    launcher_folder: "Launcher folder", "Dossier du launcher", "Pasta do inicializador";
    open: "Open", "Ouvrir", "Abrir";
    fonts_credit: "Font: rustcraft regular, the game's.", "Police : rustcraft regular, celle du jeu.", "Fonte: rustcraft regular, do jogo.";
    older_worlds_title: "{} worlds come from an older version", "{} mondes viennent d'une version plus ancienne", "{} mundos são de uma versão anterior";
    older_worlds_explain: "Before {} opens this folder: the game saves these worlds in its own format as soon as you open them, and older versions then refuse them.", "Avant que {} ouvre ce dossier : le jeu enregistre ces mondes dans son format dès que tu les ouvres, et les versions plus anciennes les refusent ensuite.", "Ao abrir esta pasta com {}, o jogo salva os mundos no formato atual. Versões anteriores do jogo deixarão de abri-los.";
    format_n: "format {}", "format {}", "formato {}";
    format_unknown: "format unknown", "format inconnu", "formato desconhecido";
    backup_then_play: "Back them up, then play (recommended)", "Les sauvegarder, puis jouer (recommandé)", "Fazer backup e jogar (recomendado)";
    play_without_backup: "Play without a backup", "Jouer sans sauvegarde", "Jogar sem um backup";
    always_for_installation: "Always do so for this installation", "Toujours faire ainsi pour cette installation", "Sempre fazer isso nesta instalação";
    backups_kept: "Backups kept: the last 3 of each world, in backups/.", "Sauvegardes gardées : les 3 dernières par monde, dans backups/.", "Os 3 últimos backups de cada mundo ficam em backups/.";
    backup_and_play: "Back up and play", "Sauvegarder et jouer", "Fazer backup e jogar";
    game_stopped: "rustcraft stopped", "rustcraft s'est arrêté", "rustcraft foi encerrado";
    exit_code: "exit code {}", "code {}", "código de saída {}";
    killed: "killed", "tué", "Processo encerrado";
    after_minutes: "after {} min of play", "après {} min de jeu", "após {} min de jogo";
    end_of_log: "End of the log · {}", "Fin du journal · {}", "Fim do log · {}";
    relaunch: "Relaunch", "Relancer", "Abrir novamente";
    play_previous: "Play {}", "Jouer la {}", "Jogar {}";
    same_worlds: "Installed already, same worlds", "Déjà installée, mêmes mondes", "Já instalados, os mesmos mundos";
    copy_report: "Copy the report", "Copier le rapport", "Copiar relatório";
    copied: "Copied", "Copié", "Copiado";
    copy_report_hint: "Version, commit, system and end of the log, ready to paste in an issue", "Version, commit, système et fin du journal, prêts à coller dans une issue", "Copia a versão, o commit, o sistema e o fim do log para um relatório de erro";
    open_log: "Open the whole log", "Ouvrir le journal complet", "Abrir log completo";
    report_on_discord: "Report on Discord", "Signaler sur Discord", "Relatar no Discord";
    community: "The players and the news:", "Les joueurs et les nouvelles :", "Os jogadores e as novidades:";
    close: "Close", "Fermer", "Fechar";
    delete_title: "Delete {}?", "Supprimer {} ?", "Excluir {}?";
    delete_explain: "The installation goes; its version stays on disk until no installation uses it.", "L'installation disparaît ; sa version reste sur le disque tant qu'une autre l'utilise.", "Remove a instalação da lista. A versão fica no disco enquanto outra instalação a usar.";
    delete_blocked: "{} installations share its folder: point them elsewhere first.", "{} installations partagent son dossier : change-les d'abord.", "As instalações {} usam a mesma pasta. Altere as pastas delas primeiro.";
    delete_worlds_too: "Delete its worlds too", "Supprimer aussi ses mondes", "Excluir os mundos também";
    save_failed: "The settings cannot be saved", "Impossible d'enregistrer les réglages", "As configurações não podem ser salvas";
    unknown_version: "Unknown version", "Version inconnue", "Versão desconhecida";
    no_build_for_system: "This version has no build for this system.", "Cette version n'a pas de build pour ce système.", "Esta versão não está disponível para este sistema.";
    already_running: "This installation is in game already.", "Cette installation est déjà en jeu.", "Esta instalação já está em execução.";
    no_index_yet: "The list of versions is not read yet: check the connection.", "La liste des versions n'est pas encore lue : vérifie la connexion.", "A lista de versões ainda não carregou. Verifique a conexão.";
    official_plays_stable: "The official server plays the stable: launch Stable to join it.", "Le serveur officiel joue la stable : lance Stable pour le rejoindre.", "O servidor oficial roda a versão estável: abra a Stable para entrar nele.";
    no_build_for_test: "No nightly speaks the test server's protocol yet.", "Aucune nightly ne parle encore le protocole du serveur de test.", "Nenhuma nightly é compatível com o protocolo do servidor de teste ainda.";
    nightly_on_test: "The nightly plays on the test server, test.rustcraft.dev: its worlds may be wiped at any time.", "La nightly joue sur le serveur de test, test.rustcraft.dev : ses mondes peuvent être effacés à tout moment.", "A nightly roda no servidor de teste, test.rustcraft.dev: os mundos dele podem ser apagados a qualquer momento.";
    worlds_too_new: "{} worlds come from a newer version: this one will not open them.", "{} mondes viennent d'une version plus récente : celle-ci ne les ouvrira pas.", "{} mundos são de uma versão mais recente e não podem ser abertos nesta versão.";
    backup_failed: "Backup failed for", "Sauvegarde impossible pour", "Não foi possível fazer backup de";
    settings_sync_failed: "The shared settings could not be copied", "Les réglages partagés n'ont pas pu être copiés", "Não foi possível copiar as configurações compartilhadas";
    launch_failed: "The game cannot start", "Le jeu ne peut pas démarrer", "Não foi possível iniciar o jogo";
    open_failed: "Cannot open", "Impossible d'ouvrir", "Não é possível abrir";
    install_failed: "Installation failed for", "Installation impossible pour", "Falha ao instalar";
    update_failed: "The launcher update failed", "La mise à jour du launcher a échoué", "A atualização do inicializador falhou";
    join_needs_newer: "This version of the game cannot join a friend at start: it opens on the official server.", "Cette version du jeu ne sait pas rejoindre un ami au lancement : elle ouvre le serveur officiel.", "Esta versão abre no servidor oficial. Atualize o jogo para entrar direto na partida do seu amigo.";
    just_now: "just now", "à l'instant", "agora mesmo";
    minutes_ago: "{} min ago", "il y a {} min", "há {} min";
    hours_ago: "{} h ago", "il y a {} h", "há {} h";
    days_ago: "{} days ago", "il y a {} jours", "há {} dias";
    // The rustcraft account: the sign-in screen and the menu of the side bar
    log_in_hint: "Log in or create an account", "Se connecter ou créer un compte", "Entrar ou criar uma conta";
    sign_in_title: "Log in", "Connexion", "Entrar";
    sign_up_title: "Create an account", "Créer un compte", "Criar uma conta";
    sign_in_intro: "Your account keeps your name and your friends on every server.", "Ton compte garde ton nom et tes amis sur tous les serveurs.", "Sua conta mantém seu nome e sua lista de amigos em todos os servidores.";
    account_service: "Account service · {}", "Service de comptes · {}", "Serviço de conta · {}";
    username: "Username", "Nom d'utilisateur", "Nome de usuário";
    password: "Password", "Mot de passe", "Senha";
    confirm_password: "Confirm the password", "Confirmer le mot de passe", "Confirmar senha";
    log_in: "Log in", "Se connecter", "Entrar";
    create_account: "Create the account", "Créer le compte", "Criar a conta";
    logging_in: "Logging in…", "Connexion…", "Entrando…";
    creating_account: "Creating the account…", "Création du compte…", "Criando a conta...";
    no_account_yet: "No account yet?", "Pas encore de compte ?", "Ainda não tem conta?";
    create_one: "Create an account", "Créer un compte", "Criar uma conta";
    have_account: "Already have an account?", "Déjà un compte ?", "Já tem uma conta?";
    log_in_instead: "Log in", "Se connecter", "Entrar";
    play_without_account: "Play without an account", "Jouer sans compte", "Jogar sem conta";
    offline_still_works: "Solo worlds never need an account.", "Les mondes solo n'ont jamais besoin de compte.", "Você pode jogar sozinho sem uma conta.";
    username_rules: "3 to 20 letters, digits or _", "3 à 20 lettres, chiffres ou _", "De 3 a 20 letras, números ou _";
    password_rules: "At least {} characters", "Au moins {} caractères", "Pelo menos {} caracteres";
    password_too_long: "At most {} characters", "Au plus {} caractères", "No máximo {} caracteres";
    enter_username: "Enter your username", "Entre ton nom d'utilisateur", "Digite seu nome de usuário";
    enter_password: "Enter your password", "Entre ton mot de passe", "Digite sua senha";
    passwords_differ: "The passwords differ", "Les mots de passe diffèrent", "As senhas diferem";
    bad_credentials: "Wrong username or password", "Nom d'utilisateur ou mot de passe incorrect", "Nome de usuário ou senha incorretos";
    username_taken: "This name is taken", "Ce nom est déjà pris", "Este nome já está em uso";
    rate_limited: "Too many attempts: try again in a moment", "Trop d'essais : réessaie dans un moment", "Muitas tentativas: tente novamente em um momento";
    signups_closed: "Account creation is closed for now", "La création de comptes est fermée pour le moment", "A criação de conta está encerrada por enquanto";
    account_unreachable: "Cannot reach the account service at {}", "Impossible de joindre le service de comptes {}", "Não é possível acessar o serviço de conta no {}";
    hub_malformed: "The account service sent an unexpected answer", "Le service de comptes a envoyé une réponse inattendue", "O serviço de conta enviou uma resposta inesperada";
    account_save_failed: "The account could not be saved", "Impossible d'enregistrer le compte", "A conta não pôde ser salva";
    logged_in_as: "Logged in as {}", "Connecté en tant que {}", "Você entrou como {}";
    logged_out: "Logged out", "Déconnecté", "Você saiu da conta";
    log_out: "Log out", "Se déconnecter", "Sair";
    recovery_title: "Your recovery code", "Ton code de récupération", "Seu código de recuperação";
    recovery_explain: "It is the only way back into the account if you forget the password. It is shown once: write it down somewhere safe.", "C'est le seul moyen de retrouver le compte si tu oublies le mot de passe. Il n'est affiché qu'une fois : note-le en lieu sûr.", "Você precisa deste código para recuperar a conta se esquecer a senha. Ele só aparece uma vez. Guarde-o em um local seguro.";
    copy_code: "Copy the code", "Copier le code", "Copiar código";
    wrote_it_down: "I wrote it down", "Je l'ai noté", "Já anotei";
    months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec", "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.", "jan fev mar abr mai jun jul ago set out nov dez";
    date: "%m %d, %y", "%d %m %y", "%d/%m/%y";
    // The account page, after rustcraft.dev/account/; the friends in the game's words
    account_loading: "Loading your account…", "Chargement de ton compte…", "Carregando sua conta…";
    account_failed: "Cannot read your account", "Impossible de lire ton compte", "Não é possível ler a sua conta";
    try_again: "Try again", "Réessayer", "Tente novamente";
    account_signed_out: "Log in to see your account, your friends and your worlds in the cloud.", "Connecte-toi pour voir ton compte, tes amis et tes mondes dans le cloud.", "Faça login para ver sua conta, seus amigos e seus mundos na nuvem.";
    account_on_web: "Also in a browser: {}", "Aussi dans un navigateur : {}", "Também em um navegador: {}";
    account_since: "Since {}", "Depuis le {}", "Desde {}";
    account_skin: "Skin: {}", "Skin : {}", "Skin: {}";
    stat_played: "Played", "Parties", "Partidas";
    stat_won: "Won", "Victoires", "Vitórias";
    stat_coins: "Coins", "Pièces", "Moedas";
    admin: "Admin", "Admin", "Admin";
    admin_hint: "Open the web admin in the browser", "Ouvrir l'admin web dans le navigateur", "Abrir o painel de administração no navegador";
    friends_title: "Friends", "Amis", "Amigos";
    friends_online_count: "{} online", "{} en ligne", "{} online";
    add_friend_placeholder: "Add a friend by username", "Ajouter un ami par son pseudo", "Adicionar um amigo por nome de usuário";
    add_friend: "Add", "Ajouter", "Adicionar";
    sending: "Sending…", "Envoi…", "Enviando...";
    tab_friends_count: "Friends ({})", "Amis ({})", "Amigos ({})";
    tab_requests: "Requests", "Demandes", "Pedidos";
    tab_requests_count: "Requests ({})", "Demandes ({})", "Pedidos ({})";
    tab_blocked: "Blocked", "Bloqués", "Bloqueados";
    group_online: "Online", "En ligne", "Online";
    group_offline: "Offline", "Hors ligne", "Offline";
    group_received: "Received", "Reçues", "Recebidos";
    group_sent: "Sent", "Envoyées", "Enviados";
    incoming_line: "Wants to be your friend · {}", "Veut devenir ton ami · {}", "Quer ser seu amigo · {}";
    outgoing_line: "Request sent {}", "Demande envoyée {}", "Pedido enviado · {}";
    blocked_line: "Blocked", "Bloqué", "Bloqueado";
    accept: "Accept", "Accepter", "Aceitar";
    decline: "Decline", "Refuser", "Recusar";
    block: "Block", "Bloquer", "Bloquear";
    unblock: "Unblock", "Débloquer", "Desbloquear";
    remove: "Remove", "Retirer", "Remover";
    remove_title: "Remove {} from your friends?", "Retirer {} de tes amis ?", "Remover {} de seus amigos?";
    remove_body: "You can send them a request again later.", "Tu pourras lui renvoyer une demande plus tard.", "Você pode enviar um pedido novamente mais tarde.";
    block_title: "Block {}?", "Bloquer {} ?", "Bloquear {}?";
    block_body: "They will no longer be your friend, and cannot send you requests or invites.", "Ce joueur ne sera plus ton ami et ne pourra plus t'envoyer de demandes ni d'invitations.", "Essa pessoa sairá da sua lista de amigos e não poderá enviar pedidos ou convites.";
    request_sent: "Request sent to {}", "Demande envoyée à {}", "Pedido enviado para {}";
    now_friends: "You and {} are friends now", "{} et toi êtes maintenant amis", "Você e {} são amigos agora";
    request_declined: "Request of {} declined", "Demande de {} refusée", "Pedido de {} recusado";
    request_cancelled: "Request to {} cancelled", "Demande à {} annulée", "Pedido de {} cancelado";
    friend_removed: "{} is no longer your friend", "{} n'est plus ton ami", "{} não é mais seu amigo";
    player_blocked: "{} is blocked", "{} est bloqué", "{} está bloqueado";
    player_unblocked: "{} is no longer blocked", "{} n'est plus bloqué", "{} não está mais bloqueado";
    saved: "Saved", "Enregistré", "Salvo";
    yourself: "That is you", "C'est toi", "Esse é você";
    no_such_player: "No player is called {}", "Aucun joueur ne s'appelle {}", "Nenhum jogador com o nome {}";
    requests_closed: "This player does not take friend requests", "Ce joueur n'accepte pas les demandes d'ami", "Este jogador não aceita pedidos de amigos";
    too_many_friends: "Too many friends or requests waiting: remove some first", "Trop d'amis ou de demandes en attente : retires-en d'abord", "Há muitos amigos ou pedidos pendentes. Remova alguns primeiro.";
    friends_rate_limited: "Too many requests at once: try again in a few minutes", "Trop de demandes d'un coup : réessaie dans quelques minutes", "Muitos pedidos de uma só vez: tente novamente em poucos minutos";
    not_friends: "You are not friends with this player", "Tu n'es pas ami avec ce joueur", "Você não é amigo deste jogador";
    friends_failed: "Cannot list your friends", "Impossible d'afficher tes amis", "Não foi possível listar seus amigos";
    empty_friends: "No friends yet", "Pas encore d'amis", "Ainda não há amigos";
    empty_friends_line: "Add a friend by their username above: once they accept, you can join each other.", "Ajoute un ami par son pseudo ci-dessus : une fois accepté, vous pourrez vous rejoindre.", "Adicione um amigo pelo nome de usuário. Quando ele aceitar, vocês poderão jogar juntos.";
    empty_requests: "No requests", "Aucune demande", "Nenhum pedido";
    empty_requests_line: "Friend requests show here.", "Les demandes d'ami s'affichent ici.", "Os pedidos de amizade aparecem aqui.";
    empty_blocked: "Nobody is blocked", "Personne n'est bloqué", "Ninguém está bloqueado";
    empty_blocked_line: "A player you block can no longer send you requests or invites.", "Un joueur bloqué ne peut plus t'envoyer de demandes ni d'invitations.", "Um jogador que você bloqueia não pode mais enviar solicitações ou convites.";
    friends_since_today: "Friends since today", "Amis depuis aujourd'hui", "Amigos desde hoje";
    friends_for_a_day: "Friends for a day", "Amis depuis un jour", "Amigos há um dia";
    friends_for_days: "Friends for {} days", "Amis depuis {} jours", "Amigos há {} dias";
    friends_foot: "Join your friends from the list at the left, and invite them from the game.", "Rejoins tes amis depuis la liste à gauche, et invite-les depuis le jeu.", "Entre na partida de um amigo pela lista à esquerda. Você pode convidá-lo pelo jogo.";
    presence_offline: "Offline", "Hors ligne", "Offline";
    presence_seen: "Offline · seen {}", "Hors ligne · vu {}", "Offline · visto {}";
    presence_menus: "In the menus", "Dans les menus", "Nos menus";
    presence_solo: "Playing alone", "Joue en solo", "Jogando sozinho";
    presence_lobby: "In the lobby of the official server", "Dans le lobby du serveur officiel", "No lobby do servidor oficial";
    presence_game: "Playing {}", "Joue à {}", "Jogando {}";
    presence_realm: "In the realm \"{}\"", "Dans le realm « {} »", "No Realm \"{}\"";
    presence_a_realm: "In a realm", "Dans un realm", "Em um Realm";
    presence_hosting: "Hosting their world · {}/{}", "Accueille dans son monde · {}/{}", "Hospedando seu mundo · {}/{}";
    presence_guest: "In {}'s world", "Dans le monde de {}", "No mundo de {}";
    presence_guest_hidden: "In a friend's world", "Dans le monde d'un ami", "No mundo de um amigo";
    presence_elsewhere: "On another server", "Sur un autre serveur", "Em outro servidor";
    presence_sidebar_menus: "In the menus", "Dans le menu", "No menu";
    presence_sidebar_lobby: "Official server lobby", "Lobby du serveur officiel", "Lobby do servidor oficial";
    presence_sidebar_realm: "Realm \"{}\"", "Realm « {} »", "Realm \"{}\"";
    presence_waiting: "{} · waiting", "{} · en attente", "{} · aguardando";
    presence_online: "Online", "En ligne", "Online";
    friend_settings: "Friend settings", "Réglages des amis", "Configurações de amizade";
    accept_requests: "Accept friend requests", "Accepter les demandes d'ami", "Aceitar pedidos de amizade";
    appear_offline: "Appear offline", "Apparaître hors ligne", "Aparecer offline";
    appear_offline_note: "Appearing offline, you can still join your friends, but they cannot join you.", "Hors ligne, tu peux toujours rejoindre tes amis, mais eux ne peuvent pas te rejoindre.", "Você ainda pode entrar na partida dos seus amigos, mas eles não podem entrar na sua.";
    cloud_title: "Worlds in the cloud", "Mondes dans le cloud", "Mundos na nuvem";
    cloud_count: "{} of {}", "{} sur {}", "{} de {}";
    cloud_none: "None yet. Turn a world's cloud on in the game, under Singleplayer.", "Aucun pour l'instant. Active le cloud d'un monde dans le jeu, sous Solo.", "Ainda não há mundos na nuvem. Ative a opção de nuvem do mundo no modo Um jogador.";
    cloud_admins_only: "Only admins can keep worlds in the cloud for now.", "Seuls les admins peuvent garder des mondes dans le cloud pour l'instant.", "Somente administradores podem manter mundos na nuvem por enquanto.";
    cloud_failed: "Cannot list your worlds in the cloud", "Impossible d'afficher tes mondes dans le cloud", "Não foi possível listar seus mundos na nuvem";
    cloud_used: "{} of {} used, backups included", "{} sur {} utilisés, sauvegardes comprises", "{} de {} usados, incluindo backups";
    backup_kept: "backup kept", "sauvegarde gardée", "backup mantido";
    download: "Download", "Télécharger", "Baixar";
    downloading_world: "Downloading…", "Téléchargement…", "Baixando…";
    world_saved: "Saved to {}", "Enregistré dans {}", "Salvo em {}";
    world_download_failed: "The world could not be downloaded", "Le monde n'a pas pu être téléchargé", "O mundo não pôde ser baixado";
    delete_world_title: "Delete \"{}\" from the cloud?", "Supprimer « {} » du cloud ?", "Excluir \"{}\" da nuvem?";
    delete_world_body: "Its backup goes with it.", "Sa sauvegarde part avec lui.", "O backup desse mundo também será excluído.";
    world_deleted: "\"{}\" deleted from the cloud", "« {} » supprimé du cloud", "\"{}\" excluído da nuvem";
    // Play, installations, windows (finish pass B1)
    launching: "LAUNCHING…", "LANCEMENT…", "INICIANDO…";
    playing_for: "IN GAME · {} MIN", "EN JEU · {} MIN", "EM JOGO · {} MIN";
    picture: "Picture", "Image", "Imagem";
    requests_waiting: "{} friend requests", "{} demandes d'ami", "{} pedidos";
    request_waiting: "1 friend request", "1 demande d'ami", "1 pedido";
    sort_custom: "Custom", "Personnalisé", "Personalizado";
    not_downloaded: "to download", "à télécharger", "Não baixado";
    no_worlds: "no worlds", "aucun monde", "Nenhum mundo";
    one_world: "1 world", "1 monde", "1 mundo";
    n_worlds: "{} worlds", "{} mondes", "{} mundos";
    card_folder_own: "own folder", "dossier à elle", "pasta própria";
    card_folder_shared_by: "own folder, shared with {} more", "dossier à elle, partagé avec {} autres", "pasta própria, compartilhada com mais {}";
    card_folder_shared_with: "folder of {}", "dossier de {}", "pasta de {}";
    card_folder_default: "game's default folder", "dossier par défaut du jeu", "pasta padrão do jogo";
    storage_versions: "Versions", "Versions", "Versões";
    storage_worlds: "Worlds", "Mondes", "Mundos";
    storage_backups: "Backups", "Sauvegardes", "Backups";
    measuring: "Measuring the space used…", "Mesure de la place prise…", "Calculando o espaço usado…";
    free_space: "Make room", "Faire de la place", "Liberar espaço";
    free_space_hint: "Remove the {} versions no installation uses", "Supprimer les {} versions qu'aucune installation n'utilise", "Remover {} versões que nenhuma instalação usa";
    free_space_title: "Make room", "Faire de la place", "Liberar espaço";
    free_space_explain: "These versions are on the disk, and no installation runs them. Worlds and backups stay.", "Ces versions sont sur le disque, et aucune installation ne les lance. Les mondes et les sauvegardes restent.", "Nenhuma instalação usa estas versões. A remoção preserva os mundos e os backups.";
    free_space_nothing: "Every version on the disk is used by an installation.", "Chaque version sur le disque sert à une installation.", "Todas as versões no disco são usadas por alguma instalação.";
    free_space_button: "Remove · {}", "Supprimer · {}", "Remover · {}";
    free_space_done: "{} versions removed", "{} versions supprimées", "{} versões removidas";
    unsaved_changes: "Unsaved changes", "Modifications non enregistrées", "Mudanças não salvas";
    unsaved_keys: "Enter saves, Escape cancels", "Entrée enregistre, Échap annule", "Enter salva, Esc cancela";
    new_installation_unsaved: "New installation", "Nouvelle installation", "Nova instalação";
    create_keys: "Enter creates it, Escape cancels", "Entrée la crée, Échap annule", "Enter cria, Esc cancela";
    no_worlds_yet: "No worlds in this folder yet.", "Pas encore de monde dans ce dossier.", "Ainda não há mundos nesta pasta.";
    delete_stays: "Its folder stays on the disk: {}", "Son dossier reste sur le disque : {}", "Sua pasta permanece no disco: {}";
    delete_stays_measured: "Its folder stays on the disk: {} ({}, {} worlds).", "Son dossier reste sur le disque : {} ({}, {} mondes).", "A pasta fica no disco: {} ({}, {} mundos).";
    delete_folder_goes: "Its folder goes too, with its worlds.", "Son dossier part aussi, avec ses mondes.", "A pasta e seus mundos também serão excluídos.";
    keep: "Keep", "Garder", "Manter";
    report_copied: "Report copied: paste it in an issue", "Rapport copié : colle-le dans une issue", "Relatório copiado. Cole-o no seu relato de erro.";
    // Notes, news, settings, sign-in (finish pass B2)
    yesterday: "yesterday", "hier", "Ontem";
    on_day: "on {}", "le {}", "em {}";
    at_time: "{}, {} UTC", "{}, {} UTC", "{}, {} UTC";
    filter_stable: "Stable", "Stable", "Estável";
    filter_nightly: "Nightly", "Nightly", "Experimental";
    filter_older: "Older versions", "Anciennes versions", "Versões antigas";
    search_notes: "Search the notes", "Chercher dans les notes", "Pesquisar as notas";
    no_match: "No version says \"{}\".", "Aucune version ne parle de « {} ».", "Nenhuma versão diz \"{}\".";
    searching_notes: "Reading the notes of every version…", "Lecture des notes de chaque version…", "Carregando as notas de todas as versões…";
    count_new: "{} new", "{} nouveautés", "{} novidades";
    count_fixes: "{} fixes", "{} corrections", "{} correções";
    count_other: "{} other changes", "{} autres changements", "{} outras mudanças";
    count_new_one: "1 new", "1 nouveauté", "1 novidade";
    count_fix_one: "1 fix", "1 correction", "1 correção";
    count_other_one: "1 other change", "1 autre changement", "1 outra mudança";
    version_installed: "Installed", "Installée", "Instalado";
    not_installed: "Not installed yet", "Pas encore installée", "Ainda não instalado";
    install_version: "Install", "Installer", "Instalar";
    play_version: "Play", "Jouer", "Jogar";
    contents: "Contents", "Sommaire", "Conteúdo";
    new_badge: "New", "Nouveau", "Novo";
    official_network: "Official network: {} online, {} games", "Réseau officiel : {} en ligne, {} parties", "Rede oficial: {} online, {} jogos";
    test_network: "Test server: {} online, {} games", "Serveur de test : {} en ligne, {} parties", "Servidor de teste: {} online, {} jogos";
    after_launch: "When the game starts", "Au lancement du jeu", "Quando o jogo começa";
    after_keep: "Stay open", "Rester ouvert", "Manter aberto";
    after_minimize: "Minimize", "Réduire", "Minimizar";
    after_close: "Close", "Fermer", "Fechar";
    reopen_after_game: "Bring the launcher back when the game closes", "Rouvrir le launcher quand le jeu se ferme", "Reabrir o inicializador quando o jogo fechar";
    reopen_needs_minimize: "Only when the launcher is minimized: closed, it cannot come back.", "Seulement quand le launcher est réduit : fermé, il ne peut pas revenir.", "Disponível quando o inicializador fica minimizado.";
    settings_updates: "Updates", "Mises à jour", "Atualizações";
    check_now: "Check now", "Vérifier maintenant", "Verificar agora";
    checking: "Checking…", "Vérification…", "Verificando...";
    last_check: "Last checked {}", "Dernière vérification {}", "Última verificação {}";
    never_checked: "Not checked yet", "Pas encore vérifié", "Nenhuma verificação ainda";
    launcher_available: "Launcher {} available", "Launcher {} disponible", "Inicializador {} disponível";
    launcher_up_to_date: "The launcher is up to date", "Le launcher est à jour", "O inicializador está atualizado";
    latest_game: "Latest game: {}", "Dernier jeu : {}", "Versão mais recente do jogo: {}";
    settings_storage: "Storage", "Stockage", "Armazenamento";
    used_by: "Used by {}", "Utilisée par {}", "Usado por {}";
    used_by_nothing: "Used by no installation", "Utilisée par aucune installation", "Nenhuma instalação usa esta versão";
    remove_unused: "Remove unused versions", "Supprimer les versions inutilisées", "Remover versões sem uso";
    remove_unused_none: "Every installed version is used.", "Chaque version installée sert.", "Todas as versões instaladas estão em uso.";
    cache: "Cache", "Cache", "Cache";
    cache_hint: "Notes, list of versions and unfinished downloads: read again when needed.", "Notes, liste des versions et téléchargements inachevés : relus au besoin.", "Armazena notas, lista de versões e downloads interrompidos. Esses dados são baixados de novo quando necessário.";
    clear_cache: "Clear", "Vider", "Limpar";
    cache_cleared: "Cache cleared", "Cache vidé", "Cache limpo";
    world_backups: "World backups", "Sauvegardes de mondes", "Backups dos mundos";
    no_backups: "No backup yet.", "Aucune sauvegarde pour l'instant.", "Ainda não há backups.";
    backup_copies: "{} · copies: {}", "{} · copies : {}", "{} · cópias: {}";
    logs_folder: "Logs", "Journaux", "Logs";
    backups_folder: "Backups", "Sauvegardes", "Backups";
    settings_appearance: "Appearance", "Apparence", "Aparência";
    copy_diagnostics: "Copy the diagnostic info", "Copier les infos de diagnostic", "Copiar informações de diagnóstico";
    diagnostics_copied: "Diagnostic info copied: paste it in your bug report", "Infos de diagnostic copiées : colle-les dans ton rapport de bug", "Informações de diagnóstico copiadas. Cole-as no seu relatório de erro.";
    show_password: "Show the password", "Afficher le mot de passe", "Mostrar a senha";
    hide_password: "Hide the password", "Masquer le mot de passe", "Ocultar a senha";
}

/// The texts of the chosen language, or the system language when none is chosen.
pub fn texts(language: Option<Language>) -> &'static Texts {
    match Language::resolve(language) {
        Language::English => &EN,
        Language::French => &FR,
        Language::Portuguese => &PT,
    }
}

/// `template` with each `{}` replaced by the next of `values`.
pub fn fill(template: &str, values: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut values = values.iter();
    let mut rest = template;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        out.push_str(values.next().copied().unwrap_or(""));
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// How long ago `at` (seconds since 1970) was.
pub fn ago(t: &Texts, at: u64) -> String {
    ago_secs(t, crate::config::now().saturating_sub(at))
}

/// How long ago something `seconds` old was.
pub fn ago_secs(t: &Texts, seconds: u64) -> String {
    match seconds {
        0..60 => t.just_now.to_string(),
        60..3600 => fill(t.minutes_ago, &[&(seconds / 60).to_string()]),
        3600..86400 => fill(t.hours_ago, &[&(seconds / 3600).to_string()]),
        86400..172_800 => t.yesterday.to_string(),
        _ if seconds < MONTH => fill(t.days_ago, &[&(seconds / 86400).to_string()]),
        // Past a month, the day says more than a count
        _ => fill(
            t.on_day,
            &[&day(t, crate::config::now().saturating_sub(seconds))],
        ),
    }
}

/// How old a date may be and still be said in days.
const MONTH: u64 = 30 * 86_400;

/// `at` in full, for the tooltip of a relative date: its day and its time, in UTC.
pub fn full_date(t: &Texts, at: u64) -> String {
    let minutes = at % 86_400 / 60;
    fill(
        t.at_time,
        &[
            &day(t, at),
            &format!("{:02}:{:02}", minutes / 60, minutes % 60),
        ],
    )
}

/// The seconds since 1970 of a day of the civil calendar (Howard Hinnant's
/// `days_from_civil`), at midnight UTC.
pub fn epoch_of(year: i64, month: u32, day: u32) -> Option<u64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days).ok().map(|d| d * 86_400)
}

/// `2026-12-12T21:15:25Z`, or only its day, as seconds since 1970.
pub fn parse_time(text: &str) -> Option<u64> {
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<u32>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let midnight = epoch_of(i64::from(year), month, day)?;
    let clock = (|| Some(number(11..13)? * 3600 + number(14..16)? * 60 + number(17..19)?))();
    Some(midnight + u64::from(clock.unwrap_or(0)))
}

/// The day of `at` (seconds since 1970, UTC), as people write it: `Sep 9, 2026`, `9 sept. 2026`.
pub fn day(t: &Texts, at: u64) -> String {
    // Days since 1970 to a civil date (Howard Hinnant's `civil_from_days`)
    let z = (at / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let month = t.months.split(' ').nth((m - 1) as usize).unwrap_or("");
    t.date
        .replace("%m", month)
        .replace("%d", &d.to_string())
        .replace("%y", &y.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_written_with_its_month_and_year() {
        for t in [&EN, &FR, &PT] {
            assert_eq!(t.months.split(' ').count(), 12); // hygiene: twelve months a year, by definition
            let months: Vec<&str> = t.months.split(' ').collect();
            // 2026-09-09 12:00 UTC
            let shown = day(t, 1_788_955_200);
            assert!(shown.contains("2026") && shown.contains('9'), "{shown}");
            assert!(shown.contains(months[8]), "{shown}");
            assert!(day(t, 0).contains("1970"));
            // 2024-12-31, the last day of a leap year
            let last = day(t, 1_735_646_400);
            assert!(last.contains("2024") && last.contains("31") && last.contains(months[11]));
        }
    }

    #[test]
    fn a_relative_date_grows_with_its_age_and_gives_way_to_the_day() {
        for t in [&EN, &FR, &PT] {
            let ages = [0, 120, 7200, 100_000, 5 * 86_400, 90 * 86_400];
            let said: Vec<String> = ages.iter().map(|a| ago_secs(t, *a)).collect();
            // Each age reads differently from the one before it
            assert!(said.windows(2).all(|w| w[0] != w[1]), "{said:?}");
            assert_eq!(said[3], t.yesterday);
            // An old date names its year
            let year = day(t, crate::config::now() - 90 * 86_400);
            assert!(
                said[5].contains(year.rsplit(' ').next().unwrap()),
                "{}",
                said[5]
            );
        }
    }

    #[test]
    fn a_time_written_by_the_index_reads_back_as_the_same_day() {
        for at in [0, 1_735_646_400, 1_788_955_200 + 3_725] {
            assert_eq!(epoch_of(1970, 1, 1), Some(0));
            let shown = full_date(&EN, at);
            assert!(shown.contains(&day(&EN, at)), "{shown}");
        }
        // 2026-09-09 12:00 UTC, written as the CI writes it
        assert_eq!(parse_time("2026-09-09T12:00:00Z"), Some(1_788_955_200));
        assert_eq!(parse_time("2026-09-09"), Some(1_788_955_200 - 12 * 3600));
        assert_eq!(parse_time("not a date"), None);
        assert!(full_date(&FR, 1_788_955_200 + 3_725).contains("13:02"));
    }

    #[test]
    fn values_fill_their_places_in_order() {
        assert_eq!(fill("{} of {}", &["a", "b"]), "a of b");
        assert_eq!(fill("no place", &["a"]), "no place");
        assert_eq!(fill("{} and {}", &["a"]), "a and ");
    }

    #[test]
    fn all_languages_have_the_same_places_in_each_text() {
        // A text whose translation lost or gained a `{}` would show a value in the wrong place
        for (key, en, fr, pt) in pairs() {
            for translated in [fr, pt] {
                assert_eq!(
                    en.matches("{}").count(),
                    translated.matches("{}").count(),
                    "{key}"
                );
            }
        }
    }

    #[test]
    fn no_text_is_empty_or_shouts() {
        // The interface is sober: no empty label, no exclamation mark
        for (key, en, fr, pt) in pairs() {
            for text in [en, fr, pt] {
                assert!(!text.trim().is_empty(), "{key}");
                assert!(!text.contains('!'), "{key}: {text}");
            }
        }
    }
}
