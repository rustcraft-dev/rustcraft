//! The railway tracks (`docs/rfcs/trains.md`): a graph of curves laid over the blocks, not in
//! them. A node (`TrackNode`) is a point of the track and the way it runs there; a section
//! (`Section`) joins two of them by a smooth curve (`Curve`). Several sections may leave a node
//! by the same end, as at a switch, and one that arrives by an end of a node goes on by the
//! other: the two run the same way there, so that a train never turns sharply.
//!
//! The world holds them as it holds the power lines (`ChunkMap::tracks`): whole, whatever chunks
//! are loaded, so that a train runs on a line whose land is not. The server saves them in
//! `world.ron` and tells every client of every change (`TrackMsg`).
//!
//! In a round world the nodes are on their own sheets (`Globes`), and a section may cross an
//! edge: its curve is laid on the sheet of its first node unfolded, past the edge, and
//! `TrackPoint::on_sheet` brings a point of it to where it is.

use std::collections::{BTreeMap, BTreeSet};

use bevy::math::Vec3;
use serde::{Deserialize, Serialize};

use super::Globes;
use crate::features::FeatureCodec;

/// The longest a section may be, in blocks: a longer stretch is several.
pub const MAX_SECTION: f32 = 128.0;
/// The shortest a section may be, in blocks.
pub const MIN_SECTION: f32 = 2.0;
/// The tightest a curve may be, in blocks of radius.
pub const MIN_RADIUS: f32 = 24.0;
/// The steepest a track may be, in blocks of height a block along it.
pub const MAX_GRADE: f32 = 0.04;
/// The push aside a curve may be taken with, in blocks/s²: what sets its speed.
const SIDE_PUSH: f32 = 12.0;
/// How far, along a curve, the points its lengths are measured at are from each other, in blocks.
const STEP: f32 = 1.0;
/// What the limits are let go past by: the curve of an arc of a circle is not quite one.
const SLACK: f32 = 1.02;

/// The speed a train may take a curve of `radius` blocks at, in blocks/s.
pub fn allowed_speed(radius: f32) -> f32 {
    (SIDE_PUSH * radius).sqrt()
}

/// A node of the tracks, named by a number no other node of the world has.
#[derive(
    Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default,
)]
pub struct NodeId(pub u32);

/// A point of the tracks: where the bed is, midway between the rails, and the way the track runs
/// there, of length 1.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct TrackNode {
    pub at: Vec3,
    pub heading: Vec3,
}

/// One of the two ends of a node: that its heading points to, or the other.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrackEnd {
    pub node: NodeId,
    pub ahead: bool,
}

impl TrackEnd {
    /// The other end of the node: that a train which leaves by this one came by.
    pub fn opposite(self) -> Self {
        Self {
            ahead: !self.ahead,
            ..self
        }
    }
}

/// A stretch of track that leaves a node by an end, and reaches another by an end. `a` is the
/// lower of the two, so that a section has one way of being written; it is measured from `a`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Section {
    pub a: TrackEnd,
    pub b: TrackEnd,
}

impl Section {
    /// The section between the ends `p` and `q`, in either order.
    pub fn new(p: TrackEnd, q: TrackEnd) -> Self {
        Self {
            a: p.min(q),
            b: p.max(q),
        }
    }
}

/// The tracks of a world as they are saved and sent.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct TrackMap {
    pub nodes: Vec<(NodeId, TrackNode)>,
    pub sections: Vec<Section>,
    /// Those of `sections` whose bed the server has yet to make (`Tracks::unbuilt`).
    #[serde(default)]
    pub unbuilt: Vec<Section>,
}

impl TrackMap {
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }
}

/// A message of the tracks.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum TrackMsg {
    /// Server to client: every track of the world, at join and when one changes.
    All(TrackMap),
    /// Client to server: lay track from a point to another with the track layer in hand
    /// (`track_plan::plan`), and make its bed.
    Lay { from: TrackPoint, to: Vec3 },
    /// Client to server: take up the section nearest to a point, with the track layer in hand.
    Lift { at: Vec3 },
    /// Client to server: put the vehicle, off its rails, back on the track beside it.
    Rerail(crate::vehicles::VehicleId),
    /// Server to client: what became of a `Lay`, a `Lift` or a `Rerail`, to show the player: the
    /// key of a text, and what it says of.
    Told(TrackNews),
}

/// What the server answers to the track layer.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum TrackNews {
    /// Laid, in blocks.
    Laid(f32),
    /// Lifted.
    Lifted,
    /// Nothing to lift there.
    NoTrack,
    /// A train stands on it.
    Occupied,
    /// Back on its rails.
    Rerailed,
    /// No room on the track, or none near enough.
    NoRoom,
    /// Not enough rails: how many it takes.
    Rails(u32),
    Refused(TrackRefusal),
    /// The player may not build there, or is too far from it.
    Forbidden,
}

impl FeatureCodec for TrackMsg {
    const FEATURE: &'static str = "rustcraft:engineering/tracks";
}

/// A point of a section, and the way the track runs there, of length 1.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct TrackPoint {
    pub at: Vec3,
    pub along: Vec3,
}

impl TrackPoint {
    /// Where the point is, when its section took it past the edge of a sheet.
    pub fn on_sheet(self, globes: &Globes) -> Self {
        globes.seam_at(self.at).map_or(self, |seam| Self {
            at: seam.point(self.at),
            along: seam.way(self.along),
        })
    }
}

/// The curve of a section: a cubic one, that leaves its first node and reaches its second the way
/// they run. Between two nodes of an arc of a circle, it is that arc to less than a hundredth of
/// a block.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    /// Its two ends, and between them the points it leans toward.
    poles: [Vec3; 4],
    /// The length of the curve up to each of the points that cut it in equal parts of its
    /// parameter, from 0 to its whole length.
    lengths: Vec<f32>,
}

impl Curve {
    /// The curve from `from` to `to`, two points of a track that runs from one to the other. None
    /// when it would have to turn back on itself.
    pub fn between(from: TrackPoint, to: TrackPoint) -> Option<Self> {
        let chord = to.at - from.at;
        let apart = chord.length();
        let way = chord.try_normalize()?;
        let turn = (from.along.dot(way) + to.along.dot(way)) / 2.0;
        if turn <= 0.0 {
            return None;
        }
        // that of an arc of a circle whose chord makes this angle with its ends
        let reach = apart * 2.0 / (3.0 * (1.0 + turn));
        let mut curve = Self {
            poles: [
                from.at,
                from.at + from.along * reach,
                to.at - to.along * reach,
                to.at,
            ],
            lengths: Vec::new(),
        };
        let parts = (apart / STEP).ceil().max(4.0) as usize;
        let mut length = 0.0;
        let mut last = from.at;
        curve.lengths = (0..=parts)
            .map(|i| {
                let at = curve.at(i as f32 / parts as f32);
                length += at.distance(last);
                last = at;
                length
            })
            .collect();
        Some(curve)
    }

    pub fn length(&self) -> f32 {
        self.lengths.last().copied().unwrap_or(0.0)
    }

    fn at(&self, t: f32) -> Vec3 {
        let [a, b, c, d] = self.poles;
        let u = 1.0 - t;
        a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
    }

    /// The first and the second derivative of `at`.
    fn slopes(&self, t: f32) -> (Vec3, Vec3) {
        let [a, b, c, d] = self.poles;
        let u = 1.0 - t;
        (
            (b - a) * (3.0 * u * u) + (c - b) * (6.0 * u * t) + (d - c) * (3.0 * t * t),
            (c - 2.0 * b + a) * (6.0 * u) + (d - 2.0 * c + b) * (6.0 * t),
        )
    }

    /// The parameter of the point `along` blocks from the first end.
    fn parameter(&self, along: f32) -> f32 {
        let parts = self.lengths.len() - 1;
        let next = self.lengths.partition_point(|length| *length < along);
        let next = next.clamp(1, parts);
        let (low, high) = (self.lengths[next - 1], self.lengths[next]);
        let within = ((along - low) / (high - low)).clamp(0.0, 1.0);
        ((next - 1) as f32 + within) / parts as f32
    }

    /// The point `along` blocks from the first end, at the nearest end past them.
    pub fn point(&self, along: f32) -> TrackPoint {
        let t = self.parameter(along);
        TrackPoint {
            at: self.at(t),
            along: self.slopes(t).0.normalize_or(Vec3::Z),
        }
    }

    /// The tightest radius of the curve seen from above, in blocks, and its steepest grade:
    /// infinite when it is straight, and 0 when it is level.
    pub fn limits(&self) -> (f32, f32) {
        let parts = self.lengths.len() - 1;
        (0..=parts).fold((f32::INFINITY, 0.0), |(radius, grade), i| {
            let (way, bend) = self.slopes(i as f32 / parts as f32);
            let flat = way.x.hypot(way.z);
            let turning = (way.x * bend.z - way.z * bend.x).abs();
            (
                f32::min(radius, flat.powi(3) / turning),
                f32::max(grade, way.y.abs() / flat),
            )
        })
    }

    /// Its limits, if a section may be it.
    pub fn check(&self) -> Result<(f32, f32), TrackRefusal> {
        let length = self.length();
        if !(MIN_SECTION / SLACK..=MAX_SECTION * SLACK).contains(&length) {
            return Err(TrackRefusal::Length(length));
        }
        let (radius, grade) = self.limits();
        if radius < MIN_RADIUS / SLACK {
            return Err(TrackRefusal::Radius(radius));
        }
        if grade > MAX_GRADE * SLACK {
            return Err(TrackRefusal::Grade(grade));
        }
        Ok((radius, grade))
    }
}

/// Why a section cannot be laid.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum TrackRefusal {
    /// One of its nodes is not of the tracks.
    NoNode,
    AlreadyLaid,
    /// It would turn back on itself.
    TurnsBack,
    /// Shorter than `MIN_SECTION`, or longer than `MAX_SECTION`.
    Length(f32),
    /// Tighter than `MIN_RADIUS`.
    Radius(f32),
    /// Steeper than `MAX_GRADE`.
    Grade(f32),
}

impl std::fmt::Display for TrackRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::NoNode => write!(f, "there is no track there"),
            Self::AlreadyLaid => write!(f, "a track is laid there already"),
            Self::TurnsBack => write!(f, "the track would turn back on itself"),
            Self::Length(length) => write!(
                f,
                "a section is {MIN_SECTION} to {MAX_SECTION} blocks long, not {length:.0}"
            ),
            Self::Radius(radius) => write!(
                f,
                "a radius of {radius:.0} blocks is too tight: {MIN_RADIUS} at least"
            ),
            Self::Grade(grade) => write!(
                f,
                "a grade of {:.1} % is too steep: {:.0} % at most",
                grade * 100.0,
                MAX_GRADE * 100.0
            ),
        }
    }
}

/// The tracks of a world, whether they changed since the server last told the clients
/// (`take_changed`), and a count of their changes (`version`).
#[derive(Default, Clone, Debug)]
pub struct Tracks {
    nodes: BTreeMap<NodeId, TrackNode>,
    sections: BTreeSet<Section>,
    /// The sections whose bed is yet to be made (`server::world::earthworks`).
    unbuilt: BTreeSet<Section>,
    changed: bool,
    version: u64,
}

impl Tracks {
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    pub fn node(&self, id: NodeId) -> Option<&TrackNode> {
        self.nodes.get(&id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &TrackNode)> {
        self.nodes.iter().map(|(id, node)| (*id, node))
    }

    pub fn sections(&self) -> impl ExactSizeIterator<Item = &Section> {
        self.sections.iter()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// The point at `end`, the way the track leaves it.
    pub fn leaving(&self, end: TrackEnd) -> Option<TrackPoint> {
        let node = self.nodes.get(&end.node)?;
        Some(TrackPoint {
            at: node.at,
            along: if end.ahead {
                node.heading
            } else {
                -node.heading
            },
        })
    }

    /// The curve of `section`, from its end `a`, on the sheet of its node unfolded. None when a
    /// node of it is missing.
    pub fn curve(&self, section: &Section, globes: &Globes) -> Option<Curve> {
        let from = self.leaving(section.a)?;
        let mut to = self.leaving(section.b)?;
        if let Some(seam) = globes.unfolding(from.at, to.at) {
            to = TrackPoint {
                at: seam.point(to.at),
                along: seam.way(to.along),
            };
        }
        to.along = -to.along;
        Curve::between(from, to)
    }

    /// Adds a node at `point`, or finds that which stands there already and runs the same way or
    /// the other: the end of it that goes on along `point`.
    pub fn end_at(&mut self, point: TrackPoint, globes: &Globes) -> TrackEnd {
        /// How near two nodes are one, in blocks, and how much the same way they run.
        const NEAR: f32 = 0.5;
        const ALIGNED: f32 = 0.995;
        let point = point.on_sheet(globes);
        let same = self.nodes.iter().find_map(|(id, node)| {
            let seam = globes.unfolding(point.at, node.at).unwrap_or_default();
            let facing = seam.way(node.heading).dot(point.along);
            (seam.point(node.at).distance(point.at) <= NEAR && facing.abs() >= ALIGNED).then_some(
                TrackEnd {
                    node: *id,
                    ahead: facing > 0.0,
                },
            )
        });
        same.unwrap_or_else(|| {
            let node = NodeId(self.nodes.keys().last().map_or(0, |last| last.0 + 1));
            self.nodes.insert(
                node,
                TrackNode {
                    at: point.at,
                    heading: point.along,
                },
            );
            TrackEnd { node, ahead: true }
        })
    }

    /// Lays a section between the ends `p` and `q`: its curve. Refused, the nodes added for it go.
    pub fn lay(
        &mut self,
        p: TrackEnd,
        q: TrackEnd,
        globes: &Globes,
    ) -> Result<Curve, TrackRefusal> {
        let section = Section::new(p, q);
        match self.check(&section, globes) {
            Ok(curve) => {
                self.sections.insert(section);
                self.touched();
                Ok(curve)
            }
            Err(refusal) => {
                self.drop_lone_nodes();
                Err(refusal)
            }
        }
    }

    /// The curve of `section`, if it may be laid.
    fn check(&self, section: &Section, globes: &Globes) -> Result<Curve, TrackRefusal> {
        let Section { a: p, b: q } = section;
        if self.sections.contains(section) {
            return Err(TrackRefusal::AlreadyLaid);
        }
        if !self.nodes.contains_key(&p.node) || !self.nodes.contains_key(&q.node) {
            return Err(TrackRefusal::NoNode);
        }
        let curve = self.curve(section, globes).ok_or(TrackRefusal::TurnsBack)?;
        curve.check()?;
        Ok(curve)
    }

    /// Takes `section` up, with the nodes no section is left at; false if it was not laid.
    pub fn lift(&mut self, section: &Section) -> bool {
        if !self.sections.remove(section) {
            return false;
        }
        self.unbuilt.remove(section);
        self.drop_lone_nodes();
        self.touched();
        true
    }

    /// Forgets the nodes no section is at.
    fn drop_lone_nodes(&mut self) {
        let held: BTreeSet<NodeId> = self
            .sections
            .iter()
            .flat_map(|section| [section.a.node, section.b.node])
            .collect();
        self.nodes.retain(|id, _| held.contains(id));
    }

    /// The tracks as they are saved and sent.
    pub fn to_map(&self) -> TrackMap {
        TrackMap {
            nodes: self.nodes.iter().map(|(id, node)| (*id, *node)).collect(),
            sections: self.sections.iter().copied().collect(),
            unbuilt: self.unbuilt.iter().copied().collect(),
        }
    }

    /// The sections whose bed is yet to be made.
    pub fn unbuilt(&self) -> impl Iterator<Item = &Section> {
        self.unbuilt.iter()
    }

    /// Asks for the bed of `section`, or with `built` says it is made.
    pub fn set_built(&mut self, section: Section, built: bool) {
        if built {
            self.unbuilt.remove(&section);
        } else if self.sections.contains(&section) {
            self.unbuilt.insert(section);
        }
    }

    /// The sections that leave `end`.
    pub fn at_end(&self, end: TrackEnd) -> impl Iterator<Item = &Section> {
        (self.sections.iter()).filter(move |section| section.a == end || section.b == end)
    }

    /// The tracks become those of `map`, as the server loads them or tells a client. A section
    /// whose node is missing is left out.
    pub fn replace(&mut self, map: TrackMap) {
        self.nodes = map.nodes.into_iter().collect();
        self.sections = map
            .sections
            .into_iter()
            .filter(|s| self.nodes.contains_key(&s.a.node) && self.nodes.contains_key(&s.b.node))
            .collect();
        self.unbuilt = map.unbuilt.into_iter().collect();
        let sections = &self.sections;
        self.unbuilt.retain(|section| sections.contains(section));
        self.drop_lone_nodes();
        self.touched();
    }

    /// Whether they changed since the last call.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    fn touched(&mut self) {
        self.changed = true;
        self.version = self.version.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Sheets;

    fn point(at: [f32; 3], along: [f32; 3]) -> TrackPoint {
        TrackPoint {
            at: Vec3::from(at),
            along: Vec3::from(along).normalize(),
        }
    }

    /// Lays a section from `from` to `to`, which the track runs through one after the other.
    fn lay(
        tracks: &mut Tracks,
        from: TrackPoint,
        to: TrackPoint,
        globes: &Globes,
    ) -> Result<Curve, TrackRefusal> {
        let (p, q) = (tracks.end_at(from, globes), tracks.end_at(to, globes));
        tracks.lay(p, q.opposite(), globes)
    }

    #[test]
    fn a_quarter_of_a_circle_is_round_and_measured_along_itself() {
        let radius = 64.0;
        let curve = Curve::between(
            point([radius, 0.0, 0.0], [0.0, 0.0, 1.0]),
            point([0.0, 0.0, radius], [-1.0, 0.0, 0.0]),
        )
        .unwrap();
        let length = curve.length();
        assert!((length - radius * std::f32::consts::FRAC_PI_2).abs() < 0.1);
        let steps = 200;
        let mut last = curve.point(0.0);
        for i in 1..=steps {
            let here = curve.point(length * i as f32 / steps as f32);
            assert!((here.at.length() - radius).abs() < 0.05, "{here:?}");
            // as far from each other along the curve, wherever on it: a train keeps its speed
            let gone = here.at.distance(last.at);
            assert!((gone - length / steps as f32).abs() < 0.02, "{gone}");
            assert!((here.at - last.at).normalize().dot(here.along) > 0.999);
            last = here;
        }
        assert!((curve.limits().0 - radius).abs() < radius * 0.02);
        assert!((curve.limits().1).abs() < 1e-6);
    }

    /// The bug caught: a train thrown aside at a joint, where the track turns at once.
    #[test]
    fn a_track_goes_on_the_same_way_past_a_node() {
        let globes = Globes::default();
        let mut tracks = Tracks::default();
        let path = [
            point([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            point([12.0, 1.0, 60.0], [1.0, 0.02, 2.0]),
            point([60.0, 2.0, 90.0], [1.0, 0.0, 0.0]),
        ];
        let first = lay(&mut tracks, path[0], path[1], &globes).unwrap();
        let second = lay(&mut tracks, path[1], path[2], &globes).unwrap();
        let (end, start) = (first.point(first.length()), second.point(0.0));
        assert!(end.at.distance(start.at) < 1e-3);
        assert!(end.along.dot(start.along) > 0.9999);
        assert_eq!(tracks.nodes().count(), path.len(), "a node shared");
    }

    #[test]
    fn a_section_a_train_could_not_take_is_refused_and_lays_nothing() {
        let globes = Globes::default();
        let from = point([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let tight = MIN_RADIUS / 2.0;
        type Is = fn(&TrackRefusal) -> bool;
        let refused: [(TrackPoint, Is); 5] = [
            (point([tight, 0.0, tight], [1.0, 0.0, 0.0]), |r| {
                matches!(r, TrackRefusal::Radius(_))
            }),
            (
                point([0.0, 50.0 * MAX_GRADE * 2.0, 50.0], [0.0, 0.0, 1.0]),
                |r| matches!(r, TrackRefusal::Grade(_)),
            ),
            (point([0.0, 0.0, MAX_SECTION * 1.5], [0.0, 0.0, 1.0]), |r| {
                matches!(r, TrackRefusal::Length(_))
            }),
            (point([0.0, 0.0, MIN_SECTION / 2.0], [0.0, 0.0, 1.0]), |r| {
                matches!(r, TrackRefusal::Length(_))
            }),
            (point([0.0, 0.0, -50.0], [0.0, 0.0, -1.0]), |r| {
                matches!(r, TrackRefusal::TurnsBack)
            }),
        ];
        for (to, is) in refused {
            let mut tracks = Tracks::default();
            let refusal = lay(&mut tracks, from, to, &globes).unwrap_err();
            assert!(is(&refusal), "{to:?}: {refusal:?}");
            assert!(tracks.is_empty() && !tracks.take_changed());
            assert_eq!(tracks.nodes().count(), 0);
        }
    }

    #[test]
    fn a_section_is_one_whichever_its_order_and_taken_up_with_its_lone_nodes() {
        let globes = Globes::default();
        let mut tracks = Tracks::default();
        let path = [0.0, 40.0, 80.0].map(|z| point([0.0, 0.0, z], [0.0, 0.0, 1.0]));
        lay(&mut tracks, path[0], path[1], &globes).unwrap();
        lay(&mut tracks, path[1], path[2], &globes).unwrap();
        assert!(tracks.take_changed() && !tracks.take_changed());
        // the same stretch, from its other end
        let back = |p: TrackPoint| TrackPoint {
            along: -p.along,
            ..p
        };
        assert_eq!(
            lay(&mut tracks, back(path[1]), back(path[0]), &globes),
            Err(TrackRefusal::AlreadyLaid)
        );
        let first = *tracks.sections().next().unwrap();
        assert!(tracks.lift(&first));
        assert!(!tracks.lift(&first));
        assert!(tracks.take_changed());
        // the node of the other section stays
        assert_eq!((tracks.sections().len(), tracks.nodes().count()), (1, 2));
    }

    /// The bug caught: a line that goes round a world cut, or thrown across the map, where it
    /// passes from a sheet to the next.
    #[test]
    fn a_section_crosses_the_edge_of_a_sheet() {
        let sheets = Sheets::earth();
        let globes = Globes::of(Some(sheets), None);
        let edge = sheets.half() as f32;
        for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let mut tracks = Tracks::default();
            let aside = out.cross(Vec3::Y) * 300.0;
            let [from, to] = [-30.0, 40.0].map(|past| TrackPoint {
                at: out * (edge + past) + aside + Vec3::Y * 70.0,
                along: out,
            });
            let curve = lay(&mut tracks, from, to, &globes).unwrap();
            assert!((curve.length() - 70.0).abs() < 0.1, "{}", curve.length());
            for (_, node) in tracks.nodes() {
                assert_eq!(globes.seam_at(node.at), None, "a node off its sheet");
            }
            // read again from what is saved, every point of it is where a walker would be
            let section = *tracks.sections().next().unwrap();
            let again = tracks.curve(&section, &globes).unwrap();
            for i in 0..=70 {
                let along = i as f32;
                let here = again.point(along).on_sheet(&globes);
                assert_eq!(globes.seam_at(here.at), None);
                let there = from.at + out * along;
                assert!(globes.distance(here.at, globes.point(there)) < 0.1);
            }
        }
    }

    #[test]
    fn tracks_read_back_as_they_were_sent_and_a_broken_section_is_left_out() {
        let globes = Globes::default();
        let mut tracks = Tracks::default();
        lay(
            &mut tracks,
            point([0.5, 64.0, 0.5], [0.0, 0.0, 1.0]),
            point([20.5, 65.0, 70.5], [1.0, 0.0, 3.0]),
            &globes,
        )
        .unwrap();
        let msg = TrackMsg::All(tracks.to_map());
        assert_eq!(TrackMsg::decode(&msg.encode().unwrap()).unwrap(), msg);

        let mut broken = tracks.to_map();
        let section = broken.sections[0];
        let lost = TrackEnd {
            node: NodeId(99),
            ahead: true,
        };
        broken.sections.push(Section::new(section.a, lost));
        let mut read = Tracks::default();
        read.replace(broken);
        assert_eq!(read.to_map(), tracks.to_map());
        assert_eq!(
            read.curve(&section, &globes),
            tracks.curve(&section, &globes)
        );
    }
}
