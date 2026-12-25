//! The furniture and the decoration of a home: bedrolls of every colour, a table and a chair of
//! each wood (a chair is sat on: `players::sitting`), bookshelves, carpets, flower pots, item
//! frames, paintings, banners and lanterns of every colour.
//!
//! Each of these blocks has a `Decor`: its kind, and a `base`, the plain block it breaks, sounds
//! and burns like. What a frame or a pot shows and the patterns of a banner are not in the
//! block: the server keeps them by position (`Decorations`) and sends them to every player.

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use bevy::math::Vec3A;
use bevy::shape::Aabb3d;

use super::{BlockDirection, BlockId, DyeColor, ItemId, ItemStack, ItemType};

/// What a block of the furniture is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorKind {
    /// A bedroll of a colour: slept on as the first one.
    Bedroll,
    Table,
    /// Sat on by a right click; the sneak key stands up.
    Chair,
    Bookshelf,
    /// A thin rug on the floor of its cell.
    Carpet,
    /// Holds a plant (`ItemId::fits_flower_pot`).
    FlowerPot,
    /// Hung on a wall, it shows any item put in it.
    ItemFrame,
    /// A canvas hung on a wall, of one block or of two (`wide`): `right` is the right half of
    /// one of two, as seen from in front of it.
    Painting {
        wide: bool,
        right: bool,
    },
    /// Hung on a wall, with the patterns dyed on it.
    Banner,
    /// Of a colour, standing or hung under a block.
    Lantern {
        hanging: bool,
    },
}

/// The box from `a` to `b`, in sixteenths of a block.
pub const fn sixteenths(a: [f32; 3], b: [f32; 3]) -> Aabb3d {
    Aabb3d {
        min: Vec3A::new(a[0] / 16.0, a[1] / 16.0, a[2] / 16.0),
        max: Vec3A::new(b[0] / 16.0, b[1] / 16.0, b[2] / 16.0),
    }
}

/// The boxes the furniture is drawn with, turned to the front, as `BlockData::turned` turns
/// them: what hangs on a wall is on the front, toward -Z, as a vine. Its collision boxes are in
/// the content files.
pub const CARPET: Aabb3d = sixteenths([0.0, 0.0, 0.0], [16.0, 1.0, 16.0]);
pub const FLOWER_POT: Aabb3d = sixteenths([5.0, 0.0, 5.0], [11.0, 6.0, 11.0]);
pub const ITEM_FRAME: Aabb3d = sixteenths([2.0, 2.0, 0.0], [14.0, 14.0, 1.0]);
pub const PAINTING: Aabb3d = sixteenths([0.0, 0.0, 0.0], [16.0, 16.0, 1.0]);
/// Where a seated player's hips are above the floor of a chair's cell, in blocks.
pub const SEAT_HEIGHT: f32 = 0.5;

impl DecorKind {
    /// Whether it is hung on a wall, toward the side its direction names, as a vine.
    pub fn on_wall(self) -> bool {
        matches!(self, Self::ItemFrame | Self::Painting { .. } | Self::Banner)
    }

    /// Whether it is turned toward the player who places it.
    pub fn faces_placer(self) -> bool {
        matches!(self, Self::Bedroll | Self::Chair)
    }
}

/// What a block of the furniture is: its kind, the plain block it is made of, and its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decor {
    pub kind: DecorKind,
    pub base: BlockId,
    pub item: ItemId,
}

impl DyeColor {
    /// The colour of the dye, as a texture of its wool shows it.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::White => [0xF9, 0xFF, 0xFE],
            Self::Orange => [0xF9, 0x80, 0x1D],
            Self::Magenta => [0xC7, 0x4E, 0xBD],
            Self::LightBlue => [0x3A, 0xB3, 0xDA],
            Self::Yellow => [0xFE, 0xD8, 0x3D],
            Self::Lime => [0x80, 0xC7, 0x1F],
            Self::Pink => [0xF3, 0x8B, 0xAA],
            Self::Gray => [0x47, 0x4F, 0x52],
            Self::LightGray => [0x9D, 0x9D, 0x97],
            Self::Cyan => [0x16, 0x9C, 0x9C],
            Self::Purple => [0x89, 0x32, 0xB8],
            Self::Blue => [0x3C, 0x44, 0xAA],
            Self::Brown => [0x83, 0x54, 0x32],
            Self::Green => [0x5E, 0x7C, 0x16],
            Self::Red => [0xB0, 0x2E, 0x26],
            Self::Black => [0x1D, 0x1D, 0x21],
        }
    }

    /// The colour of `dye`, if it is a dye.
    pub fn of_dye(dye: ItemId) -> Option<Self> {
        Self::ALL.into_iter().find(|color| color.dye() == dye)
    }
}

/// The canvases of one block, in the order a click goes through them.
pub const SMALL_CANVASES: [BlockId; 4] = [
    BlockId::DawnPainting,
    BlockId::MeadowPainting,
    BlockId::HarbourPainting,
    BlockId::StillLifePainting,
];

/// The canvases of two blocks, their left half and their right half.
pub const WIDE_CANVASES: [(BlockId, BlockId); 3] = [
    (BlockId::ValleyPainting, BlockId::ValleyPaintingRight),
    (BlockId::SeascapePainting, BlockId::SeascapePaintingRight),
    (BlockId::ForestPainting, BlockId::ForestPaintingRight),
];

impl BlockId {
    /// What the block is, if it is one of the furniture.
    pub fn decor(self) -> Option<Decor> {
        let standing = DecorKind::Lantern { hanging: false };
        let hanging = DecorKind::Lantern { hanging: true };
        let (kind, base, item) = match self {
            Self::WhiteBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::WhiteBedroll),
            Self::OrangeBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::OrangeBedroll),
            Self::MagentaBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::MagentaBedroll),
            Self::LightBlueBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::LightBlueBedroll),
            Self::YellowBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::YellowBedroll),
            Self::LimeBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::LimeBedroll),
            Self::PinkBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::PinkBedroll),
            Self::GrayBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::GrayBedroll),
            Self::LightGrayBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::LightGrayBedroll),
            Self::CyanBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::CyanBedroll),
            Self::PurpleBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::PurpleBedroll),
            Self::BlueBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::BlueBedroll),
            Self::BrownBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::BrownBedroll),
            Self::GreenBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::GreenBedroll),
            Self::BlackBedroll => (DecorKind::Bedroll, Self::Wool, ItemId::BlackBedroll),
            Self::OakTable => (DecorKind::Table, Self::OakPlanks, ItemId::OakTable),
            Self::SpruceTable => (DecorKind::Table, Self::SprucePlanks, ItemId::SpruceTable),
            Self::JungleTable => (DecorKind::Table, Self::JunglePlanks, ItemId::JungleTable),
            Self::WillowTable => (DecorKind::Table, Self::WillowPlanks, ItemId::WillowTable),
            Self::AcaciaTable => (DecorKind::Table, Self::AcaciaPlanks, ItemId::AcaciaTable),
            Self::BirchTable => (DecorKind::Table, Self::BirchPlanks, ItemId::BirchTable),
            Self::DarkOakTable => (DecorKind::Table, Self::DarkOakPlanks, ItemId::DarkOakTable),
            Self::MapleTable => (DecorKind::Table, Self::MaplePlanks, ItemId::MapleTable),
            Self::LarchTable => (DecorKind::Table, Self::LarchPlanks, ItemId::LarchTable),
            Self::OakChair => (DecorKind::Chair, Self::OakPlanks, ItemId::OakChair),
            Self::SpruceChair => (DecorKind::Chair, Self::SprucePlanks, ItemId::SpruceChair),
            Self::JungleChair => (DecorKind::Chair, Self::JunglePlanks, ItemId::JungleChair),
            Self::WillowChair => (DecorKind::Chair, Self::WillowPlanks, ItemId::WillowChair),
            Self::AcaciaChair => (DecorKind::Chair, Self::AcaciaPlanks, ItemId::AcaciaChair),
            Self::BirchChair => (DecorKind::Chair, Self::BirchPlanks, ItemId::BirchChair),
            Self::DarkOakChair => (DecorKind::Chair, Self::DarkOakPlanks, ItemId::DarkOakChair),
            Self::MapleChair => (DecorKind::Chair, Self::MaplePlanks, ItemId::MapleChair),
            Self::LarchChair => (DecorKind::Chair, Self::LarchPlanks, ItemId::LarchChair),
            Self::Bookshelf => (DecorKind::Bookshelf, Self::OakPlanks, ItemId::Bookshelf),
            Self::WhiteCarpet => (DecorKind::Carpet, Self::Wool, ItemId::WhiteCarpet),
            Self::OrangeCarpet => (DecorKind::Carpet, Self::OrangeWool, ItemId::OrangeCarpet),
            Self::MagentaCarpet => (DecorKind::Carpet, Self::MagentaWool, ItemId::MagentaCarpet),
            Self::LightBlueCarpet => (
                DecorKind::Carpet,
                Self::LightBlueWool,
                ItemId::LightBlueCarpet,
            ),
            Self::YellowCarpet => (DecorKind::Carpet, Self::YellowWool, ItemId::YellowCarpet),
            Self::LimeCarpet => (DecorKind::Carpet, Self::LimeWool, ItemId::LimeCarpet),
            Self::PinkCarpet => (DecorKind::Carpet, Self::PinkWool, ItemId::PinkCarpet),
            Self::GrayCarpet => (DecorKind::Carpet, Self::GrayWool, ItemId::GrayCarpet),
            Self::LightGrayCarpet => (
                DecorKind::Carpet,
                Self::LightGrayWool,
                ItemId::LightGrayCarpet,
            ),
            Self::CyanCarpet => (DecorKind::Carpet, Self::CyanWool, ItemId::CyanCarpet),
            Self::PurpleCarpet => (DecorKind::Carpet, Self::PurpleWool, ItemId::PurpleCarpet),
            Self::BlueCarpet => (DecorKind::Carpet, Self::BlueWool, ItemId::BlueCarpet),
            Self::BrownCarpet => (DecorKind::Carpet, Self::BrownWool, ItemId::BrownCarpet),
            Self::GreenCarpet => (DecorKind::Carpet, Self::GreenWool, ItemId::GreenCarpet),
            Self::RedCarpet => (DecorKind::Carpet, Self::RedWool, ItemId::RedCarpet),
            Self::BlackCarpet => (DecorKind::Carpet, Self::BlackWool, ItemId::BlackCarpet),
            Self::FlowerPot => (DecorKind::FlowerPot, Self::Clay, ItemId::FlowerPot),
            Self::ItemFrame => (DecorKind::ItemFrame, Self::OakPlanks, ItemId::ItemFrame),
            Self::DawnPainting
            | Self::MeadowPainting
            | Self::HarbourPainting
            | Self::StillLifePainting => (
                DecorKind::Painting {
                    wide: false,
                    right: false,
                },
                Self::OakPlanks,
                ItemId::Painting,
            ),
            Self::ValleyPainting | Self::SeascapePainting | Self::ForestPainting => (
                DecorKind::Painting {
                    wide: true,
                    right: false,
                },
                Self::OakPlanks,
                ItemId::WidePainting,
            ),
            Self::ValleyPaintingRight | Self::SeascapePaintingRight | Self::ForestPaintingRight => {
                (
                    DecorKind::Painting {
                        wide: true,
                        right: true,
                    },
                    Self::OakPlanks,
                    ItemId::WidePainting,
                )
            }
            Self::WhiteBanner => (DecorKind::Banner, Self::Wool, ItemId::WhiteBanner),
            Self::OrangeBanner => (DecorKind::Banner, Self::OrangeWool, ItemId::OrangeBanner),
            Self::MagentaBanner => (DecorKind::Banner, Self::MagentaWool, ItemId::MagentaBanner),
            Self::LightBlueBanner => (
                DecorKind::Banner,
                Self::LightBlueWool,
                ItemId::LightBlueBanner,
            ),
            Self::YellowBanner => (DecorKind::Banner, Self::YellowWool, ItemId::YellowBanner),
            Self::LimeBanner => (DecorKind::Banner, Self::LimeWool, ItemId::LimeBanner),
            Self::PinkBanner => (DecorKind::Banner, Self::PinkWool, ItemId::PinkBanner),
            Self::GrayBanner => (DecorKind::Banner, Self::GrayWool, ItemId::GrayBanner),
            Self::LightGrayBanner => (
                DecorKind::Banner,
                Self::LightGrayWool,
                ItemId::LightGrayBanner,
            ),
            Self::CyanBanner => (DecorKind::Banner, Self::CyanWool, ItemId::CyanBanner),
            Self::PurpleBanner => (DecorKind::Banner, Self::PurpleWool, ItemId::PurpleBanner),
            Self::BlueBanner => (DecorKind::Banner, Self::BlueWool, ItemId::BlueBanner),
            Self::BrownBanner => (DecorKind::Banner, Self::BrownWool, ItemId::BrownBanner),
            Self::GreenBanner => (DecorKind::Banner, Self::GreenWool, ItemId::GreenBanner),
            Self::RedBanner => (DecorKind::Banner, Self::RedWool, ItemId::RedBanner),
            Self::BlackBanner => (DecorKind::Banner, Self::BlackWool, ItemId::BlackBanner),
            Self::WhiteLantern => (standing, Self::Lantern, ItemId::WhiteLantern),
            Self::OrangeLantern => (standing, Self::Lantern, ItemId::OrangeLantern),
            Self::MagentaLantern => (standing, Self::Lantern, ItemId::MagentaLantern),
            Self::LightBlueLantern => (standing, Self::Lantern, ItemId::LightBlueLantern),
            Self::YellowLantern => (standing, Self::Lantern, ItemId::YellowLantern),
            Self::LimeLantern => (standing, Self::Lantern, ItemId::LimeLantern),
            Self::PinkLantern => (standing, Self::Lantern, ItemId::PinkLantern),
            Self::GrayLantern => (standing, Self::Lantern, ItemId::GrayLantern),
            Self::LightGrayLantern => (standing, Self::Lantern, ItemId::LightGrayLantern),
            Self::CyanLantern => (standing, Self::Lantern, ItemId::CyanLantern),
            Self::PurpleLantern => (standing, Self::Lantern, ItemId::PurpleLantern),
            Self::BlueLantern => (standing, Self::Lantern, ItemId::BlueLantern),
            Self::BrownLantern => (standing, Self::Lantern, ItemId::BrownLantern),
            Self::GreenLantern => (standing, Self::Lantern, ItemId::GreenLantern),
            Self::RedLantern => (standing, Self::Lantern, ItemId::RedLantern),
            Self::BlackLantern => (standing, Self::Lantern, ItemId::BlackLantern),
            Self::HangingWhiteLantern => (hanging, Self::Lantern, ItemId::WhiteLantern),
            Self::HangingOrangeLantern => (hanging, Self::Lantern, ItemId::OrangeLantern),
            Self::HangingMagentaLantern => (hanging, Self::Lantern, ItemId::MagentaLantern),
            Self::HangingLightBlueLantern => (hanging, Self::Lantern, ItemId::LightBlueLantern),
            Self::HangingYellowLantern => (hanging, Self::Lantern, ItemId::YellowLantern),
            Self::HangingLimeLantern => (hanging, Self::Lantern, ItemId::LimeLantern),
            Self::HangingPinkLantern => (hanging, Self::Lantern, ItemId::PinkLantern),
            Self::HangingGrayLantern => (hanging, Self::Lantern, ItemId::GrayLantern),
            Self::HangingLightGrayLantern => (hanging, Self::Lantern, ItemId::LightGrayLantern),
            Self::HangingCyanLantern => (hanging, Self::Lantern, ItemId::CyanLantern),
            Self::HangingPurpleLantern => (hanging, Self::Lantern, ItemId::PurpleLantern),
            Self::HangingBlueLantern => (hanging, Self::Lantern, ItemId::BlueLantern),
            Self::HangingBrownLantern => (hanging, Self::Lantern, ItemId::BrownLantern),
            Self::HangingGreenLantern => (hanging, Self::Lantern, ItemId::GreenLantern),
            Self::HangingRedLantern => (hanging, Self::Lantern, ItemId::RedLantern),
            Self::HangingBlackLantern => (hanging, Self::Lantern, ItemId::BlackLantern),
            _ => return None,
        };
        Some(Decor { kind, base, item })
    }

    /// Whether it is a bedroll, the first one or one of another colour: a player sleeps on it.
    pub fn is_bedroll(self) -> bool {
        self == Self::Bedroll
            || self
                .decor()
                .is_some_and(|decor| decor.kind == DecorKind::Bedroll)
    }

    /// The kind of the block, if it is one of the furniture.
    pub fn decor_kind(self) -> Option<DecorKind> {
        self.decor().map(|decor| decor.kind)
    }

    /// For a standing lantern of a colour: the same, hung under a block.
    pub fn hanging_lantern(self) -> Option<BlockId> {
        let standing = self
            .decor()
            .filter(|decor| decor.kind == DecorKind::Lantern { hanging: false })?;
        let hung = Decor {
            kind: DecorKind::Lantern { hanging: true },
            ..standing
        };
        Self::ENGINE.into_iter().find(|id| id.decor() == Some(hung))
    }

    /// For a canvas: the next one of its size that a click shows, both halves for one of two
    /// blocks (the left one first).
    pub fn next_canvas(self) -> Option<(BlockId, Option<BlockId>)> {
        if let Some(index) = SMALL_CANVASES.iter().position(|&canvas| canvas == self) {
            return Some((SMALL_CANVASES[(index + 1) % SMALL_CANVASES.len()], None));
        }
        let index = WIDE_CANVASES
            .iter()
            .position(|&(left, right)| left == self || right == self)?;
        let (left, right) = WIDE_CANVASES[(index + 1) % WIDE_CANVASES.len()];
        Some((left, Some(right)))
    }

    /// For a half of a canvas of two blocks: the other half, and the step to it from this one,
    /// turned to `direction`, the side of the wall it hangs on.
    pub fn other_painting_half(self, direction: BlockDirection) -> Option<(BlockId, IVec3)> {
        let right = painting_right(direction);
        WIDE_CANVASES.iter().find_map(|&(l, r)| {
            if self == l {
                Some((r, right))
            } else if self == r {
                Some((l, -right))
            } else {
                None
            }
        })
    }
}

/// The bit of `BlockData::level` that marks the head of a bed: a bedroll placed is a bed of two
/// blocks, its foot where it was placed and its head one block farther from the player, both
/// turned toward the foot (`BlockData::direction`). A lone bedroll, as those of the villages and
/// of older worlds, is a bed of one block, slept on all the same.
pub const BED_HEAD: u8 = 1;

/// How high a bed is, the top of its mattress, in blocks: 9/16, as in Minecraft. Its frame stands
/// on four legs 3/16 high (`blocks::BEDROLL` is its box).
pub const BED_HEIGHT: f32 = 9.0 / 16.0;

/// The step from the foot of a bed turned to `direction` to its head.
pub fn bed_head_step(direction: BlockDirection) -> IVec3 {
    -direction.offset()
}

/// For a half of a bed at `pos`, `block`: where its other half is, as `block_at` finds it (the
/// same bedroll, turned alike, the other half), if it is there.
pub fn bed_other_half(
    pos: IVec3,
    block: &super::BlockData,
    block_at: impl Fn(IVec3) -> Option<super::BlockData>,
) -> Option<IVec3> {
    if !block.id.is_bedroll() {
        return None;
    }
    let head = block.level & BED_HEAD != 0;
    let step = bed_head_step(block.direction);
    let other = if head { pos - step } else { pos + step };
    let half = block_at(other)?;
    (half.id == block.id
        && half.direction == block.direction
        && (half.level & BED_HEAD != 0) != head)
        .then_some(other)
}

/// The foot of the bed whose half `block` is at `pos`: itself, but for the head of a bed of two.
pub fn bed_foot(
    pos: IVec3,
    block: &super::BlockData,
    block_at: impl Fn(IVec3) -> Option<super::BlockData>,
) -> IVec3 {
    match bed_other_half(pos, block, block_at) {
        Some(foot) if block.level & BED_HEAD != 0 => foot,
        _ => pos,
    }
}

/// The step to the right of a canvas hung on the side `direction` of its cell, as seen by who
/// faces it: looking toward the wall.
pub fn painting_right(direction: BlockDirection) -> IVec3 {
    let toward = direction.offset();
    IVec3::new(-toward.z, 0, toward.x)
}

/// The heading of a player sitting on a chair turned to `direction`, as `riding::Riding::heading`:
/// a chair's back is on the back of its cell, so its sitter looks toward its front.
pub fn chair_heading(direction: BlockDirection) -> f32 {
    let front = direction.offset().as_vec3();
    front.x.atan2(front.z)
}

impl ItemId {
    /// Whether the item is a plant that a flower pot holds.
    pub fn fits_flower_pot(self) -> bool {
        matches!(
            self,
            Self::Dandelion
                | Self::Poppy
                | Self::Heather
                | Self::Fern
                | Self::Mushroom
                | Self::Cactus
                | Self::OakSapling
                | Self::SpruceSapling
                | Self::JungleSapling
                | Self::WillowSapling
                | Self::AcaciaSapling
                | Self::BirchSapling
                | Self::DarkOakSapling
                | Self::MapleSapling
                | Self::LarchSapling
                | Self::AppleSapling
                | Self::LargeFern
                | Self::DeadBush
                | Self::Lavender
        )
    }
}

/// The patterns a banner holds at most, dyed one over the other.
pub const MAX_BANNER_LAYERS: usize = 6;

/// A pattern dyed on a banner, at a crafting grid: the dyes laid in its shape, the banner in any
/// other cell (`BannerPattern::shape`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BannerPattern {
    /// A stripe across the top.
    Chief,
    /// A stripe across the bottom.
    Base,
    /// A stripe across the middle.
    Fess,
    /// A stripe down the middle.
    Pale,
    /// A stripe from the top left to the bottom right.
    Bend,
    /// A stripe from the top right to the bottom left.
    BendSinister,
    Cross,
    Saltire,
    Border,
    /// A disc in the middle.
    Roundel,
}

impl BannerPattern {
    pub const ALL: [BannerPattern; 10] = [
        Self::Chief,
        Self::Base,
        Self::Fess,
        Self::Pale,
        Self::Bend,
        Self::BendSinister,
        Self::Cross,
        Self::Saltire,
        Self::Border,
        Self::Roundel,
    ];

    /// The cells of a 3 by 3 grid the dyes are laid in, row after row.
    pub fn shape(self) -> &'static [usize] {
        match self {
            Self::Chief => &[0, 1, 2],
            Self::Base => &[6, 7, 8],
            Self::Fess => &[3, 4, 5],
            Self::Pale => &[1, 4, 7],
            Self::Bend => &[0, 4, 8],
            Self::BendSinister => &[2, 4, 6],
            Self::Cross => &[1, 3, 4, 5, 7],
            Self::Saltire => &[0, 2, 4, 6, 8],
            Self::Border => &[0, 1, 2, 3, 5, 6, 7, 8],
            Self::Roundel => &[4],
        }
    }

    /// The pattern whose dyes lie in exactly the cells `dyed` of a 3 by 3 grid.
    pub fn of_cells(dyed: &[usize]) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|pattern| pattern.shape() == dyed)
    }

    /// Whether the pixel at column `x` and row `y` (from the top) of a cloth `width` by
    /// `height` pixels is of the pattern.
    pub fn covers(self, x: u32, y: u32, width: u32, height: u32) -> bool {
        let (fx, fy) = (
            (x as f32 + 0.5) / width as f32,
            (y as f32 + 0.5) / height as f32,
        );
        let near = |a: f32, b: f32, reach: f32| (a - b).abs() < reach;
        match self {
            Self::Chief => fy < 1.0 / 3.0,
            Self::Base => fy > 2.0 / 3.0,
            Self::Fess => (1.0 / 3.0..2.0 / 3.0).contains(&fy),
            Self::Pale => (1.0 / 3.0..2.0 / 3.0).contains(&fx),
            Self::Bend => near(fx, fy, 0.17),
            Self::BendSinister => near(1.0 - fx, fy, 0.17),
            Self::Cross => near(fx, 0.5, 0.13) || near(fy, 0.5, 0.11),
            Self::Saltire => near(fx, fy, 0.11) || near(1.0 - fx, fy, 0.11),
            Self::Border => x < 2 || y < 2 || x + 2 >= width || y + 2 >= height,
            Self::Roundel => {
                let (dx, dy) = ((fx - 0.5) * width as f32, (fy - 0.5) * height as f32);
                dx * dx + dy * dy <= (width as f32 / 4.0 + 0.5).powi(2)
            }
        }
    }
}

/// The patterns dyed on a banner, the first under the others: each layer is the number of its
/// pattern from 1 in its high four bits and its colour in its low four, 0 for none.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct BannerPatterns(pub [u8; MAX_BANNER_LAYERS]);

impl BannerPatterns {
    /// The layers, from the first dyed.
    pub fn layers(&self) -> impl Iterator<Item = (BannerPattern, DyeColor)> + '_ {
        self.0
            .iter()
            .filter(|&&layer| layer != 0)
            .filter_map(|&layer| {
                let pattern = *BannerPattern::ALL.get(usize::from(layer >> 4).checked_sub(1)?)?;
                Some((pattern, DyeColor::ALL[usize::from(layer & 0xF)]))
            })
    }

    pub fn is_empty(&self) -> bool {
        self.layers().next().is_none()
    }

    /// The patterns with `pattern` dyed `color` over them, `None` once they are as many as
    /// `MAX_BANNER_LAYERS`.
    pub fn with(mut self, pattern: BannerPattern, color: DyeColor) -> Option<Self> {
        let free = self.0.iter_mut().find(|layer| **layer == 0)?;
        let number = BannerPattern::ALL.iter().position(|&p| p == pattern)? as u8 + 1;
        let color = DyeColor::ALL.iter().position(|&c| c == color)? as u8;
        *free = number << 4 | color;
        Some(self)
    }
}

/// What a crafting grid of 3 by 3 cells, row after row, makes of a banner and dyes of one
/// colour laid in the shape of a pattern (`BannerPattern::shape`): the banner with the pattern
/// dyed over its others. `None` for any other grid, or a banner that holds as many patterns as
/// it can.
pub fn dye_banner(cells: &[Option<ItemStack>]) -> Option<ItemStack> {
    let filled: Vec<(usize, ItemStack)> = cells
        .iter()
        .enumerate()
        .filter_map(|(index, cell)| cell.map(|stack| (index, stack)))
        .collect();
    let mut banners = filled
        .iter()
        .filter(|(_, stack)| {
            matches!(stack.item_id.get_default_type(), ItemType::Block(id) if id.decor_kind() == Some(DecorKind::Banner))
        });
    let &(banner_cell, banner) = banners.next()?;
    if banners.next().is_some() {
        return None;
    }
    let dyed: Vec<usize> = filled
        .iter()
        .map(|&(index, _)| index)
        .filter(|&index| index != banner_cell)
        .collect();
    let mut colors = filled
        .iter()
        .filter(|&&(index, _)| index != banner_cell)
        .map(|(_, stack)| DyeColor::of_dye(stack.item_id));
    let color = colors.next()??;
    if !colors.all(|other| other == Some(color)) {
        return None;
    }
    let pattern = BannerPattern::of_cells(&dyed)?;
    let patterns = match banner.item_type {
        ItemType::Banner { patterns } => patterns,
        _ => BannerPatterns::default(),
    };
    Some(ItemStack {
        item_id: banner.item_id,
        item_type: ItemType::Banner {
            patterns: patterns.with(pattern, color)?,
        },
        nb: 1,
    })
}

/// What a frame or a pot shows: an item, and for a frame how many eighths of a turn it is
/// turned.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub item: ItemId,
    pub turn: u8,
}

/// What the item frames and the flower pots of the world show, the patterns of its banners and
/// the text of its signs, which the server sends to every player when they change.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Decorations {
    pub displays: Vec<(IVec3, Shown)>,
    pub banners: Vec<(IVec3, BannerPatterns)>,
    /// The lines of each sign written, as its editor shows them, which the clients draw on its
    /// face.
    pub signs: Vec<(IVec3, [String; crate::messages::SIGN_LINES])>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{stack, BlockHitbox, BlockTransparency, ItemType};

    #[test]
    fn every_block_of_the_furniture_is_placed_by_its_item_and_drops_it() {
        for id in BlockId::ENGINE {
            let Some(decor) = id.decor() else {
                continue;
            };
            assert_eq!(id.get_drop_table(), vec![(1, decor.item, 1)], "{id:?}");
            let ItemType::Block(placed) = decor.item.get_default_type() else {
                panic!("{:?} places no block", decor.item);
            };
            assert_eq!(placed.decor().map(|d| d.item), Some(decor.item));
            assert!(id.get_hardness().is_some(), "{id:?}");
        }
    }

    #[test]
    fn every_bedroll_is_used_by_a_right_click() {
        for id in BlockId::ENGINE.into_iter().filter(|id| id.is_bedroll()) {
            assert!(id.is_usable(), "{id:?}");
        }
    }

    #[test]
    fn a_click_on_a_canvas_shows_the_next_of_its_size_and_comes_back_to_the_first() {
        let mut canvas = BlockId::DawnPainting;
        for _ in 0..SMALL_CANVASES.len() {
            let (next, right) = canvas.next_canvas().unwrap();
            assert_eq!(right, None);
            canvas = next;
        }
        assert_eq!(canvas, BlockId::DawnPainting);
        let (left, right) = BlockId::ValleyPaintingRight.next_canvas().unwrap();
        assert_eq!(
            (left, right),
            (
                BlockId::SeascapePainting,
                Some(BlockId::SeascapePaintingRight)
            )
        );
    }

    #[test]
    fn the_halves_of_a_wide_canvas_find_each_other_on_every_wall() {
        for direction in BlockDirection::ALL {
            let (right, step) = BlockId::ForestPainting
                .other_painting_half(direction)
                .unwrap();
            assert_eq!(right, BlockId::ForestPaintingRight);
            let (left, back) = right.other_painting_half(direction).unwrap();
            assert_eq!((left, back), (BlockId::ForestPainting, -step));
            // along the wall
            assert_eq!(step.dot(direction.offset()), 0);
            assert_eq!(step.abs().max_element(), 1);
        }
        // seen from the south, looking north, the right is to the east
        assert_eq!(painting_right(BlockDirection::Front), IVec3::X);
    }

    #[test]
    fn the_furniture_is_seen_through_and_the_lanterns_glow() {
        for id in BlockId::ENGINE
            .into_iter()
            .filter(|id| id.decor().is_some())
        {
            let expected = match id.decor_kind() {
                Some(DecorKind::Bookshelf) => BlockTransparency::Solid,
                _ => BlockTransparency::Decoration,
            };
            assert_eq!(id.get_visibility(), expected, "{id:?}");
        }
        assert_eq!(BlockId::RedLantern.light_emission(), 15);
        assert_eq!(BlockId::HangingBlueLantern.light_emission(), 15);
        assert!(matches!(BlockId::ItemFrame.get_hitbox(), BlockHitbox::None));
        assert!(matches!(
            BlockId::ItemFrame.get_ray_hitbox(),
            BlockHitbox::Aabb(_)
        ));
    }

    #[test]
    fn the_patterns_of_a_banner_are_dyed_one_over_the_other_up_to_six() {
        let mut patterns = BannerPatterns::default();
        assert!(patterns.is_empty());
        for (n, pattern) in BannerPattern::ALL
            .into_iter()
            .take(MAX_BANNER_LAYERS)
            .enumerate()
        {
            patterns = patterns.with(pattern, DyeColor::ALL[n]).unwrap();
        }
        assert_eq!(patterns.with(BannerPattern::Roundel, DyeColor::Red), None);
        let layers: Vec<_> = patterns.layers().collect();
        assert_eq!(layers.len(), MAX_BANNER_LAYERS);
        assert_eq!(layers[0], (BannerPattern::Chief, DyeColor::White));
        assert_eq!(layers[5], (BannerPattern::BendSinister, DyeColor::Lime));
    }

    #[test]
    fn each_pattern_has_a_shape_of_its_own_and_covers_part_of_the_cloth() {
        for pattern in BannerPattern::ALL {
            assert_eq!(BannerPattern::of_cells(pattern.shape()), Some(pattern));
            let covered = (0..12)
                .flat_map(|x| (0..14).map(move |y| (x, y)))
                .filter(|&(x, y)| pattern.covers(x, y, 12, 14))
                .count();
            assert!(covered > 4 && covered < 12 * 14, "{pattern:?}: {covered}");
        }
    }

    #[test]
    fn dyes_laid_in_a_shape_around_a_banner_dye_its_pattern_over_the_others() {
        let stack = |item_id: ItemId| Some(stack(item_id, 1));
        let mut cells = [None; 9];
        cells[0] = stack(ItemId::BlueDye);
        cells[1] = stack(ItemId::BlueDye);
        cells[2] = stack(ItemId::BlueDye);
        cells[4] = stack(ItemId::WhiteBanner);
        let striped = dye_banner(&cells).unwrap();
        let ItemType::Banner { patterns } = striped.item_type else {
            panic!("{striped:?}");
        };
        assert_eq!(
            patterns.layers().collect::<Vec<_>>(),
            vec![(BannerPattern::Chief, DyeColor::Blue)]
        );
        // a red roundel over it
        let mut cells = [None; 9];
        cells[4] = stack(ItemId::RedDye);
        cells[7] = Some(striped);
        let ItemType::Banner { patterns } = dye_banner(&cells).unwrap().item_type else {
            panic!();
        };
        assert_eq!(patterns.layers().count(), 2);
        // dyes of two colours, or in no shape, make nothing
        cells[3] = stack(ItemId::BlueDye);
        assert_eq!(dye_banner(&cells), None);
        let mut cells = [None; 9];
        cells[0] = stack(ItemId::RedDye);
        cells[5] = stack(ItemId::RedDye);
        cells[4] = stack(ItemId::RedBanner);
        assert_eq!(dye_banner(&cells), None);
    }
}
