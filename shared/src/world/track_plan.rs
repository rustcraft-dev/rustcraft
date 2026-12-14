//! Planning a track before it is laid (`docs/rfcs/trains.md`, lot 3): from a point, the way the
//! track runs there, to where a player aims. The client draws the plan as it aims, and the server
//! makes the same one again and lays it, so that what is drawn is what is laid.

use std::f32::consts::FRAC_PI_4;

use bevy::math::Vec3;

use super::track::{
    allowed_speed, Curve, Section, TrackEnd, TrackPoint, TrackRefusal, Tracks, MAX_GRADE,
    MAX_SECTION, MIN_RADIUS,
};
use super::Globes;

/// How near the end of a track an aim is taken for that end.
pub const SNAP: f32 = 4.0;
/// How far a player lays track from where it stands.
pub const LAY_REACH: f32 = 128.0;
/// The longest a plan may be: several sections.
pub const MAX_PLAN: f32 = 384.0;
/// Below this length, a plan is one section: longer, its slope eases in on the first.
const EASED: f32 = 16.0;
/// The blocks of track a rail lays.
pub const BLOCKS_PER_RAIL: f32 = 2.0;

/// A track to lay: its points, the first where it starts from, each on the sheet of the first
/// unfolded.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub points: Vec<TrackPoint>,
    pub length: f32,
    /// Its tightest radius and its steepest grade (`Curve::limits`).
    pub radius: f32,
    pub grade: f32,
}

impl Plan {
    /// The curves between its points.
    pub fn curves(&self) -> impl Iterator<Item = Curve> + '_ {
        self.points
            .windows(2)
            .filter_map(|ends| Curve::between(ends[0], ends[1]))
    }

    /// The rails it takes.
    pub fn rails(&self) -> u32 {
        (self.length / BLOCKS_PER_RAIL).ceil() as u32
    }

    /// The speed its tightest curve allows, none for a straight track.
    pub fn speed(&self) -> Option<f32> {
        (self.radius < 4096.0).then(|| allowed_speed(self.radius))
    }

    /// The plan through `points`, if each of its sections may be laid.
    fn through(points: Vec<TrackPoint>) -> Result<Self, TrackRefusal> {
        let mut plan = Self {
            points,
            length: 0.0,
            radius: f32::INFINITY,
            grade: 0.0,
        };
        for ends in plan.points.windows(2) {
            let curve = Curve::between(ends[0], ends[1]).ok_or(TrackRefusal::TurnsBack)?;
            let (radius, grade) = curve.check()?;
            plan.length += curve.length();
            plan.radius = plan.radius.min(radius);
            plan.grade = plan.grade.max(grade);
        }
        Ok(plan)
    }
}

/// The end of the track within `SNAP` of `at`, the way `along` leaves it or goes on from it: none
/// when no track ends there.
pub fn end_near(tracks: &Tracks, globes: &Globes, at: Vec3, along: Vec3) -> Option<TrackEnd> {
    let (_, node) = tracks
        .nodes()
        .map(|(id, node)| (globes.distance(at, node.at), id))
        .filter(|(apart, _)| *apart <= SNAP)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let end = TrackEnd { node, ahead: true };
    let point = tracks.leaving(end)?;
    let seam = globes.unfolding(at, point.at).unwrap_or_default();
    let ahead = seam.way(point.along).dot(along) >= 0.0;
    Some(TrackEnd { node, ahead })
}

/// The track from `from` to `to`: onto the end of a track that is there, else an arc of a circle
/// that leaves `from` the way it runs, and climbs as much of the way as a track may.
pub fn plan(
    tracks: &Tracks,
    globes: &Globes,
    from: TrackPoint,
    to: Vec3,
) -> Result<Plan, TrackRefusal> {
    let seam = globes.unfolding(from.at, to).unwrap_or_default();
    let aim = seam.point(to);
    let onto = end_near(tracks, globes, to, seam.inverse().way(aim - from.at))
        .and_then(|end| tracks.leaving(end))
        .map(|end| TrackPoint {
            at: seam.point(globes.nearest(to, end.at)),
            along: {
                let turn = globes.unfolding(to, end.at).unwrap_or_default();
                seam.way(turn.way(end.along))
            },
        })
        // not the end it starts from
        .filter(|end| end.at.distance(from.at) > 1.0);
    match onto {
        Some(end) => join(from, end),
        None => bend(from, aim),
    }
}

/// The track from `from` that goes on by `to`.
fn join(from: TrackPoint, to: TrackPoint) -> Result<Plan, TrackRefusal> {
    let whole = Curve::between(from, to).ok_or(TrackRefusal::TurnsBack)?;
    let length = whole.length();
    if length > MAX_PLAN {
        return Err(TrackRefusal::Length(length));
    }
    let pieces = (length / MAX_SECTION).ceil().max(1.0) as u32;
    let points = (0..=pieces)
        .map(|i| match i {
            0 => from,
            i if i == pieces => to,
            i => whole.point(length * i as f32 / pieces as f32),
        })
        .collect();
    Plan::through(points)
}

/// The arc of a circle from `from` to the column of `to`, and to its height as far as the grade
/// allows.
fn bend(from: TrackPoint, to: Vec3) -> Result<Plan, TrackRefusal> {
    let ahead = Vec3::new(from.along.x, 0.0, from.along.z).normalize_or(Vec3::NEG_Z);
    let right = ahead.cross(Vec3::Y);
    let gone = (to - from.at).with_y(0.0);
    let (x, z) = (gone.dot(right), gone.dot(ahead));
    let chord = x.hypot(z);
    // past a half turn, it would end behind where it starts
    if z <= 0.0 {
        return Err(TrackRefusal::TurnsBack);
    }
    // a hair aside is straight on
    let straight = x.abs() < 0.02 * chord;
    let (angle, radius, length) = if straight {
        (0.0, f32::INFINITY, z)
    } else {
        let angle = 2.0 * x.atan2(z);
        let radius = chord / (2.0 * (angle / 2.0).sin().abs());
        (angle, radius, radius * angle.abs())
    };
    if radius < MIN_RADIUS {
        return Err(TrackRefusal::Radius(radius));
    }
    if length > MAX_PLAN {
        return Err(TrackRefusal::Length(length));
    }
    let eased = if length >= EASED { 2.0 } else { 1.0 };
    let pieces = (length / MAX_SECTION)
        .max(angle.abs() / FRAC_PI_4)
        .max(eased)
        .ceil();
    let piece = length / pieces;
    // the grade changes over the first piece, and is kept over the others
    let before = from.along.y / from.along.x.hypot(from.along.z);
    let rise = to.y - from.at.y;
    let grade =
        ((rise - piece * before / 2.0) / (length - piece / 2.0)).clamp(-MAX_GRADE, MAX_GRADE);
    let points = (0..=pieces as u32)
        .map(|i| {
            if i == 0 {
                return from;
            }
            let along = i as f32 * piece;
            let up = piece * (before + grade) / 2.0 + (along - piece) * grade;
            let turned = angle * i as f32 / pieces;
            let way = ahead * turned.cos() + right * turned.sin();
            let flat = if straight {
                ahead * along
            } else {
                (ahead * turned.abs().sin() + right * angle.signum() * (1.0 - turned.cos()))
                    * radius
            };
            TrackPoint {
                at: from.at + flat + Vec3::Y * up,
                along: (way + Vec3::Y * grade).normalize(),
            }
        })
        .collect();
    Plan::through(points)
}

/// Lays `plan`: its sections. All of them, or none.
pub fn lay(
    tracks: &mut Tracks,
    globes: &Globes,
    plan: &Plan,
) -> Result<Vec<Section>, TrackRefusal> {
    let mut laid = tracks.clone();
    let mut sections = Vec::new();
    let mut points = plan.points.iter();
    let Some(first) = points.next() else {
        return Ok(sections);
    };
    let mut end = laid.end_at(*first, globes);
    for point in points {
        let next = laid.end_at(*point, globes);
        laid.lay(end, next.opposite(), globes)?;
        sections.push(Section::new(end, next.opposite()));
        end = next;
    }
    *tracks = laid;
    Ok(sections)
}

/// The point of the tracks nearest to `at`, within `reach`: its section, how far along it, and
/// the way the track runs there, seen from `at`.
pub fn nearest(
    tracks: &Tracks,
    globes: &Globes,
    at: Vec3,
    reach: f32,
) -> Option<(Section, f32, TrackPoint)> {
    let apart = |point: Vec3| globes.distance(at, globes.point(point));
    let mut nearest: Option<(f32, Section, f32, TrackPoint)> = None;
    for section in tracks.sections() {
        let Some(curve) = tracks.curve(section, globes) else {
            continue;
        };
        let length = curve.length();
        // nothing of it is near
        if apart(curve.point(length / 2.0).at) > length / 2.0 + reach {
            continue;
        }
        for i in 0..=(length * 4.0) as u32 {
            let along = i as f32 / 4.0;
            let point = curve.point(along);
            let distance = apart(point.at);
            if distance <= reach && nearest.as_ref().is_none_or(|near| distance < near.0) {
                nearest = Some((distance, *section, along, point));
            }
        }
    }
    let (_, section, along, point) = nearest?;
    let point = point.on_sheet(globes);
    let seam = globes.unfolding(at, point.at).unwrap_or_default();
    let seen = TrackPoint {
        at: seam.point(point.at),
        along: seam.way(point.along),
    };
    Some((section, along, seen))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Sheets;

    const START: TrackPoint = TrackPoint {
        at: Vec3::new(0.5, 64.0, 0.5),
        along: Vec3::NEG_Z,
    };

    fn plain(to: Vec3) -> Result<Plan, TrackRefusal> {
        plan(&Tracks::default(), &Globes::default(), START, to)
    }

    /// The bug caught: a track drawn to the side it is not aimed at, or short of it.
    #[test]
    fn a_plan_ends_where_it_is_aimed_straight_or_bent() {
        for to in [
            Vec3::new(0.5, 64.0, -60.0),
            Vec3::new(30.0, 64.0, -60.0),
            Vec3::new(-50.0, 66.0, -70.0),
            Vec3::new(-60.0, 64.0, -10.0),
        ] {
            let plan = plain(to).unwrap();
            let end = plan.points.last().unwrap();
            assert!(end.at.distance(to) < 0.1, "{to}: {end:?}");
            assert_eq!(plan.points[0], START);
        }
    }

    #[test]
    fn a_plan_that_no_train_could_take_is_refused() {
        assert!(matches!(
            plain(Vec3::new(10.0, 64.0, -4.0)),
            Err(TrackRefusal::Radius(_))
        ));
        assert!(matches!(
            plain(Vec3::new(40.0, 64.0, 60.0)),
            Err(TrackRefusal::TurnsBack)
        ));
        // too steep: it goes as high as it may
        let plan = plain(Vec3::new(0.5, 90.0, -60.0)).unwrap();
        assert!(plan.points.last().unwrap().at.y < 70.0);
        assert!(plan.grade <= MAX_GRADE * 1.02);
    }

    /// The bug caught: a track aimed at the end of another that stops beside it, where a train
    /// would fall; over an edge of a round world too.
    #[test]
    fn a_plan_aimed_at_a_track_goes_on_by_it() {
        let sheets = Sheets::earth();
        let edge = sheets.half() as f32;
        for (globes, x, z) in [
            (Globes::default(), 0.0, 0.0),
            (Globes::of(Some(sheets), None), 200.0, edge),
        ] {
            let mut tracks = Tracks::default();
            let point = |dx: f32, dz: f32| TrackPoint {
                at: Vec3::new(x + dx, 70.0, z + dz),
                along: Vec3::Z,
            };
            let there = plan(&tracks, &globes, point(8.0, 60.0), point(8.0, 100.0).at).unwrap();
            lay(&mut tracks, &globes, &there).unwrap();
            let from = point(0.0, -40.0);
            let near = point(8.0 + 1.5, 61.0).on_sheet(&globes).at;
            let onto = plan(&tracks, &globes, from, near).unwrap();
            lay(&mut tracks, &globes, &onto).unwrap();
            let loose = tracks
                .nodes()
                .flat_map(|(node, _)| [true, false].map(|ahead| TrackEnd { node, ahead }))
                .filter(|end| tracks.at_end(*end).next().is_none())
                .count();
            assert_eq!(loose, 2);
        }
    }
}
