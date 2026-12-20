//! The Thread (*le Fil*, `docs/rfcs/orbital-stations.md`, 11): the space elevator. A fixed
//! station (`Motion::Fixed`) stays over one place of the ground; an **orbital anchor** laid in it
//! and a **ground anchor** laid on the ground under it hold the two ends of a cable, the thread,
//! which is drawn from one to the other through every frame it goes through, and which the cabin
//! of the next lot rides (`Solar::thread_path`).
//!
//! A station keeps its thread (`Station::thread`): either end may be laid first, the second one
//! links the pair, and breaking either clears its end.

use bevy::math::{IVec2, IVec3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::{build_cube, Motion, Station, STATION_DOMAIN};
use crate::world::solar::{on_ball, Frame, Solar, HYSTERESIS};
use crate::world::{BlockHitbox, BlockId, ChunkMap, SEA_LEVEL};

/// How far across from the column a fixed station hangs over a ground anchor holds its thread,
/// in blocks of the land.
pub const GROUND_REACH: f32 = 32.0;

/// The two ends of the thread of a station: the cells of its anchors, each `None` until laid.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Thread {
    /// The orbital anchor, in the station's alcove.
    pub orbital: Option<IVec3>,
    /// The ground anchor, in the frame of the Earth.
    pub ground: Option<IVec3>,
}

impl Thread {
    /// Whether both ends are laid: the cable is stretched between them.
    pub fn is_linked(&self) -> bool {
        self.orbital.is_some() && self.ground.is_some()
    }

    pub fn end(&self, end: End) -> Option<IVec3> {
        match end {
            End::Orbital => self.orbital,
            End::Ground => self.ground,
        }
    }

    pub fn set(&mut self, end: End, at: Option<IVec3>) {
        match end {
            End::Orbital => self.orbital = at,
            End::Ground => self.ground = at,
        }
    }

    /// Whether `station` may keep it: a fixed station's, its orbital anchor in its cube.
    pub fn fits(&self, station: &Station) -> bool {
        let fixed = matches!(station.motion, Motion::Fixed { .. });
        let (low, high) = build_cube(station.alcove);
        let inside = self
            .orbital
            .is_none_or(|at| at.cmpge(low).all() && at.cmple(high).all());
        *self == Thread::default() || (fixed && inside)
    }
}

/// An end of a thread, and the block that holds it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End {
    Orbital,
    Ground,
}

impl End {
    pub const ALL: [End; 2] = [End::Orbital, End::Ground];

    /// The name of its block in the pack `space`.
    pub fn block_name(self) -> &'static str {
        match self {
            End::Orbital => "orbital_anchor",
            End::Ground => "ground_anchor",
        }
    }

    /// The end `block` holds, if it is an anchor.
    pub fn of(block: BlockId) -> Option<End> {
        let name = block.name()?;
        Self::ALL.into_iter().find(|end| end.block_name() == name)
    }

    /// Its block, while the pack `space` is loaded.
    pub fn block(self) -> Option<BlockId> {
        BlockId::from_name(self.block_name())
    }
}

/// Why an anchor cannot be laid where a player tried.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadRefusal {
    /// The world has no solar system.
    NoSystem,
    /// An orbital anchor out of the frame of a station.
    NotInStation,
    /// An orbital anchor in a station that goes round the Earth: only a fixed one stays over the
    /// ground.
    NotFixed,
    /// A ground anchor out of the frame of the Earth, or over its ceiling.
    NotOnEarth,
    /// A ground anchor where no fixed station hangs within `GROUND_REACH`; the column under the
    /// nearest one, if any.
    NoStationOver { nearest: Option<IVec2> },
    /// A ground anchor under a block: the cable would cross it.
    Roofed,
    /// The station already has that end of its thread.
    Taken,
    /// A cabin called at an anchor whose thread has no other end yet.
    Unlinked,
    /// A cabin called at an anchor that holds no thread: laid by a command or a mod, or refused.
    NoThread,
}

/// A leg of the path of a thread: from `from` to `to`, points of the map of `frame`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThreadLeg {
    pub frame: Frame,
    pub from: Vec3,
    pub to: Vec3,
}

/// Where the anchor of `end` may be laid at the cell `at` of `chunks`: the rank of the station
/// whose thread it then holds, or why not.
pub fn may_lay(chunks: &ChunkMap, end: End, at: IVec3) -> Result<usize, ThreadRefusal> {
    let solar = chunks.solar().ok_or(ThreadRefusal::NoSystem)?;
    match end {
        End::Orbital => solar.orbital_station(at),
        End::Ground => {
            let rank = solar.ground_station(at)?;
            if roofed(chunks, at, solar.ceiling) {
                return Err(ThreadRefusal::Roofed);
            }
            Ok(rank)
        }
    }
}

/// Whether a block with a collision box lies over the cell `at` up to the height `ceiling`: a
/// chunk not loaded is open.
fn roofed(chunks: &ChunkMap, at: IVec3, ceiling: i32) -> bool {
    (at.y + 1..ceiling).any(|y| {
        chunks
            .get_block(IVec3::new(at.x, y, at.z))
            .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
    })
}

/// Where the straight line from `out` to `inside` (within the ball) first meets the ball of
/// radius `radius` around `middle`: `out` itself when it is in the ball.
fn entering(out: Vec3, inside: Vec3, middle: Vec3, radius: f32) -> Vec3 {
    let (way, off) = (inside - out, out - middle);
    let a = way.length_squared();
    let b = off.dot(way);
    let c = off.length_squared() - radius * radius;
    if c <= 0.0 || a <= f32::EPSILON {
        return out;
    }
    let t = (-b - (b * b - a * c).max(0.0).sqrt()) / a;
    out + way * t.clamp(0.0, 1.0)
}

impl Solar {
    /// The rank of the station an orbital anchor laid at the cell `at` holds the thread of, or
    /// why none.
    pub fn orbital_station(&self, at: IVec3) -> Result<usize, ThreadRefusal> {
        let Frame::Station(rank) = self.frame_of(at.as_vec3() + 0.5) else {
            return Err(ThreadRefusal::NotInStation);
        };
        let station = &self.stations[rank];
        if !matches!(station.motion, Motion::Fixed { .. }) {
            return Err(ThreadRefusal::NotFixed);
        }
        if station.thread.orbital.is_some() {
            return Err(ThreadRefusal::Taken);
        }
        Ok(rank)
    }

    /// The column of the land of the Earth a fixed station hangs over, as seen from the column
    /// `near`: on a round Earth the column under its way from the middle of the ball, on a flat
    /// one that of the land wrapped from the square of `near` (`anchor_of`). None for a station
    /// that goes round.
    pub fn ground_under(&self, station: &Station, near: Vec2) -> Option<Vec2> {
        let Motion::Fixed { from } = station.motion else {
            return None;
        };
        let way = from.normalize_or(Vec3::Y);
        Some(match &self.land {
            Some(land) => land.column_under(way.as_dvec3()).as_vec2(),
            None => self.column_under(way, Self::anchor_of(near.x, near.y)),
        })
    }

    /// How far across the column `column` is from the column `near`, over the edges of the
    /// sheets of a round Earth.
    fn across(&self, near: Vec2, column: Vec2) -> f32 {
        let (from, to) = (
            Vec3::new(near.x, 0.0, near.y),
            Vec3::new(column.x, 0.0, column.y),
        );
        let seen = (self.land.as_ref())
            .and_then(|land| land.unfolding(from, to))
            .map_or(to, |seam| seam.point(to));
        Vec2::new(seen.x - from.x, seen.z - from.z).length()
    }

    /// The rank of the station a ground anchor laid at the cell `at` holds the thread of: the
    /// first fixed station within `GROUND_REACH` of it without a ground anchor. Its roof is
    /// not looked at (`may_lay`).
    pub fn ground_station(&self, at: IVec3) -> Result<usize, ThreadRefusal> {
        let centre = at.as_vec3() + 0.5;
        if self.frame_of(centre) != Frame::Earth || at.y >= self.ceiling {
            return Err(ThreadRefusal::NotOnEarth);
        }
        let near = Vec2::new(centre.x, centre.z);
        let mut nearest: Option<(f32, Vec2)> = None;
        let mut taken = false;
        for (rank, station) in self.stations.iter().enumerate() {
            let Some(column) = self.ground_under(station, near) else {
                continue;
            };
            let apart = self.across(near, column);
            if apart <= GROUND_REACH {
                if station.thread.ground.is_none() {
                    return Ok(rank);
                }
                taken = true;
            } else if nearest.is_none_or(|(least, _)| apart < least) {
                nearest = Some((apart, column));
            }
        }
        Err(if taken {
            ThreadRefusal::Taken
        } else {
            ThreadRefusal::NoStationOver {
                nearest: nearest.map(|(_, column)| column.floor().as_ivec2()),
            }
        })
    }

    /// Where the point `at` of the land of the Earth is in space at `time`, at its height: a
    /// round land on its ball; a flat one wrapped whole from the square of its own column
    /// (`anchor_of`), as who climbs from there leaves it (`Solar::crossing`).
    pub fn earth_point(&self, at: Vec3, time: f64) -> Vec3 {
        let from = match &self.land {
            Some(land) => on_ball(land, self.earth, at).0,
            None => {
                let column = Vec2::new(at.x, at.z);
                let turn = self.wrapped(column, Self::anchor_of(at.x, at.z), 1.0);
                turn * (Vec3::Y * (self.earth + at.y - SEA_LEVEL as f32))
            }
        };
        self.centre + self.earth_turn(time) * from
    }

    /// The path of the thread of the station of rank `rank` at `time`, from the ground to the
    /// station, if it is linked: three legs end to end, each in its frame, joined where a
    /// traveller crosses from one frame to the next. In the frame of the Earth, from the top of
    /// the ground anchor straight up to where one leaves the Earth; in the open space, from where
    /// that climber comes out to where the straight line to the orbital anchor comes into the
    /// station's domain; in the station's frame, from there to the middle of the orbital anchor.
    pub fn thread_path(&self, rank: usize, time: f64) -> Option<[ThreadLeg; 3]> {
        let thread = self.stations.get(rank)?.thread;
        self.thread_path_between(rank, thread.ground?, thread.orbital?, time)
    }

    /// `thread_path` for the anchors at `ground` and `orbital`, whether the station still holds
    /// them or not: the path a cabin that left on it rides to its end (`players::cabin`).
    pub fn thread_path_between(
        &self,
        rank: usize,
        ground: IVec3,
        orbital: IVec3,
        time: f64,
    ) -> Option<[ThreadLeg; 3]> {
        let station = self.stations.get(rank)?;
        let foot = ground.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
        let top = foot.with_y(self.ceiling as f32 + HYSTERESIS);
        let out = self.earth_point(top, time);
        let place = self.station_place(station, time);
        let hold = orbital.as_vec3() + 0.5;
        let entry = entering(
            out,
            place + (hold - station.middle()),
            place,
            STATION_DOMAIN,
        );
        Some([
            ThreadLeg {
                frame: Frame::Earth,
                from: foot,
                to: top,
            },
            ThreadLeg {
                frame: Frame::Space,
                from: out,
                to: entry,
            },
            ThreadLeg {
                frame: Frame::Station(rank),
                from: station.middle() + (entry - place),
                to: hold,
            },
        ])
    }

    /// How the axes of the land at its point `at` lie in space at `time`: those a climber
    /// leaving the Earth there takes along (`Solar::crossing`), as `earth_point` places it.
    pub fn earth_axes(&self, at: Vec3, time: f64) -> Quat {
        let turn = match &self.land {
            Some(land) => on_ball(land, self.earth, at).1,
            None => self.wrapped(Vec2::new(at.x, at.z), Self::anchor_of(at.x, at.z), 1.0),
        };
        self.earth_turn(time) * turn
    }

    /// The thread of the station of rank `rank` in space at `time`, if it is linked: where the
    /// top of its ground anchor is on the ball of the Earth, where it leaves the Earth's frame
    /// (`thread_path`), and its orbital anchor.
    pub fn thread_in_space(&self, rank: usize, time: f64) -> Option<[Vec3; 3]> {
        let [earth, space, aboard] = self.thread_path(rank, time)?;
        let station = &self.stations[rank];
        let place = self.station_place(station, time);
        Some([
            self.earth_point(earth.from, time),
            space.from,
            place + (aboard.to - station.middle()),
        ])
    }
}

#[cfg(test)]
mod tests;
