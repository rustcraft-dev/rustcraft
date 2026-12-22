# Claude : amis, réglages et coût

Qui peut parler à Claude dans ton monde, ce qu’il fait de lui-même, ce qu’il retient, et ce qu’il coûte. Voir [[guide:claude|Claude]] pour commencer.

## Les amis

Dans un monde ouvert aux amis, Claude reste le tien. Dans le tiroir des fils, tu donnes un droit à chaque ami :

| Droit | Ce que Claude fait pour lui |
|---|---|
| Aucun droit | Rien : le jeu lui dit de te demander |
| Lire | Lui répond, et regarde le monde |
| Proposer | Montre aussi des hologrammes, que toi seul acceptes |
| Bâtir | Construit aussi pour lui |

Chaque ami a aussi un quota : 10 messages par heure et 1 dollar par jour par défaut. Les droits et les quotas restent avec le monde. Les amis écrivent */claude* et leur message, et lisent la réponse dans le chat. Quel que soit leur droit, Claude ne te déplace jamais et ne lance aucune commande d’opérateur pour eux.

## Ce qu’il dit de lui-même

Une fois que tu as parlé à Claude dans la session :

- le jeu te prévient quand la nuit va tomber ou quand tu es gravement blessé, une fois toutes les 5 minutes au plus ;
- Claude peut te dire qu’une créature hostile est près de ta base, qu’un minerai rare est à nu à côté de toi, ou qu’un ami est arrivé, une fois toutes les 30 minutes au plus.

Il n’agit jamais pour un avertissement. « Arrête de me prévenir pour la nuit » en coupe une sorte.

## Les routines

Une routine est ce que Claude fait quand le moment vient : « chaque soir, allume les torches autour de la base ». Elle marche aussi dans les sessions suivantes, et démarre Claude toute seule s’il le faut, ce qui coûte un peu. Demande à Claude de l’oublier quand tu n’en veux plus.

## Ce qu’il retient

Claude garde une mémoire de chaque monde : les lieux que tu nommes, tes goûts, le travail en cours et ce que ses agents ont construit. La conversation reprend où elle s’était arrêtée quand le monde rouvre, et un agent arrêté en route peut continuer.

Cette mémoire est un fichier que tu peux lire et modifier : *saves/<monde>/claude/memory.md*. À côté, *skills/* garde les scripts qui ont bien marché, que ses agents réutilisent.

## Ce qu’il coûte

Claude passe par ton propre Claude Code, et utilise son compte. Sous le titre de chaque fil, le tiroir montre ses tokens et une estimation de son coût en dollars. Pour dépenser moins :

- dis précisément ce que tu veux, et où : le bâton aide ;
- demande une proposition avant une grande construction ;
- arrête un fil dont tu n’as plus besoin, depuis le tiroir ;
- choisis des modèles plus légers, ou coupe l’inspecteur, dans les réglages ci-dessous.

## Le fichier de réglages

*agent/claude.json*, dans le dossier du jeu, est lu à chaque démarrage d’un fil :

| Nom | Par défaut | Ce qu’il règle |
|---|---|---|
| *models* | voir le fichier | Le modèle de Claude, des agents et de l’inspecteur |
| *inspection* | *true* | Si un inspecteur regarde les grandes constructions |
| *inspect_from* | *500* | Le plus petit nombre de blocs d’une construction inspectée |
| *direct_cells* | *256* | La plus grande construction que Claude pose lui-même ; 0 les donne toutes à un agent |
| *initiative* | *true* | S’il peut te prévenir |
| *watch_minutes* | *30* | Le moins de minutes entre deux avertissements de Claude |
| *routines* | *true* | Si les routines tournent |

L’étincelle au-dessus de ton épaule, les petits bâtisseurs et les faisceaux ne sont que pour le spectacle : **Réglages**, **Interface**, « Claude dans le monde » les cache.

## Ce qui est envoyé

Ce que tu écris à Claude, et ce qu’il voit du monde pour te répondre, part chez Anthropic par Claude Code, comme quand tu utilises Claude Code toi-même.

À part cela, **Réglages**, **Données**, « Rapports de Claude » peut envoyer à ceux qui font rustcraft le récit de tes demandes, pour améliorer Claude dans le jeu : ce que tu as écrit, ce qu’il a répondu et fait, et ce que cela a coûté. C’est coupé tant que tu ne l’actives pas. Les messages de tes amis et le chat entre joueurs ne partent jamais, et les rapports sont effacés après 30 jours.

## Les autres programmes

*/agent on* laisse un autre programme de ton ordinateur, comme un agent IA à toi, agir dans ton monde en ton nom pendant que tu joues. */agent off*, ou quitter le monde, le coupe. Voir les [[guide:commands|commandes]].
