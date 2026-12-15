module: rustcraft:portals
# Pistolet à portails

Le [[PortalGun|pistolet à portails]] ouvre deux portails, un bleu et un orange : entre dans l’un et tu sors par l’autre, avec ta vitesse, et on voit à travers. Le bouton d’attaque tire le portail bleu, le bouton d’utilisation l’orange.

{{recipe PortalGun}}

## Où s’ouvre un portail

Un portail fait 2 blocs de large et 3 de haut, sur un mur, un sol ou un plafond. Les 6 cases de son mur doivent être des blocs pleins et solides (ni verre, ni feuilles, ni blindage anti-portails), et rien de solide dans les 6 devant. Un portail se ferme si son mur change. Tirer de nouveau une couleur déplace son portail.

## Tirs proches et lointains

- **Proche** : un bloc à moins de 128 blocs est touché aussitôt, là où tu vises.
- **Lointain** : au-delà de 128 blocs, le tir file, de 0,4 à 4 secondes selon sa longueur, jusqu’à ce que tu vois : une montagne à l’horizon, une planète dans le ciel, la Terre vue d’une lune. Là où il tombe, un portail sans place sur la face touchée se range sur le sol ou le mur le plus proche, à 8 blocs au plus. Le bloc visé est souligné aussi loin que le monde est chargé autour de toi.
- Un tir lointain qui n’ouvre aucun portail dit pourquoi au-dessus de la barre d’objets : il a brûlé dans le soleil, il n’y avait pas la place, le monde n’était pas prêt là-bas, le lieu est protégé, ou le pistolet n’avait pas de charge.

## La lunette

Garde la touche de zoom (C) enfoncée, le pistolet en main, en visant au-delà de sa portée : un viseur rond s’ouvre au milieu de l’écran sur l’endroit où le tir tomberait, et montre les vrais blocs de là-bas. Il suit ta visée une fois qu’elle se pose. Le bloc sous son réticule est souligné, et un tir lointain lancé alors tombe sur cette face même.

## Charges

En survie, chaque tir lointain prend une charge du pistolet ; les tirs proches sont gratuits, et en créatif tous le sont.

- Le pistolet tient 8 charges, que montrent la barre sous lui dans son emplacement et sa bulle d’aide. Un pistolet tout juste fabriqué n’en a aucune.
- Pour le charger, tire-le dans une [[Battery|batterie]] à portée de main : le pistolet s’y branche et prend autant de charges que l’énergie de la batterie en paie, 50 kJ la charge, sans ouvrir de portail. Une batterie pleine remplit un pistolet vide. Voir [[guide:electricity|l’électricité]] pour remplir les batteries.
- Les charges restent sur le pistolet, où qu’il aille, et sont sauvegardées avec lui.

## Entre les mondes

Un portail peut se trouver dans un autre monde que son jumeau : sur une planète et sur la Terre, sur la Lune et sur les planètes de son ciel. À travers lui, tu vois ce monde tel qu’il est là-bas, son ciel, son soleil et sa nuit, et tu y passes, sous son poids et dans son air. Les créatures et les objets lâchés passent aussi ; les véhicules s’arrêtent au mur du portail. Le terrain autour de tes portails reste chargé pendant ton absence.

## Bon à savoir

- Le tir lointain d’un joueur qui n’est pas opérateur n’ouvre aucun portail à moins de 16 blocs du point d’apparition d’un serveur.
- Un jeu dont les joueurs ne construisent que dans leurs zones y garde aussi leurs tirs lointains.
- La portée des tirs lointains est la règle *portal_gun_reach* de */gamerule* (0, par défaut, sans limite ; 128 pour les tirs proches seuls), dans les [[guide:commands|commandes]]. Les jeux du réseau officiel gardent le pistolet proche, sauf si le jeu en décide autrement.
