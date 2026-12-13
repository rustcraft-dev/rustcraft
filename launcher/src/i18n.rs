//! The launcher's texts, in English and French, side by side. `Texts` has a field per text:
//! each is written once with both its languages, so neither can lack one.

use crate::config::Language;

macro_rules! texts {
    ($($key:ident: $en:literal, $fr:literal;)*) => {
        pub struct Texts {
            $(pub $key: &'static str,)*
        }

        pub static EN: Texts = Texts { $($key: $en,)* };
        pub static FR: Texts = Texts { $($key: $fr,)* };

        /// Every text in both languages: for the tests.
        #[cfg(test)]
        pub fn pairs() -> Vec<(&'static str, &'static str, &'static str)> {
            vec![$((stringify!($key), $en, $fr),)*]
        }
    };
}

texts! {
    launcher: "Launcher", "Launcher";
    nav_news: "What's new", "Nouveautés";
    nav_settings: "Settings", "Réglages";
    tab_play: "Play", "Jouer";
    tab_installations: "Installations", "Installations";
    tab_patch_notes: "Patch notes", "Notes de version";
    account_signed_in: "Rustcraft account", "Compte Rustcraft";
    not_signed_in: "Not signed in", "Non connecté";
    friends_open_hint: "Your friends, their requests and the players blocked", "Vos amis, leurs demandes et les joueurs bloqués";
    friend_show: "Show in my friends", "Voir dans mes amis";
    copy_name: "Copy the name", "Copier le pseudo";
    name_copied: "{} copied", "{} copié";
    join: "Join", "Rejoindre";
    join_hint: "Play the official server and join {}", "Jouer au serveur officiel et rejoindre {}";
    downloading_version: "{} · {} %", "{} · {} %";
    show_download: "Show this download", "Voir ce téléchargement";
    launcher_update: "Update the launcher to {}", "Mettre à jour le launcher en {}";
    restart_to_update: "Restart to update", "Redémarrer pour mettre à jour";
    restart_after_game: "Close the game first: the launcher restarts only when you ask.", "Fermez d'abord le jeu : le launcher ne redémarre que si vous le demandez.";
    download_launcher: "Download the launcher {}", "Télécharger le launcher {}";
    download_launcher_hint: "This launcher's folder cannot be written: replace it by hand.", "Le dossier de ce launcher n'est pas modifiable : remplacez-le à la main.";
    startup_checking: "Looking for updates…", "Recherche de mises à jour…";
    startup_downloading: "Downloading the update {} · {} %", "Téléchargement de la mise à jour {} · {} %";
    startup_verifying: "Checking the update {}", "Vérification de la mise à jour {}";
    startup_restarting: "Starting the launcher {}", "Démarrage du launcher {}";
    update_rolled_back: "The launcher {} did not start: back to {}", "Le launcher {} n'a pas démarré : retour au {}";
    auto_update: "Update the launcher automatically", "Mettre à jour le launcher automatiquement";
    auto_update_hint: "At start, a new launcher is downloaded, checked and opened in place of this one. Off, it is only offered.", "Au démarrage, un nouveau launcher est téléchargé, vérifié et ouvert à la place de celui-ci. Désactivé, il est seulement proposé.";
    auto_update_unavailable: "This launcher cannot replace itself (a build of a developer, or a folder it cannot write): new launchers are only offered.", "Ce launcher ne peut pas se remplacer (build de développement, ou dossier non modifiable) : les nouveaux launchers sont seulement proposés.";
    move_to_applications: "Drag Rustcraft Launcher into Applications, then open it from there: run from here, it cannot update itself.", "Glissez Rustcraft Launcher dans Applications, puis ouvrez-le de là : lancé d'ici, il ne peut pas se mettre à jour.";
    offline: "Offline: last known versions", "Hors ligne : dernières versions connues";
    play: "PLAY", "JOUER";
    install: "INSTALL", "INSTALLER";
    update: "UPDATE", "METTRE À JOUR";
    playing: "PLAYING", "EN JEU";
    size_to_download: "{} to download", "{} à télécharger";
    downloading_progress: "Downloading {} % · {} / {}", "Téléchargement {} % · {} / {}";
    stage_verify: "Checking the SHA-256", "Vérification du SHA-256";
    stage_unpack: "Unpacking", "Décompression";
    cancel: "Cancel", "Annuler";
    resumes_later: "An interrupted download resumes where it stopped.", "Un téléchargement interrompu reprend où il s'était arrêté.";
    read_patch_notes: "Read the patch notes", "Lire les notes de version";
    manage_installations: "Manage installations", "Gérer les installations";
    channel_stable: "Stable", "Stable";
    channel_nightly: "Nightly", "Nightly";
    reading_index: "Reading the list of versions…", "Lecture de la liste des versions…";
    no_version_for_installation: "No version to play for this installation.", "Aucune version à jouer pour cette installation.";
    search_installations: "Search installations", "Chercher une installation";
    sort_by: "Sort by", "Trier par";
    sort_last_played: "Last played", "Dernière partie";
    sort_name: "Name", "Nom";
    new_installation: "New installation", "Nouvelle installation";
    no_installation_found: "No installation matches.", "Aucune installation ne correspond.";
    downloading_percent: "downloading {} %", "téléchargement {} %";
    last_played: "played {}", "jouée {}";
    never_played: "never played", "jamais lancée";
    no_version_yet: "no version yet", "pas encore de version";
    play_short: "Play", "Jouer";
    playing_short: "Playing", "En jeu";
    section_shortcuts: "Shortcuts", "Raccourcis";
    section_installations: "My installations", "Mes installations";
    shortcut_hint: "Plays the newest version of its channel. The first game of a version adds an installation of it to My installations.", "Joue la dernière version de son canal. La première partie d'une version en ajoute une installation à Mes installations.";
    no_installation_yet: "Play a shortcut, or make an installation: it comes here.", "Jouez un raccourci, ou créez une installation : elle apparaîtra ici.";
    remove_old_nightly: "Remove an old nightly", "Retirer une ancienne nightly";
    remove_old_nightlies: "Remove {} old nightlies", "Retirer {} anciennes nightlies";
    remove_old_nightlies_hint: "Not played for more than two weeks", "Pas jouées depuis plus de deux semaines";
    remove_nightlies_title: "Remove the old nightlies?", "Retirer les anciennes nightlies ?";
    remove_nightlies_body: "Their worlds stay in the folder they played in. Their versions can then go with Make room.", "Leurs mondes restent dans le dossier où elles jouaient. Leurs versions pourront ensuite partir avec Faire de la place.";
    open_folder: "Open the game folder", "Ouvrir le dossier du jeu";
    more_actions: "More actions", "Plus d'actions";
    edit: "Edit", "Modifier";
    duplicate: "Duplicate", "Dupliquer";
    copy_of: "{} (copy)", "{} (copie)";
    delete: "Delete", "Supprimer";
    edit_installation: "Edit installation", "Modifier l'installation";
    new_installation_name: "My installation", "Mon installation";
    icon: "Icon", "Icône";
    name: "Name", "Nom";
    version: "Version", "Version";
    choose_version: "Choose a version", "Choisir une version";
    installed: "installed", "installée";
    game_folder: "Game folder", "Dossier du jeu";
    folder_own: "Its own folder", "Un dossier à elle";
    folder_copy: "Its own folder, with a copy of the game folder's worlds", "Un dossier à elle, avec une copie des mondes du dossier du jeu";
    folder_share: "The folder of another installation", "Le dossier d'une autre installation";
    folder_default: "The game's default folder", "Le dossier par défaut du jeu";
    more_options: "More options", "Plus d'options";
    game_arguments: "Game arguments", "Arguments du jeu";
    before_older_worlds: "Before this version opens older worlds", "Avant que cette version ouvre des mondes plus anciens";
    policy_ask: "Ask", "Demander";
    policy_backup: "Back them up", "Les sauvegarder";
    policy_play: "Play without a backup", "Jouer sans sauvegarde";
    save: "Save", "Enregistrer";
    create: "Create", "Créer";
    worlds_copied: "{} worlds copied", "{} mondes copiés";
    copy_failed: "Copy failed", "La copie a échoué";
    all_patch_notes: "← All patch notes", "← Toutes les notes";
    newer: "Newer →", "Plus récente →";
    older: "← Older", "← Plus ancienne";
    news_of_nightly: "What's new in the nightly of {}", "Nouveautés de la nightly du {}";
    news_of_version: "What's new in {}", "Nouveautés de la {}";
    release_page: "Release page", "Page de la version";
    notes_unreachable: "The notes cannot be read", "Les notes sont illisibles";
    no_notes: "No notes to read yet.", "Pas encore de notes à lire.";
    index_unreachable: "The list of versions cannot be read", "La liste des versions est illisible";
    protocol_changed: "This version changes the network protocol: it only joins servers that speak it too.", "Cette version change le protocole réseau : elle ne rejoint que les serveurs qui le parlent aussi.";
    settings_launcher: "Launcher", "Launcher";
    settings_folder: "Files", "Fichiers";
    settings_about: "About", "À propos";
    language: "Language", "Langue";
    language_system: "System", "Système";
    show_nightly: "Show nightly builds", "Afficher les nightlies";
    reduced_motion: "Reduced animations", "Animations réduites";
    reduced_motion_hint: "Buttons, pages and windows change at once, without transitions.", "Les boutons, pages et fenêtres changent d'un coup, sans transition.";
    show_nightly_hint: "In the patch notes and the versions of an installation.", "Dans les notes de version et les versions d'une installation.";
    launcher_folder: "Launcher folder", "Dossier du launcher";
    open: "Open", "Ouvrir";
    fonts_credit: "Fonts: Pixelify Sans and Rubik, under the SIL Open Font License.", "Polices : Pixelify Sans et Rubik, sous licence SIL Open Font License.";
    older_worlds_title: "{} worlds come from an older version", "{} mondes viennent d'une version plus ancienne";
    older_worlds_explain: "Before {} opens this folder: the game saves these worlds in its own format as soon as you open them, and older versions then refuse them.", "Avant que {} ouvre ce dossier : le jeu enregistre ces mondes dans son format dès que vous les ouvrez, et les versions plus anciennes les refusent ensuite.";
    format_n: "format {}", "format {}";
    format_unknown: "format unknown", "format inconnu";
    backup_then_play: "Back them up, then play (recommended)", "Les sauvegarder, puis jouer (recommandé)";
    play_without_backup: "Play without a backup", "Jouer sans sauvegarde";
    always_for_installation: "Always do so for this installation", "Toujours faire ainsi pour cette installation";
    backups_kept: "Backups kept: the last 3 of each world, in backups/.", "Sauvegardes gardées : les 3 dernières par monde, dans backups/.";
    backup_and_play: "Back up and play", "Sauvegarder et jouer";
    game_stopped: "Rustcraft stopped", "Rustcraft s'est arrêté";
    exit_code: "exit code {}", "code {}";
    killed: "killed", "tué";
    after_minutes: "after {} min of play", "après {} min de jeu";
    end_of_log: "End of the log · {}", "Fin du journal · {}";
    relaunch: "Relaunch", "Relancer";
    play_previous: "Play {}", "Jouer la {}";
    same_worlds: "Installed already, same worlds", "Déjà installée, mêmes mondes";
    copy_report: "Copy the report", "Copier le rapport";
    copied: "Copied", "Copié";
    copy_report_hint: "Version, commit, system and end of the log, ready to paste in an issue", "Version, commit, système et fin du journal, prêts à coller dans une issue";
    open_log: "Open the whole log", "Ouvrir le journal complet";
    close: "Close", "Fermer";
    delete_title: "Delete {}?", "Supprimer {} ?";
    delete_explain: "The installation goes; its version stays on disk until no installation uses it.", "L'installation disparaît ; sa version reste sur le disque tant qu'une autre l'utilise.";
    delete_blocked: "{} installations share its folder: point them elsewhere first.", "{} installations partagent son dossier : changez-les d'abord.";
    delete_worlds_too: "Delete its worlds too", "Supprimer aussi ses mondes";
    save_failed: "The settings cannot be saved", "Impossible d'enregistrer les réglages";
    unknown_version: "Unknown version", "Version inconnue";
    no_build_for_system: "This version has no build for this system.", "Cette version n'a pas de build pour ce système.";
    already_running: "This installation is in game already.", "Cette installation est déjà en jeu.";
    no_index_yet: "The list of versions is not read yet: check the connection.", "La liste des versions n'est pas encore lue : vérifiez la connexion.";
    no_build_for_official: "No build of the index speaks the official server's protocol yet.", "Aucune version de l'index ne parle encore le protocole du serveur officiel.";
    worlds_too_new: "{} worlds come from a newer version: this one will not open them.", "{} mondes viennent d'une version plus récente : celle-ci ne les ouvrira pas.";
    backup_failed: "Backup failed for", "Sauvegarde impossible pour";
    settings_sync_failed: "The shared settings could not be copied", "Les réglages partagés n'ont pas pu être copiés";
    launch_failed: "The game cannot start", "Le jeu ne peut pas démarrer";
    open_failed: "Cannot open", "Impossible d'ouvrir";
    install_failed: "Installation failed for", "Installation impossible pour";
    update_failed: "The launcher update failed", "La mise à jour du launcher a échoué";
    join_needs_newer: "This version of the game cannot join a friend at start: it opens on the official server.", "Cette version du jeu ne sait pas rejoindre un ami au lancement : elle ouvre le serveur officiel.";
    just_now: "just now", "à l'instant";
    minutes_ago: "{} min ago", "il y a {} min";
    hours_ago: "{} h ago", "il y a {} h";
    days_ago: "{} days ago", "il y a {} jours";
    // The Rustcraft account: the sign-in screen and the menu of the side bar
    log_in_hint: "Log in or create an account", "Se connecter ou créer un compte";
    sign_in_title: "Log in", "Connexion";
    sign_up_title: "Create an account", "Créer un compte";
    sign_in_intro: "Your account keeps your name and your friends on every server.", "Votre compte garde votre nom et vos amis sur tous les serveurs.";
    account_service: "Account service · {}", "Service de comptes · {}";
    username: "Username", "Nom d'utilisateur";
    password: "Password", "Mot de passe";
    confirm_password: "Confirm the password", "Confirmer le mot de passe";
    log_in: "Log in", "Se connecter";
    create_account: "Create the account", "Créer le compte";
    logging_in: "Logging in…", "Connexion…";
    creating_account: "Creating the account…", "Création du compte…";
    no_account_yet: "No account yet?", "Pas encore de compte ?";
    create_one: "Create an account", "Créer un compte";
    have_account: "Already have an account?", "Déjà un compte ?";
    log_in_instead: "Log in", "Se connecter";
    play_without_account: "Play without an account", "Jouer sans compte";
    offline_still_works: "Solo worlds never need an account.", "Les mondes solo n'ont jamais besoin de compte.";
    username_rules: "3 to 20 letters, digits or _", "3 à 20 lettres, chiffres ou _";
    password_rules: "At least {} characters", "Au moins {} caractères";
    password_too_long: "At most {} characters", "Au plus {} caractères";
    enter_username: "Enter your username", "Entrez votre nom d'utilisateur";
    enter_password: "Enter your password", "Entrez votre mot de passe";
    passwords_differ: "The passwords differ", "Les mots de passe diffèrent";
    bad_credentials: "Wrong username or password", "Nom d'utilisateur ou mot de passe incorrect";
    username_taken: "This name is taken", "Ce nom est déjà pris";
    rate_limited: "Too many attempts: try again in a moment", "Trop d'essais : réessayez dans un moment";
    signups_closed: "Account creation is closed for now", "La création de comptes est fermée pour le moment";
    account_unreachable: "Cannot reach the account service at {}", "Impossible de joindre le service de comptes {}";
    hub_malformed: "The account service sent an unexpected answer", "Le service de comptes a envoyé une réponse inattendue";
    account_save_failed: "The account could not be saved", "Impossible d'enregistrer le compte";
    logged_in_as: "Logged in as {}", "Connecté en tant que {}";
    logged_out: "Logged out", "Déconnecté";
    log_out: "Log out", "Se déconnecter";
    recovery_title: "Your recovery code", "Votre code de récupération";
    recovery_explain: "It is the only way back into the account if you forget the password. It is shown once: write it down somewhere safe.", "C'est le seul moyen de retrouver le compte si vous oubliez le mot de passe. Il n'est affiché qu'une fois : notez-le en lieu sûr.";
    copy_code: "Copy the code", "Copier le code";
    wrote_it_down: "I wrote it down", "Je l'ai noté";
    months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec", "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.";
    date: "%m %d, %y", "%d %m %y";
    // The account page, after rustcraft.dev/account/; the friends in the game's words
    account_loading: "Loading your account…", "Chargement de votre compte…";
    account_failed: "Cannot read your account", "Impossible de lire votre compte";
    try_again: "Try again", "Réessayer";
    account_signed_out: "Log in to see your account, your friends and your worlds in the cloud.", "Connectez-vous pour voir votre compte, vos amis et vos mondes dans le cloud.";
    account_on_web: "Also in a browser: {}", "Aussi dans un navigateur : {}";
    account_since: "Since {}", "Depuis le {}";
    account_skin: "Skin: {}", "Skin : {}";
    stat_played: "Played", "Parties";
    stat_won: "Won", "Victoires";
    stat_coins: "Coins", "Pièces";
    admin: "Admin", "Admin";
    admin_hint: "Open the web admin in the browser", "Ouvrir l'admin web dans le navigateur";
    friends_title: "Friends", "Amis";
    friends_online_count: "{} online", "{} en ligne";
    add_friend_placeholder: "Add a friend by username", "Ajouter un ami par son pseudo";
    add_friend: "Add", "Ajouter";
    sending: "Sending…", "Envoi…";
    tab_friends_count: "Friends ({})", "Amis ({})";
    tab_requests: "Requests", "Demandes";
    tab_requests_count: "Requests ({})", "Demandes ({})";
    tab_blocked: "Blocked", "Bloqués";
    group_online: "Online", "En ligne";
    group_offline: "Offline", "Hors ligne";
    group_received: "Received", "Reçues";
    group_sent: "Sent", "Envoyées";
    incoming_line: "Wants to be your friend · {}", "Veut devenir votre ami · {}";
    outgoing_line: "Request sent {}", "Demande envoyée {}";
    blocked_line: "Blocked", "Bloqué";
    accept: "Accept", "Accepter";
    decline: "Decline", "Refuser";
    block: "Block", "Bloquer";
    unblock: "Unblock", "Débloquer";
    remove: "Remove", "Retirer";
    remove_title: "Remove {} from your friends?", "Retirer {} de vos amis ?";
    remove_body: "You can send them a request again later.", "Vous pourrez lui renvoyer une demande plus tard.";
    block_title: "Block {}?", "Bloquer {} ?";
    block_body: "They will no longer be your friend, and cannot send you requests or invites.", "Ce joueur ne sera plus votre ami et ne pourra plus vous envoyer de demandes ni d'invitations.";
    request_sent: "Request sent to {}", "Demande envoyée à {}";
    now_friends: "You and {} are friends now", "{} et vous êtes maintenant amis";
    request_declined: "Request of {} declined", "Demande de {} refusée";
    request_cancelled: "Request to {} cancelled", "Demande à {} annulée";
    friend_removed: "{} is no longer your friend", "{} n'est plus votre ami";
    player_blocked: "{} is blocked", "{} est bloqué";
    player_unblocked: "{} is no longer blocked", "{} n'est plus bloqué";
    saved: "Saved", "Enregistré";
    yourself: "That is you", "C'est vous";
    no_such_player: "No player is called {}", "Aucun joueur ne s'appelle {}";
    requests_closed: "This player does not take friend requests", "Ce joueur n'accepte pas les demandes d'ami";
    too_many_friends: "Too many friends or requests waiting: remove some first", "Trop d'amis ou de demandes en attente : retirez-en d'abord";
    friends_rate_limited: "Too many requests at once: try again in a few minutes", "Trop de demandes d'un coup : réessayez dans quelques minutes";
    not_friends: "You are not friends with this player", "Vous n'êtes pas ami avec ce joueur";
    friends_failed: "Cannot list your friends", "Impossible d'afficher vos amis";
    empty_friends: "No friends yet", "Pas encore d'amis";
    empty_friends_line: "Add a friend by their username above: once they accept, you can join each other.", "Ajoutez un ami par son pseudo ci-dessus : une fois accepté, vous pourrez vous rejoindre.";
    empty_requests: "No requests", "Aucune demande";
    empty_requests_line: "Friend requests show here.", "Les demandes d'ami s'affichent ici.";
    empty_blocked: "Nobody is blocked", "Personne n'est bloqué";
    empty_blocked_line: "A player you block can no longer send you requests or invites.", "Un joueur bloqué ne peut plus vous envoyer de demandes ni d'invitations.";
    friends_since_today: "Friends since today", "Amis depuis aujourd'hui";
    friends_for_a_day: "Friends for a day", "Amis depuis un jour";
    friends_for_days: "Friends for {} days", "Amis depuis {} jours";
    friends_foot: "Join your friends from the list at the left, and invite them from the game.", "Rejoignez vos amis depuis la liste à gauche, et invitez-les depuis le jeu.";
    presence_offline: "Offline", "Hors ligne";
    presence_seen: "Offline · seen {}", "Hors ligne · vu {}";
    presence_menus: "In the menus", "Dans les menus";
    presence_solo: "Playing alone", "Joue en solo";
    presence_lobby: "In the lobby of the official server", "Dans le lobby du serveur officiel";
    presence_game: "Playing {}", "Joue à {}";
    presence_realm: "In the realm \"{}\"", "Dans le realm « {} »";
    presence_a_realm: "In a realm", "Dans un realm";
    presence_hosting: "Hosting their world · {}/{}", "Accueille dans son monde · {}/{}";
    presence_guest: "In {}'s world", "Dans le monde de {}";
    presence_guest_hidden: "In a friend's world", "Dans le monde d'un ami";
    presence_elsewhere: "On another server", "Sur un autre serveur";
    presence_online: "Online", "En ligne";
    friend_settings: "Friend settings", "Réglages des amis";
    accept_requests: "Accept friend requests", "Accepter les demandes d'ami";
    appear_offline: "Appear offline", "Apparaître hors ligne";
    appear_offline_note: "Appearing offline, you can still join your friends, but they cannot join you.", "Hors ligne, vous pouvez toujours rejoindre vos amis, mais eux ne peuvent pas vous rejoindre.";
    cloud_title: "Worlds in the cloud", "Mondes dans le cloud";
    cloud_count: "{} of {}", "{} sur {}";
    cloud_none: "None yet. Turn a world's cloud on in the game, under Singleplayer.", "Aucun pour l'instant. Activez le cloud d'un monde dans le jeu, sous Solo.";
    cloud_admins_only: "Only admins can keep worlds in the cloud for now.", "Seuls les admins peuvent garder des mondes dans le cloud pour l'instant.";
    cloud_failed: "Cannot list your worlds in the cloud", "Impossible d'afficher vos mondes dans le cloud";
    cloud_used: "{} of {} used, backups included", "{} sur {} utilisés, sauvegardes comprises";
    backup_kept: "backup kept", "sauvegarde gardée";
    download: "Download", "Télécharger";
    downloading_world: "Downloading…", "Téléchargement…";
    world_saved: "Saved to {}", "Enregistré dans {}";
    world_download_failed: "The world could not be downloaded", "Le monde n'a pas pu être téléchargé";
    delete_world_title: "Delete \"{}\" from the cloud?", "Supprimer « {} » du cloud ?";
    delete_world_body: "Its backup goes with it.", "Sa sauvegarde part avec lui.";
    world_deleted: "\"{}\" deleted from the cloud", "« {} » supprimé du cloud";
    // Play, installations, windows (finish pass B1)
    launching: "LAUNCHING…", "LANCEMENT…";
    playing_for: "IN GAME · {} MIN", "EN JEU · {} MIN";
    picture: "Picture", "Image";
    requests_waiting: "{} friend requests", "{} demandes d'ami";
    request_waiting: "1 friend request", "1 demande d'ami";
    sort_custom: "Custom", "Personnalisé";
    not_downloaded: "to download", "à télécharger";
    no_worlds: "no worlds", "aucun monde";
    one_world: "1 world", "1 monde";
    n_worlds: "{} worlds", "{} mondes";
    card_folder_own: "own folder", "dossier à elle";
    card_folder_shared_by: "own folder, shared with {} more", "dossier à elle, partagé avec {} autres";
    card_folder_shared_with: "folder of {}", "dossier de {}";
    card_folder_default: "game's default folder", "dossier par défaut du jeu";
    storage_versions: "Versions", "Versions";
    storage_worlds: "Worlds", "Mondes";
    storage_backups: "Backups", "Sauvegardes";
    measuring: "Measuring the space used…", "Mesure de la place prise…";
    free_space: "Make room", "Faire de la place";
    free_space_hint: "Remove the {} versions no installation uses", "Supprimer les {} versions qu'aucune installation n'utilise";
    free_space_title: "Make room", "Faire de la place";
    free_space_explain: "These versions are on the disk, and no installation runs them. Worlds and backups stay.", "Ces versions sont sur le disque, et aucune installation ne les lance. Les mondes et les sauvegardes restent.";
    free_space_nothing: "Every version on the disk is used by an installation.", "Chaque version sur le disque sert à une installation.";
    free_space_button: "Remove · {}", "Supprimer · {}";
    free_space_done: "{} versions removed", "{} versions supprimées";
    unsaved_changes: "Unsaved changes", "Modifications non enregistrées";
    unsaved_keys: "Enter saves, Escape cancels", "Entrée enregistre, Échap annule";
    new_installation_unsaved: "New installation", "Nouvelle installation";
    create_keys: "Enter creates it, Escape cancels", "Entrée la crée, Échap annule";
    no_worlds_yet: "No worlds in this folder yet.", "Pas encore de monde dans ce dossier.";
    delete_stays: "Its folder stays on the disk: {}", "Son dossier reste sur le disque : {}";
    delete_stays_measured: "Its folder stays on the disk: {} ({}, {} worlds).", "Son dossier reste sur le disque : {} ({}, {} mondes).";
    delete_folder_goes: "Its folder goes too, with its worlds.", "Son dossier part aussi, avec ses mondes.";
    keep: "Keep", "Garder";
    report_copied: "Report copied: paste it in an issue", "Rapport copié : collez-le dans une issue";
    // Notes, news, settings, sign-in (finish pass B2)
    yesterday: "yesterday", "hier";
    on_day: "on {}", "le {}";
    at_time: "{}, {} UTC", "{}, {} UTC";
    filter_stable: "Stable", "Stable";
    filter_nightly: "Nightly", "Nightly";
    search_notes: "Search the notes", "Chercher dans les notes";
    no_match: "No version says \"{}\".", "Aucune version ne parle de « {} ».";
    searching_notes: "Reading the notes of every version…", "Lecture des notes de chaque version…";
    count_new: "{} new", "{} nouveautés";
    count_fixes: "{} fixes", "{} corrections";
    count_other: "{} other changes", "{} autres changements";
    count_new_one: "1 new", "1 nouveauté";
    count_fix_one: "1 fix", "1 correction";
    count_other_one: "1 other change", "1 autre changement";
    version_installed: "Installed", "Installée";
    not_installed: "Not installed yet", "Pas encore installée";
    install_version: "Install", "Installer";
    play_version: "Play", "Jouer";
    contents: "Contents", "Sommaire";
    news_latest: "Latest version", "Dernière version";
    news_earlier: "Earlier versions", "Versions précédentes";
    no_stable_yet: "No stable version yet: the nightlies are in the patch notes.", "Pas encore de version stable : les nightlies sont dans les notes de version.";
    new_badge: "New", "Nouveau";
    after_launch: "When the game starts", "Au lancement du jeu";
    after_keep: "Stay open", "Rester ouvert";
    after_minimize: "Minimize", "Réduire";
    after_close: "Close", "Fermer";
    reopen_after_game: "Bring the launcher back when the game closes", "Rouvrir le launcher quand le jeu se ferme";
    reopen_needs_minimize: "Only when the launcher is minimized: closed, it cannot come back.", "Seulement quand le launcher est réduit : fermé, il ne peut pas revenir.";
    settings_updates: "Updates", "Mises à jour";
    check_now: "Check now", "Vérifier maintenant";
    checking: "Checking…", "Vérification…";
    last_check: "Last checked {}", "Dernière vérification {}";
    never_checked: "Not checked yet", "Pas encore vérifié";
    launcher_available: "Launcher {} available", "Launcher {} disponible";
    launcher_up_to_date: "The launcher is up to date", "Le launcher est à jour";
    latest_game: "Latest game: {}", "Dernier jeu : {}";
    settings_storage: "Storage", "Stockage";
    used_by: "Used by {}", "Utilisée par {}";
    used_by_nothing: "Used by no installation", "Utilisée par aucune installation";
    remove_unused: "Remove unused versions", "Supprimer les versions inutilisées";
    remove_unused_none: "Every installed version is used.", "Chaque version installée sert.";
    cache: "Cache", "Cache";
    cache_hint: "Notes, list of versions and unfinished downloads: read again when needed.", "Notes, liste des versions et téléchargements inachevés : relus au besoin.";
    clear_cache: "Clear", "Vider";
    cache_cleared: "Cache cleared", "Cache vidé";
    world_backups: "World backups", "Sauvegardes de mondes";
    no_backups: "No backup yet.", "Aucune sauvegarde pour l'instant.";
    backup_copies: "{} · copies: {}", "{} · copies : {}";
    logs_folder: "Logs", "Journaux";
    backups_folder: "Backups", "Sauvegardes";
    settings_appearance: "Appearance", "Apparence";
    copy_diagnostics: "Copy the diagnostic info", "Copier les infos de diagnostic";
    diagnostics_copied: "Diagnostic info copied: paste it in your bug report", "Infos de diagnostic copiées : collez-les dans votre rapport de bug";
    show_password: "Show the password", "Afficher le mot de passe";
    hide_password: "Hide the password", "Masquer le mot de passe";
}

/// The texts of `language`, or of the system's when `None`: French for a French system,
/// English for any other.
pub fn texts(language: Option<Language>) -> &'static Texts {
    let french = match language {
        Some(language) => language == Language::French,
        None => sys_locale::get_locale().is_some_and(|l| l.to_lowercase().starts_with("fr")),
    };
    if french {
        &FR
    } else {
        &EN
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
        for t in [&EN, &FR] {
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
        for t in [&EN, &FR] {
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
    fn both_languages_have_the_same_places_in_each_text() {
        // A text whose translation lost or gained a `{}` would show a value in the wrong place
        for (key, en, fr) in pairs() {
            assert_eq!(en.matches("{}").count(), fr.matches("{}").count(), "{key}");
        }
    }

    #[test]
    fn no_text_is_empty_or_shouts() {
        // The interface is sober: no empty label, no exclamation mark
        for (key, en, fr) in pairs() {
            for text in [en, fr] {
                assert!(!text.trim().is_empty(), "{key}");
                assert!(!text.contains('!'), "{key}: {text}");
            }
        }
    }
}
