module: rustcraft:portals
# Portal gun

The [[PortalGun|portal gun]] opens two portals, a blue one and an orange one: walk into one and you come out of the other, keeping your speed, and you see through them. The attack button shoots the blue portal, the use button the orange one.

{{recipe PortalGun}}

## Where a portal opens

A portal is 2 blocks wide and 3 high, on a wall, a floor or a ceiling. Its 6 wall cells must be solid full blocks (not glass, leaves or portal-proof plating), with nothing solid in the 6 in front of it. A portal closes if its wall changes. Shooting a colour again moves its portal.

## Near and far shots

- **Near**: a block within 128 blocks is hit at once, as you aim.
- **Far**: past 128 blocks the shot flies on, from 0.4 to 4 seconds by its length, to whatever you see: a mountain at the horizon, a planet in the sky, the Earth seen from a moon. Where it lands, a portal with no room on the face hit snaps to the nearest floor or wall within 8 blocks. The aimed block is outlined as far as the world is loaded around you.
- A far shot that opens no portal says why over the hotbar: it burned in the sun, there was no room, the world there was not ready, the place is protected, or the gun had no charge.

## The scope

Hold the zoom key (C) with the gun in hand while aiming past its reach: a round viewfinder opens in the middle of the screen over where the shot would land, showing the true blocks there. It follows your aim once your aim rests. The block under its reticle is outlined, and a far shot fired then lands on that very face.

## Charges

In survival, each far shot takes one charge of the gun; near shots are free, and in creative every shot is.

- The gun holds 8 charges, shown by the bar under it in its slot and in its tooltip. A gun just made holds none.
- To charge it, shoot it into a [[Battery|battery]] within reach of your hand: the gun plugs in and takes as many charges as the battery's energy pays for, 50 kJ a charge, and opens no portal there. A full battery fills an empty gun. See [[guide:electricity|electricity]] to fill batteries.
- The charges stay on the gun, wherever it goes, and are saved with it.

## Between worlds

A portal may stand in another world than its twin: on a planet and on the Earth, on the Moon and on its sky's planets. Through it you see that world as it is there, its sky, its sun and its night, and you walk through into it, under its weight and its air. Mobs and dropped items cross too; vehicles stop at the portal's wall. The ground around your portals stays loaded while you are away.

## Good to know

- A far shot of a player who is not an operator opens no portal within 16 blocks of the spawn of a server.
- A game whose players may build only in their zones keeps their far shots there too.
- How far the far shots go is the rule *portal_gun_reach* of */gamerule* (0, the default, for no limit; 128 for near shots only), in the [[guide:commands|commands]]. The games of the official network keep the gun near unless the game says otherwise.
