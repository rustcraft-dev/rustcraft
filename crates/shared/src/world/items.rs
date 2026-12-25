use std::fmt;

use serde::de::{self, EnumAccess, VariantAccess, Visitor};
use serde::{ser, Deserialize, Deserializer, Serialize, Serializer};

use super::{BlockId, Enchantments, ItemName, MobKind};
use crate::content::content;
use bevy::math::IVec3;

/// A kind of item: its number in the content of the process (`crate::content::Content`), which
/// the stacks hold and the network carries. The items the engine names have a constant each,
/// spelled as the variants of the enum it once was (`ItemId::Stick`), and numbered at compile
/// time by `engine_ids!`; the items that only the content files define, as the item of a
/// block only they define, are numbered after them as the files are read
/// (`docs/rfcs/content-registry.md`, 1.3 and 3.1).
///
/// The number of an item is the process's own: a world saves its items by name
/// (`LEGACY_ITEM_NAMES` for the worlds saved before), and a client takes the numbers of its
/// server.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ItemId(u16);

super::blocks::engine_ids! {
ItemId, "item", "an item", item_idents, item_aliases, hold_item_place;
Dirt,
Grass,
Stone,
OakLog,
OakPlanks,
OakLeaves,
Sand,
Cactus,
Ice,
Glass,
Bedrock,
Dandelion,
TallGrass,
Poppy,
Cobblestone,
Snow,
Snowball,
SpruceLog,
Stick,
CraftingTable,
SprucePlanks,
Furnace,
Chest,
WoodenPickaxe,
WoodenAxe,
WoodenShovel,
WoodenHoe,
WoodenSword,
Coal,
CoalOre,
IronOre,
GoldOre,
Gravel,
FoxSpawnEgg,
SheepSpawnEgg,
Torch,
JungleLog,
JunglePlanks,
JungleLeaves,
Fern,
Vine,
CocoaBeans,
IronIngot,
GoldIngot,
Diamond,
Charcoal,
DiamondOre,
IronBlock,
GoldBlock,
DiamondBlock,
StonePickaxe,
StoneAxe,
StoneShovel,
StoneHoe,
StoneSword,
IronPickaxe,
IronAxe,
IronShovel,
IronHoe,
IronSword,
GoldenPickaxe,
GoldenAxe,
GoldenShovel,
GoldenHoe,
GoldenSword,
DiamondPickaxe,
DiamondAxe,
DiamondShovel,
DiamondHoe,
DiamondSword,
Bucket,
WaterBucket,
CowSpawnEgg,
PigSpawnEgg,
ChickenSpawnEgg,
RabbitSpawnEgg,
WolfSpawnEgg,
HorseSpawnEgg,
GoatSpawnEgg,
CatSpawnEgg,
SpruceLeaves,
HewnStone,
Limestone,
Slate,
Clay,
BrickWall,
RammedEarth,
Thatch,
CoalBlock,
CopperOre,
TinOre,
CopperBlock,
TinBlock,
BronzeBlock,
WillowLog,
WillowPlanks,
WillowLeaves,
AcaciaLog,
AcaciaPlanks,
AcaciaLeaves,
Reed,
Heather,
Mushroom,
OakSlab,
HewnStoneSlab,
BrickSlab,
Lantern,
FiredBrick,
Fiber,
Rope,
Flint,
CopperIngot,
TinIngot,
BronzeIngot,
RoastMushroom,
BronzePickaxe,
BronzeAxe,
BronzeShovel,
BronzeHoe,
BronzeSword,
OakStairs,
HewnStoneStairs,
BrickStairs,
Door,
Ladder,
Fence,
GlassPane,
OakSapling,
SpruceSapling,
JungleSapling,
WillowSapling,
AcaciaSapling,
Wool,
BerryBush,
Bedroll,
Barrel,
RainCistern,
Campfire,
Sign,
Rye,
RyeBread,
RawMutton,
RoastMutton,
Berries,
Spear,
PortalGun,
/// Lights a fire. It wears out, though it is not a mining tool: see `durability`.
FlintAndSteel,
Obsidian,
LavaBucket,
RawPork,
RoastPork,
RawBeef,
RoastBeef,
RawChicken,
RoastChicken,
RawRabbit,
RoastRabbit,
Leather,
Feather,
/// Eaten raw, or planted on tilled soil.
Carrot,
/// Eaten raw, planted on tilled soil, or baked.
Potato,
BakedPotato,
GnawerSpawnEgg,
BrambleSpawnEgg,
RollerSpawnEgg,
StumplingSpawnEgg,
DrownerSpawnEgg,
CinderlingSpawnEgg,
GustOwlSpawnEgg,
/// The armour: see `armour`.
LeatherHelmet,
LeatherChestplate,
LeatherLeggings,
LeatherBoots,
BronzeHelmet,
BronzeChestplate,
BronzeLeggings,
BronzeBoots,
IronHelmet,
IronChestplate,
IronLeggings,
IronBoots,
DiamondHelmet,
DiamondChestplate,
DiamondLeggings,
DiamondBoots,
/// Shoots arrows, drawn by holding the right button (`players::bow`).
Bow,
Arrow,
/// What the villagers trade in: see `trade`.
Coin,
FarmerSpawnEgg,
SmithSpawnEgg,
CartographerSpawnEgg,
/// Its needle points to the lair (`lair::centre`) in hand and in the hotbar.
DepthsCompass,
/// The trophy of the Ember Mother.
EmberHeart,
EngravingTable,
Gloomrock,
CobbledGloomrock,
/// Repairs, merges and renames what wears: see `anvil`.
Anvil,
/// Put on a tamed horse, it lets its owner ride it (`players::riding`).
Saddle,
/// Put on the water, a boat of planks for two (`players::riding`).
Boat,
// The palette: see `palette`
SpruceSlab,
JungleSlab,
WillowSlab,
AcaciaSlab,
SpruceStairs,
JungleStairs,
WillowStairs,
AcaciaStairs,
SpruceDoor,
JungleDoor,
WillowDoor,
AcaciaDoor,
OakTrapdoor,
SpruceTrapdoor,
JungleTrapdoor,
WillowTrapdoor,
AcaciaTrapdoor,
OakFenceGate,
SpruceFenceGate,
JungleFenceGate,
WillowFenceGate,
AcaciaFenceGate,
StoneSlab,
CobblestoneSlab,
LimestoneSlab,
SlateSlab,
GloomrockSlab,
CobbledGloomrockSlab,
StoneStairs,
CobblestoneStairs,
LimestoneStairs,
SlateStairs,
GloomrockStairs,
CobbledGloomrockStairs,
StoneLowWall,
CobblestoneLowWall,
HewnStoneLowWall,
LimestoneLowWall,
SlateLowWall,
BrickLowWall,
GloomrockLowWall,
CobbledGloomrockLowWall,
PolishedStone,
PolishedLimestone,
PolishedSlate,
PolishedGloomrock,
ChiseledStone,
ChiseledLimestone,
ChiseledSlate,
ChiseledGloomrock,
OrangeWool,
MagentaWool,
LightBlueWool,
YellowWool,
LimeWool,
PinkWool,
GrayWool,
LightGrayWool,
CyanWool,
PurpleWool,
BlueWool,
BrownWool,
GreenWool,
RedWool,
BlackWool,
WhiteStainedGlass,
OrangeStainedGlass,
MagentaStainedGlass,
LightBlueStainedGlass,
YellowStainedGlass,
LimeStainedGlass,
PinkStainedGlass,
GrayStainedGlass,
LightGrayStainedGlass,
CyanStainedGlass,
PurpleStainedGlass,
BlueStainedGlass,
BrownStainedGlass,
GreenStainedGlass,
RedStainedGlass,
BlackStainedGlass,
WhiteStainedGlassPane,
OrangeStainedGlassPane,
MagentaStainedGlassPane,
LightBlueStainedGlassPane,
YellowStainedGlassPane,
LimeStainedGlassPane,
PinkStainedGlassPane,
GrayStainedGlassPane,
LightGrayStainedGlassPane,
CyanStainedGlassPane,
PurpleStainedGlassPane,
BlueStainedGlassPane,
BrownStainedGlassPane,
GreenStainedGlassPane,
RedStainedGlassPane,
BlackStainedGlassPane,
Terracotta,
WhiteTerracotta,
OrangeTerracotta,
MagentaTerracotta,
LightBlueTerracotta,
YellowTerracotta,
LimeTerracotta,
PinkTerracotta,
GrayTerracotta,
LightGrayTerracotta,
CyanTerracotta,
PurpleTerracotta,
BlueTerracotta,
BrownTerracotta,
GreenTerracotta,
RedTerracotta,
BlackTerracotta,
WhiteConcrete,
OrangeConcrete,
MagentaConcrete,
LightBlueConcrete,
YellowConcrete,
LimeConcrete,
PinkConcrete,
GrayConcrete,
LightGrayConcrete,
CyanConcrete,
PurpleConcrete,
BlueConcrete,
BrownConcrete,
GreenConcrete,
RedConcrete,
BlackConcrete,
WhiteConcretePowder,
OrangeConcretePowder,
MagentaConcretePowder,
LightBlueConcretePowder,
YellowConcretePowder,
LimeConcretePowder,
PinkConcretePowder,
GrayConcretePowder,
LightGrayConcretePowder,
CyanConcretePowder,
PurpleConcretePowder,
BlueConcretePowder,
BrownConcretePowder,
GreenConcretePowder,
RedConcretePowder,
BlackConcretePowder,
WhiteDye,
OrangeDye,
MagentaDye,
LightBlueDye,
YellowDye,
LimeDye,
PinkDye,
GrayDye,
LightGrayDye,
CyanDye,
PurpleDye,
BlueDye,
BrownDye,
GreenDye,
RedDye,
BlackDye,
/// Raised by holding the right button, it parries what comes from the front
/// (`players::shield`).
Shield,
/// Loaded slowly by holding the right button, it shoots a bolt once loaded (`players::bow`).
Crossbow,
/// What a crossbow shoots: it pierces a creature and goes on.
Bolt,
/// Thrown as an arrow is shot, it falls back as itself (`players::bow`).
ThrowingAxe,
/// A heavy weapon, slow, which throws back far (`players::melee`).
Mace,
/// Drunk, it takes every status effect away (`players::effects`).
MilkBucket,
// The maps: see `cartography`
/// Made from reeds, for the maps.
Paper,
/// Drawn at once where it is used: it becomes a `FilledMap`.
EmptyMap,
/// A paper map, of `ItemType::Map`: shown while it is held, it fills as its holder walks.
FilledMap,
/// Its needle points to the bedroll of its holder, or to the spawn of the world.
Compass,
/// Shows the paper map put on it.
MapFrame,
/// Cast by a right click into the water, it catches what bites when drawn back in time
/// (`world::fishing`). It wears by its catches.
FishingRod,
/// The fish of the rivers and lakes (`world::fishing`), raw and grilled.
RawRoach,
GrilledRoach,
RawPerch,
GrilledPerch,
RawPike,
GrilledPike,
RawEel,
GrilledEel,
/// A rare fish whose scales glow: grilled, it heals a little (`food_effect`).
RawGlowfin,
GrilledGlowfin,
/// Laid by the chickens now and then.
Egg,
FriedEgg,
/// Fallen from the leaves of an apple tree.
Apple,
AppleSapling,
AppleLeaves,
/// What the soups and the stews are served in: eaten, they give it back (`eaten_remains`).
Bowl,
MushroomSoup,
Stew,
BerrySalad,
/// A soup of fish and milk which heals (`food_effect`).
FishChowder,
/// Baked into a cocoa cake.
CakeBatter,
CocoaCake,
/// Baked into an apple pie.
RawPie,
ApplePie,
/// Grows a crop by a stage, ripens a bush, and may grow a sapling at once.
Compost,
// The oceans and the deep caves
Kelp,
Seagrass,
AzureReef,
RoseReef,
AmberReef,
Moss,
CaveVine,
Glowcrystal,
CrystalCluster,
Geodestone,
Basalt,
PolishedBasalt,
Magma,
/// What a glowing crystal breaks into.
CrystalShard,
/// Found in a wreck, of `ItemType::Treasure`: held, it marks where its chest is buried on
/// the maps of its holder.
TreasureMap,
GlintfinSpawnEgg,
ShoalbackSpawnEgg,
MossbackSpawnEgg,
ShardlingSpawnEgg,
SlagcrawlerSpawnEgg,
/// Put on a tamed horse, it spares it a part of the blows (`ItemId::horse_armour`) and
/// shows on it.
LeatherHorseArmour,
IronHorseArmour,
GoldHorseArmour,
DiamondHorseArmour,
/// Ties an animal to the hand, which it follows, or to a fence post (`ServerMob::leash`).
Lead,
DonkeySpawnEgg,
MuleSpawnEgg,
// The furniture and the decoration of a home: see `decor`
WhiteBedroll,
OrangeBedroll,
MagentaBedroll,
LightBlueBedroll,
YellowBedroll,
LimeBedroll,
PinkBedroll,
GrayBedroll,
LightGrayBedroll,
CyanBedroll,
PurpleBedroll,
BlueBedroll,
BrownBedroll,
GreenBedroll,
BlackBedroll,
OakTable,
SpruceTable,
JungleTable,
WillowTable,
AcaciaTable,
OakChair,
SpruceChair,
JungleChair,
WillowChair,
AcaciaChair,
/// Paper bound in leather, which shelves hold.
Book,
Bookshelf,
WhiteCarpet,
OrangeCarpet,
MagentaCarpet,
LightBlueCarpet,
YellowCarpet,
LimeCarpet,
PinkCarpet,
GrayCarpet,
LightGrayCarpet,
CyanCarpet,
PurpleCarpet,
BlueCarpet,
BrownCarpet,
GreenCarpet,
RedCarpet,
BlackCarpet,
FlowerPot,
ItemFrame,
/// Hung on a wall, one of the canvases of one block, then of two blocks.
Painting,
WidePainting,
/// Of `ItemType::Banner` once patterns are dyed on it.
WhiteBanner,
OrangeBanner,
MagentaBanner,
LightBlueBanner,
YellowBanner,
LimeBanner,
PinkBanner,
GrayBanner,
LightGrayBanner,
CyanBanner,
PurpleBanner,
BlueBanner,
BrownBanner,
GreenBanner,
RedBanner,
BlackBanner,
WhiteLantern,
OrangeLantern,
MagentaLantern,
LightBlueLantern,
YellowLantern,
LimeLantern,
PinkLantern,
GrayLantern,
LightGrayLantern,
CyanLantern,
PurpleLantern,
BlueLantern,
BrownLantern,
GreenLantern,
RedLantern,
BlackLantern,
// Alchemy: see `alchemy`
/// Distils the ingredients into potions, burning a fuel (`alchemy::distilled`).
Alembic,
/// Filled at a source of water.
GlassVial,
WaterVial,
/// Water distilled with a mushroom, which every potion is made of.
NeutralBase,
/// Drunk, of `ItemType::Generic` or `ItemType::Brewed` (`alchemy::Brew`).
HealingPotion,
NightVisionPotion,
WaterBreathingPotion,
FireResistancePotion,
SwiftnessPotion,
StrengthPotion,
RegenerationPotion,
/// Thrown, they burst where they land and give their effect around (`alchemy::SPLASH_RADIUS`).
SplashPoisonPotion,
SplashSlownessPotion,
SplashWeaknessPotion,
/// The fang of a Gnawer, which distils into strength.
GnawerFang,
// The signal: see `signal`
CopperWire,
Lever,
WoodenButton,
StoneButton,
PressurePlate,
LightSensor,
Relay,
Inverter,
Gauge,
SignalLamp,
Ram,
GrapplingRam,
Ejector,
// The rails: see `rails`
Rail,
PoweredRail,
// The scrolls of the rare enchantments, found in the dungeons: see `Enchantment::scroll`
LifeStealScroll,
ReapingScroll,
FlameScroll,
PlunderScroll,
/// What the Ember Mother leaves when she falls: tempers diamond gear at an anvil
/// (`anvil::temper`).
MotherEmber,
// The diamond gear tempered with it: lasts twice as long, never burns (`ItemId::is_fireproof`)
EmberforgedPickaxe,
EmberforgedAxe,
EmberforgedShovel,
EmberforgedHoe,
EmberforgedSword,
EmberforgedHelmet,
EmberforgedChestplate,
EmberforgedLeggings,
EmberforgedBoots,
// The logistics: see `logistics`
Funnel,
Conveyor,
Harvester,
/// Wings worn in the back slot, which the Ember Mother leaves when she falls: a player falling
/// glides with them (`players::movement`). They do not wear.
Elytra,
// The gravity: see `crystals`
GravityCrystal,
/// Worn in the active slot, its hook, thrown by the key of the accessory, catches on a block;
/// held, its chain swings the player under it (`players::grapple`). It does not wear.
ChainGrapple,
/// Used on a zipline post, then on another, strings a cable between them (`zipline`).
ZiplineCable,
/// Wings worn in the back slot, the Ember Wings struck by lightning in flight: they glide as
/// those, and a thunderstorm charges their dash (`players::wings`).
StormWings,
/// Wings worn in the back slot, found in the Abyss: a slow, floating glide that hovers
/// (`players::wings`).
VeilWings,
// The ether runes: see `players::ether`. Worn in the active slot, each casts its passage spell by
// the key of the accessory, then rests for its cooldown; they do not wear.
/// Blinks its wearer 5 blocks along the look.
EtherStepRune,
/// Raises a rising column, a thermal that lifts everyone in it, at its wearer's feet.
RisingColumnRune,
/// Opens an ether bridge: slabs of light under its wearer's feet over the void.
EtherBridgeRune,
/// The chain grapple's later tier: a hook of light on a beam, longer and reeled faster
/// (`players::grapple::GrappleTier`).
LightTether,
/// The pair worn in a passive slot, a player pressing into a wall climbs it
/// (`players::ice_axes`). They do not wear.
IceAxe,
// The passive accessories of the body (`players::accessories`): each grants its move while worn
// in an open passive slot.
/// Grants the roll out of a hard landing.
KneePads,
/// Grants the mantle onto a ledge.
GripGloves,
/// Grants the slide, and the long jump out of it.
SlideGreaves,
/// Grants the wall-kick.
CramponSoles,
// The harness buckles (`players::accessories::BUCKLES`): used, each opens one more passive slot
// for good.
/// Opens a passive slot, of iron ingots and leather.
IronBuckle,
/// Opens a passive slot, of a Mother's Ember and leather.
EmberBuckle,
/// Thrown by a right click, it takes its thrower where it lands (`world::pearl`).
RiftPearl,
// The spells (`players::spells`)
/// Traces glyphs in the air, held by the right button, and casts sparks by the left.
WizardStaff,
/// The staff of the Ember Mother: more ether, which comes back faster.
EmberSceptre,
/// Read by a right click, each teaches its glyph and crumbles (`Glyph::tablet`).
WallTablet,
FrostTablet,
StormTablet,
BlinkTablet,
BloomTablet,
LiftTablet,
/// A quick weapon, light, which hurts twice as much from behind and is thrown by its held blow
/// (`players::fencing`).
Dagger,
// The photos (`world::photos`)
/// Raised by a right click, it takes a photo by the left one, printed on a paper.
Camera,
/// A print of a camera's shot (`ItemType::Photo`), hung on photo frames.
Photo,
/// Placed in the world, makes a vehicle of its block (`vehicles`).
VehicleCore,
// Electricity (`world::power`): the items of its blocks, then its tools and parts
PowerCable,
PowerPole,
Breaker,
CombustionGenerator,
SolarPanel,
WindTurbine,
WaterWheel,
LightningRod,
Battery,
InductionFurnace,
Drill,
TeslaCoil,
/// Aimed at an electrical block, shows what the block and its network do.
Multimeter,
/// Strings an overhead line between two power poles.
WireSpool,
/// The part of most electrical recipes.
CopperCoil,
// Space living: the space suit (`players::armour`, `docs/rfcs/space-living.md`)
/// The helmet of the space suit, whose four pieces carry a bottle of air.
SpaceHelmet,
/// The chest of the space suit.
SpaceSuit,
/// The trousers of the space suit.
SpaceTrousers,
/// The boots of the space suit.
SpaceBoots,
// Space living: the rooms (`docs/rfcs/space-living.md`)
AirGenerator,
AirPump,
RespawnBeacon,
/// The fuel of the rocket nozzles, distilled at the still and poured into ergol tanks
/// (`vehicles::ergol`).
Ergol,
AirRegenerator,
ElectricMotor,
IonThruster,
ShipPlug,
ShoreSocket,
// The saplings, tables and chairs of the woods of the Great Atlas (`docs/rfcs/biome-atlas.md`)
BirchSapling,
BirchTable,
BirchChair,
DarkOakSapling,
DarkOakTable,
DarkOakChair,
MapleSapling,
MapleTable,
MapleChair,
LarchSapling,
LarchTable,
LarchChair,
// The plants of its biomes that a flower pot holds
LargeFern,
DeadBush,
Lavender,
/// The meat of the deer and the elk.
RawVenison,
RoastVenison,
// The modules of the ships (`docs/rfcs/ship-modules.md`)
HeavyEngine,
MainEngine,
IonDrive,
TankSection,
SlimTank,
ServiceSection,
Capsule,
NoseCone,
CockpitNose,
SweptWing,
LandingLeg,
SolarWing,
NuclearEngine,
SolidBooster,
Decoupler,
SlimDecoupler,
Corridor,
Junction,
Airlock,
Dome,
Habitat,
DockingPort,
Truss,
SolarArray,
Radiator,
ShipGantry,
ManeuveringRing,
SlimManeuveringRing,
CargoHold,
Connector,
Pipe,
Accumulator,
HangarCurtain,
HangarPanel,
// The naval modules (`docs/rfcs/ship-modules.md`, Boats)
SmallBow,
SmallHull,
SmallStern,
HullBow,
HullSection,
Stern,
LargeBow,
LargeHull,
LargeStern,
HelmSeat,
Wheelhouse,
ShipWheel,
Cabin,
OutboardMotor,
ShipScrew,
ShipFunnel,
SailMast,
Foresail,
Lifeboat,
AnchorWinch,
HollowHull,
HullCompanion,
HullBulkhead,
LargeHollowHull,
LargeCompanion,
LargeBulkhead,
GreatBow,
GreatHull,
GreatStern,
GreatHollowHull,
GreatCompanion,
GreatBulkhead,
PassengerDeck,
ShipBridge,
DeckCrane,
SternRamp,
TrawlWinch,
PressureBow,
PressureHull,
PortholeHull,
BallastTank,
ConningTower,
PressureStern,
Searchlight,
DivingBell,
// The trains (`docs/rfcs/trains.md`)
/// Lays the railway tracks, and takes them up (`world::track_plan`).
TrackLayer,
Bogie,
Coupler,
SteamBoiler,
LocomotiveCrate,
CoachCrate,
SleepingCarCrate,
FreightCarCrate,
// The harbour (`docs/rfcs/ship-modules.md`, Harbour)
/// A coil of rope with an eye: used on a boat, then on a bollard or a buoy, it moors the boat.
MooringLine,
// The trades of the sea (`docs/rfcs/ship-modules.md`, Trades of the sea)
TradePost,
CrabPot,
/// A crate of goods taken at a harbour office, `ItemType::Cargo`: it is paid at the office it
/// goes to (`world::harbour`).
CargoCrate,
}

impl ItemId {
    /// The name of the item in the commands, like in Minecraft: `oak_log`.
    pub fn name(&self) -> String {
        match self.content_name() {
            Some(name) => name.to_string(),
            None => crate::utils::snake_case(&format!("{self:?}")),
        }
    }

    /// The item called `name`: `oak_log` like in Minecraft, in any case, or `OakLog` like the
    /// variant.
    pub fn from_name(name: &str) -> Option<ItemId> {
        content()
            .item_named(&name.to_lowercase())
            .or_else(|| Self::of_ident(name))
    }

    #[inline]
    pub fn get_max_stack(&self) -> u32 {
        self.props().max_stack
    }

    /// The points of health a blow with the item takes from a mob.
    #[inline]
    pub fn attack_damage(&self) -> u32 {
        self.props().attack_damage
    }

    /// How much a blow on a mob wears the item: a sword is made for it, another tool wears as
    /// it does on a block it is not made for; the rest does not wear.
    pub fn blow_wear(&self) -> u32 {
        if *self == Self::Mace || *self == Self::Dagger {
            return 1;
        }
        match self.tool() {
            Some(tool) if tool.kind == ToolKind::Sword => 1,
            Some(_) => 2,
            None => 0,
        }
    }

    /// The diamond gear and what tempering it with the Mother's Ember at an anvil makes of it,
    /// in the order of the tools then of `ArmourPiece::ALL`.
    pub const EMBERFORGED: [(ItemId, ItemId); 9] = [
        (Self::DiamondPickaxe, Self::EmberforgedPickaxe),
        (Self::DiamondAxe, Self::EmberforgedAxe),
        (Self::DiamondShovel, Self::EmberforgedShovel),
        (Self::DiamondHoe, Self::EmberforgedHoe),
        (Self::DiamondSword, Self::EmberforgedSword),
        (Self::DiamondHelmet, Self::EmberforgedHelmet),
        (Self::DiamondChestplate, Self::EmberforgedChestplate),
        (Self::DiamondLeggings, Self::EmberforgedLeggings),
        (Self::DiamondBoots, Self::EmberforgedBoots),
    ];

    /// What the item becomes once tempered with the Mother's Ember, for the diamond gear.
    pub fn emberforged(self) -> Option<ItemId> {
        Self::EMBERFORGED
            .iter()
            .find(|(diamond, _)| *diamond == self)
            .map(|&(_, ember)| ember)
    }

    /// Whether the item is diamond gear tempered with the Mother's Ember.
    pub fn is_emberforged(self) -> bool {
        Self::EMBERFORGED.iter().any(|&(_, ember)| ember == self)
    }

    /// Whether the item lies in lava or fire without burning: what the Ember Mother leaves, and
    /// the gear tempered with it.
    pub fn is_fireproof(self) -> bool {
        matches!(self, Self::MotherEmber | Self::EmberHeart) || self.is_emberforged()
    }

    /// The food points and the saturation eating the item gives, if it is eaten: Minecraft's
    /// where Minecraft has the food, the saturation twice the food by its modifier.
    #[inline]
    pub fn food_value(&self) -> Option<(u8, f32)> {
        self.props().food_value
    }

    /// The status effect eating the item gives, if any: its kind, its level and its ticks. The
    /// healing foods may be eaten with all the food a player can have.
    #[inline]
    pub fn food_effect(&self) -> Option<(crate::players::effects::EffectKind, u8, u32)> {
        self.props().food_effect
    }

    /// What is left in the hand once the item is eaten or drunk: the bowl of a soup.
    #[inline]
    pub fn eaten_remains(&self) -> Option<ItemId> {
        self.props().eaten_remains
    }

    /// What is left in its cell of the crafting grid once the item is used by a craft: the
    /// bucket of a bucket of milk.
    #[inline]
    pub fn crafting_remains(&self) -> Option<ItemId> {
        self.props().crafting_remains
    }

    /// The points of protection of a horse armour (`mobs::armoured_damage`): Minecraft's.
    #[inline]
    pub fn horse_armour(&self) -> Option<u32> {
        self.props().horse_armour
    }

    /// The mob a spawn egg makes appear, used on a block.
    #[inline]
    pub fn spawned_mob(&self) -> Option<MobKind> {
        self.props().spawned_mob
    }

    /// The size of the giant a spawn egg of a giant kind makes appear, in blocks: its native
    /// size when none.
    pub fn spawned_size(&self) -> Option<f32> {
        self.props().spawned_size
    }

    /// What the item does as a tool, if it is one.
    #[inline]
    pub fn tool(&self) -> Option<Tool> {
        self.props().tool
    }

    /// The wear at which the item breaks, for the items that wear out: the tools, the
    /// armour, which wears by the hits it absorbs, the flint and steel, which wears by the fires
    /// it lights, and the bow, by its shots.
    #[inline]
    pub fn durability(&self) -> Option<u32> {
        self.props().durability
    }

    /// The category the item browser files the item under.
    #[inline]
    pub fn category(self) -> ItemCategory {
        self.props().category
    }

    #[inline]
    pub fn get_default_type(&self) -> ItemType {
        self.props().default_type
    }
}

/// The categories of the item browser, which files every item under one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemCategory {
    Blocks,
    Wood,
    Nature,
    Ores,
    Materials,
    Stations,
    Tools,
    Mobs,
}

impl ItemCategory {
    /// Every category, in the order of the browser's chips and of its list.
    pub const ALL: [ItemCategory; 8] = [
        Self::Blocks,
        Self::Wood,
        Self::Nature,
        Self::Ores,
        Self::Materials,
        Self::Stations,
        Self::Tools,
        Self::Mobs,
    ];

    /// The name of the category as a player reads it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Blocks => "Blocks",
            Self::Wood => "Wood",
            Self::Nature => "Nature",
            Self::Ores => "Ores",
            Self::Materials => "Materials",
            Self::Stations => "Stations",
            Self::Tools => "Tools",
            Self::Mobs => "Mobs",
        }
    }
}

/// What a tool is made of, which sets how fast it mines, how long it lasts and the blocks it
/// harvests, like Minecraft's tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolTier {
    Wood,
    Stone,
    Iron,
    Diamond,
    Gold,
    /// Between stone and iron: it lasts longer than stone and harvests the same blocks.
    Bronze,
}

impl ToolTier {
    /// How many times faster a tool of this tier breaks the blocks it is made for than a hand.
    pub fn speed(self) -> u8 {
        match self {
            Self::Wood => 2,
            Self::Stone => 4,
            Self::Iron => 6,
            Self::Diamond => 8,
            Self::Gold => 12,
            Self::Bronze => 5,
        }
    }

    /// Blocks a tool of this tier breaks before it breaks itself.
    pub fn durability(self) -> u32 {
        match self {
            Self::Wood => 59,
            Self::Stone => 131,
            Self::Iron => 250,
            Self::Diamond => 1561,
            Self::Gold => 32,
            Self::Bronze => 190,
        }
    }

    /// The highest level of the blocks a tool of this tier harvests, see
    /// `BlockId::get_required_tool`: gold is as soft as wood.
    pub fn mining_level(self) -> u8 {
        match self {
            Self::Wood | Self::Gold => 0,
            Self::Stone | Self::Bronze => 1,
            Self::Iron => 2,
            Self::Diamond => 3,
        }
    }
}

/// The kinds of tools: each one breaks some blocks faster, see `BlockId::get_tool_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
    Sword,
}

impl ToolKind {
    /// Every kind of tool.
    pub const ALL: [ToolKind; 5] = [
        Self::Pickaxe,
        Self::Axe,
        Self::Shovel,
        Self::Hoe,
        Self::Sword,
    ];
}

/// What a tool item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub kind: ToolKind,
    pub tier: ToolTier,
    /// How many times faster than a hand it breaks a block of its kind (`BlockId::break_hits`).
    pub speed: u8,
    /// The wear a broken block adds.
    pub wear_per_block: u32,
}

/// Type of item. Append only, like `ItemId`: chest files and network messages store the
/// position of the variant (bincode).
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
pub enum ItemType {
    Generic,
    Block(BlockId),
    /// A tool or a piece of armour, and the wear of this one: it breaks when the wear reaches its durability. It is
    /// held by the stack, of one tool, so that it follows the tool wherever it goes.
    Tool {
        wear: u32,
    },
    /// A tool, a weapon or a piece of armour with enchantments, and its wear.
    Enchanted {
        wear: u32,
        enchantments: Enchantments,
    },
    /// One worked at an anvil (`players::anvil`): its wear, its enchantments, how many times it
    /// was repaired or merged, which raises the price of the next time, and the name given to it.
    Forged {
        wear: u32,
        enchantments: Enchantments,
        repairs: u8,
        name: ItemName,
    },
    /// A paper map, and the id the server keeps its cells by (`cartography`).
    Map {
        id: super::cartography::MapId,
    },
    /// A treasure map, and where its chest is buried.
    Treasure {
        at: IVec3,
    },
    /// A banner, and the patterns dyed on it (`decor`).
    Banner {
        patterns: super::decor::BannerPatterns,
    },
    /// A potion distilled again with a modifier (`alchemy::Brew`): it lasts longer, or is
    /// stronger.
    Brewed {
        longer: bool,
        stronger: bool,
    },
    /// A print of a camera's shot, and the id the server keeps its picture by (`photos`).
    Photo {
        id: super::photos::PhotoId,
    },
    /// A portal gun and the charges it holds for its far shots (`portal_far::rules`), taken from
    /// a battery. A gun never charged is `Generic`, which holds none.
    Charged {
        charges: u32,
    },
    /// A crate of cargo, and the harbour offices it was taken at and goes to
    /// (`world::harbour`).
    Cargo {
        from: IVec3,
        to: IVec3,
    },
}

impl Default for ItemType {
    fn default() -> Self {
        ItemType::Block(BlockId::Dirt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bincode::Options;

    /// `ToolKind::ALL` is written by hand: it must hold every kind, each at the place of its
    /// number (`content::tool_bit` shifts by it).
    #[test]
    fn tool_kind_all_holds_every_kind_in_order() {
        // A new kind does not compile here until it is counted
        let kinds = |kind: ToolKind| match kind {
            ToolKind::Pickaxe
            | ToolKind::Axe
            | ToolKind::Shovel
            | ToolKind::Hoe
            | ToolKind::Sword => 5,
        };
        assert_eq!(ToolKind::ALL.len(), kinds(ToolKind::Pickaxe));
        for (place, kind) in ToolKind::ALL.into_iter().enumerate() {
            assert_eq!(kind as usize, place, "{kind:?}");
        }
    }

    /// The bytes of `value` as bincode's variable length encoding writes it: one byte below 251,
    /// else the marker 251 and two bytes.
    fn varint(value: u16) -> Vec<u8> {
        match u8::try_from(value) {
            Ok(byte) if byte < 251 => vec![byte],
            _ => [vec![251], value.to_le_bytes().to_vec()].concat(),
        }
    }

    #[test]
    fn an_item_is_encoded_as_its_number() {
        for item in ItemId::ENGINE {
            assert_eq!(
                bincode::options().serialize(&item).unwrap(),
                varint(item.index() as u16),
                "{item:?}"
            );
        }
        assert_eq!(bincode::options().serialize(&ItemId::Stone).unwrap(), [2]);
        assert_eq!(
            bincode::options().serialize(&ItemId::GnawerFang).unwrap(),
            [251, 6, 2]
        );
    }

    #[test]
    fn an_item_is_named_like_in_minecraft_and_found_by_its_name() {
        assert_eq!(ItemId::OakLog.name(), "oak_log");
        assert_eq!(ItemId::Dirt.name(), "dirt");
        for item in ItemId::ENGINE {
            assert_eq!(ItemId::from_name(&item.name()), Some(item), "{item:?}");
        }
        assert_eq!(ItemId::from_name("OAK_LOG"), Some(ItemId::OakLog));
        assert_eq!(ItemId::from_name("OakLog"), Some(ItemId::OakLog));
        // only the names of the items, not anything serde would accept
        assert_eq!(ItemId::from_name("oak__log"), None);
        assert_eq!(ItemId::from_name("emerald"), None);
    }

    #[test]
    fn the_flint_and_steel_wears_out() {
        let lighter = ItemId::FlintAndSteel;
        assert_eq!(lighter.get_default_type(), ItemType::Tool { wear: 0 });
    }

    #[test]
    fn a_spawn_egg_names_its_mob_and_is_named_after_it() {
        assert_eq!(ItemId::FoxSpawnEgg.spawned_mob(), Some(MobKind::Fox));
        assert_eq!(ItemId::SheepSpawnEgg.spawned_mob(), Some(MobKind::Sheep));
        assert_eq!(
            ItemId::from_name("sheep_spawn_egg"),
            Some(ItemId::SheepSpawnEgg)
        );
        // every mob has its egg, of the engine or of the files (a vehicle's is its item), the
        // boss and the guardians too, but a projectile; a giant has one of each of its sizes
        for kind in MobKind::ALL {
            let eggs: Vec<ItemId> = ItemId::all()
                .filter(|item| item.spawned_mob() == Some(kind))
                .collect();
            if kind.is_projectile() {
                assert!(eggs.is_empty(), "{kind:?}");
            } else if kind.is_giant() {
                let mut sizes: Vec<f32> = eggs
                    .iter()
                    .map(|egg| egg.spawned_size().expect("a giant's egg has its size"))
                    .collect();
                assert!(!sizes.is_empty(), "{kind:?}");
                sizes.sort_by(f32::total_cmp);
                let count = sizes.len();
                sizes.dedup();
                assert_eq!(sizes.len(), count, "{kind:?}: one egg of each size");
                assert!(sizes
                    .iter()
                    .all(|size| crate::world::giants::SIZE_RANGE.contains(size)));
            } else {
                assert_eq!(eggs.len(), 1, "{kind:?}");
                assert_eq!(eggs[0].spawned_size(), None, "{kind:?}");
            }
        }
        assert_eq!(ItemId::Stone.spawned_mob(), None);
    }

    #[test]
    fn item_type_encoding_is_pinned() {
        // The chest files saved before the tools hold these: they must still read the same
        let encoded = |item_type: ItemType| bincode::options().serialize(&item_type).unwrap();
        assert_eq!(encoded(ItemType::Generic), [0]);
        assert_eq!(encoded(ItemType::Block(BlockId::Stone)), [1, 3]);
        assert_eq!(encoded(ItemType::Tool { wear: 5 }), [2, 5]);
        let enchantments = Enchantments::default();
        assert_eq!(
            encoded(ItemType::Enchanted {
                wear: 5,
                enchantments
            }),
            [3, 5, 0]
        );
    }

    /// Every tool, its tier and its kind.
    fn every_tool() -> Vec<(ItemId, ToolTier, ToolKind)> {
        let tiers = [
            (
                ToolTier::Wood,
                [
                    ItemId::WoodenPickaxe,
                    ItemId::WoodenAxe,
                    ItemId::WoodenShovel,
                    ItemId::WoodenHoe,
                    ItemId::WoodenSword,
                ],
            ),
            (
                ToolTier::Stone,
                [
                    ItemId::StonePickaxe,
                    ItemId::StoneAxe,
                    ItemId::StoneShovel,
                    ItemId::StoneHoe,
                    ItemId::StoneSword,
                ],
            ),
            (
                ToolTier::Iron,
                [
                    ItemId::IronPickaxe,
                    ItemId::IronAxe,
                    ItemId::IronShovel,
                    ItemId::IronHoe,
                    ItemId::IronSword,
                ],
            ),
            (
                ToolTier::Gold,
                [
                    ItemId::GoldenPickaxe,
                    ItemId::GoldenAxe,
                    ItemId::GoldenShovel,
                    ItemId::GoldenHoe,
                    ItemId::GoldenSword,
                ],
            ),
            (
                ToolTier::Diamond,
                [
                    ItemId::DiamondPickaxe,
                    ItemId::DiamondAxe,
                    ItemId::DiamondShovel,
                    ItemId::DiamondHoe,
                    ItemId::DiamondSword,
                ],
            ),
            (
                ToolTier::Bronze,
                [
                    ItemId::BronzePickaxe,
                    ItemId::BronzeAxe,
                    ItemId::BronzeShovel,
                    ItemId::BronzeHoe,
                    ItemId::BronzeSword,
                ],
            ),
        ];
        let kinds = [
            ToolKind::Pickaxe,
            ToolKind::Axe,
            ToolKind::Shovel,
            ToolKind::Hoe,
            ToolKind::Sword,
        ];
        tiers
            .into_iter()
            .flat_map(|(tier, items)| {
                items
                    .into_iter()
                    .zip(kinds)
                    .map(move |(item, kind)| (item, tier, kind))
            })
            .collect()
    }

    #[test]
    fn every_tool_is_an_unworn_tool_of_its_tier_that_stacks_to_one() {
        let tools = every_tool();
        for &(item, tier, kind) in &tools {
            let tool = item.tool().unwrap();
            assert_eq!((tool.kind, tool.tier), (kind, tier), "{item:?}");
            assert_eq!(
                (tool.speed, item.durability()),
                (tier.speed(), Some(tier.durability()))
            );
            // A weapon: mining wears it twice as fast
            let wear = if kind == ToolKind::Sword { 2 } else { 1 };
            assert_eq!(tool.wear_per_block, wear, "{item:?}");
            assert_eq!(item.get_max_stack(), 1, "{item:?}");
            assert_eq!(item.get_default_type(), ItemType::Tool { wear: 0 });
        }
        // The vials stack to 16, filled to one
        let vials: Vec<ItemId> = ItemId::ENGINE
            .into_iter()
            .filter(|item| item.is_vial())
            .collect();
        for vial in &vials {
            let max = if vial.is_vial_filled() { 1 } else { 16 };
            assert_eq!(vial.get_max_stack(), max, "{vial:?}");
        }
        for item in ItemId::ENGINE {
            // the emberforged tools: diamond ones that last twice as long (`anvil::forge`)
            if !tools.iter().any(|(tool, ..)| *tool == item) && !item.is_emberforged() {
                assert_eq!(item.tool(), None, "{item:?}");
            }
            // a stack has one wear for all it holds
            if matches!(item.get_default_type(), ItemType::Tool { .. }) {
                assert_eq!(item.get_max_stack(), 1, "{item:?}");
            }
        }
    }

    #[test]
    fn every_food_gives_food_and_a_saturation_no_greater_than_twice_its_food() {
        for item in ItemId::ENGINE {
            if let Some((food, saturation)) = item.food_value() {
                assert!(food > 0 && saturation <= 2.0 * food as f32, "{item:?}");
            }
        }
        assert_eq!(ItemId::Stick.food_value(), None);
    }

    #[test]
    fn a_blow_wears_a_sword_by_one_another_tool_by_two_and_nothing_else() {
        for (item, wear) in [
            (ItemId::IronSword, 1),
            (ItemId::WoodenSword, 1),
            (ItemId::IronPickaxe, 2),
            (ItemId::StoneAxe, 2),
            (ItemId::GoldenHoe, 2),
            (ItemId::Spear, 0),
            (ItemId::FlintAndSteel, 0),
            (ItemId::Stick, 0),
        ] {
            assert_eq!(item.blow_wear(), wear, "{item:?}");
        }
    }

    #[test]
    fn every_item_has_a_category() {
        for item in ItemId::ENGINE {
            assert!(ItemCategory::ALL.contains(&item.category()), "{item:?}");
        }
        for category in ItemCategory::ALL {
            assert!(
                ItemId::ENGINE
                    .iter()
                    .any(|item| item.category() == category),
                "{category:?} holds no item"
            );
        }
    }

    #[test]
    fn the_tools_and_the_armour_are_filed_with_the_tools() {
        for item in ItemId::ENGINE {
            if item.tool().is_some() || item.armour().is_some() {
                assert_eq!(item.category(), ItemCategory::Tools, "{item:?}");
            }
        }
    }

    #[test]
    fn categories_have_names() {
        assert_eq!(
            ItemCategory::ALL.map(ItemCategory::name),
            [
                "Blocks",
                "Wood",
                "Nature",
                "Ores",
                "Materials",
                "Stations",
                "Tools",
                "Mobs"
            ]
        );
    }
}
