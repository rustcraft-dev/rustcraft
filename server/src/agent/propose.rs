//! Proposals (`propose`): an edit Claude does not make yet, but shows the player as a hologram,
//! in one to three variants side by side, a renovation in red and green (what goes, what comes),
//! for the player to accept one (Enter, or the key of its number) or refuse them (Escape). The
//! variant accepted is built as one edit of the player: one step of its undo. Claude hears of the
//! choice as the answer of its call, or, if the player takes longer than the call can wait, as a
//! line of its conversation.

use std::time::{Duration, Instant};

use bevy::math::{IVec3, Vec3};
use serde::Deserialize;
use serde_json::{json, Value};
use shared::claude::{
    CellChange, Proposal, ProposalVariant, ProposedCell, ThreadId, PROPOSAL_CELLS,
    PROPOSAL_VARIANTS,
};
use shared::world::ChunkMap;

use super::api::ok;
use super::http::Reply;
use super::shapes::ShapeOrder;
use crate::world_edit::CellEdit;

/// How long a call of `propose` waits for the player's choice: less than the bridge waits for an
/// answer (`http::ANSWER_TIMEOUT`). Past it, the call answers that the proposal is still shown,
/// and the choice comes later as a line.
pub const PROPOSAL_WAIT: Duration = Duration::from_secs(240);
/// The blocks between two variants drawn side by side.
const GAP: i32 = 3;
/// The line that tells a thread the player's choice, once its call no longer waits.
pub const CHOICE_NEWS: &str = "[Joueur] ";

/// A variant as `propose` takes it: what `build` takes, and a label.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantOrder {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub palette: Vec<String>,
    #[serde(default)]
    pub cells: Vec<i32>,
    #[serde(default)]
    pub shapes: Vec<ShapeOrder>,
}

/// A proposal shown, waiting for the player.
pub struct Pending {
    pub id: u32,
    /// The thread that proposed it.
    pub thread: Option<ThreadId>,
    pub about: String,
    /// The variants: their labels and edits.
    pub variants: Vec<(String, CellEdit)>,
    /// The call that waits for the choice, while it still does.
    pub reply: Option<(Reply, Instant)>,
}

/// What the player chose.
pub struct Decision {
    pub id: u32,
    pub thread: Option<ThreadId>,
    pub about: String,
    /// The call still waiting for it, if any.
    pub reply: Option<Reply>,
    /// The variant accepted, its label and edit; none when refused.
    pub accepted: Option<(String, CellEdit)>,
}

impl Decision {
    /// The line that tells it to the thread, when its call no longer waits.
    pub fn line(&self) -> String {
        match &self.accepted {
            Some((label, _)) => format!(
                "{CHOICE_NEWS}the player accepted \"{label}\" of your proposal {} ({}): it is \
                 being built, one step of undo]",
                self.id, self.about
            ),
            None => format!(
                "{CHOICE_NEWS}the player refused your proposal {} ({}): nothing was built]",
                self.id, self.about
            ),
        }
    }
}

/// The proposals of the bridge: one shown at a time.
#[derive(Default)]
pub struct Proposals {
    next: u32,
    pending: Option<Pending>,
}

impl Proposals {
    /// Shows a new proposal of `thread`, in place of the one shown (answered as replaced): the
    /// news for the game.
    pub fn propose(
        &mut self,
        chunks: &ChunkMap,
        thread: Option<ThreadId>,
        about: String,
        variants: Vec<(String, CellEdit)>,
        across: Vec3,
        reply: Reply,
    ) -> Proposal {
        if let Some(Pending {
            reply: Some((old, _)),
            id,
            ..
        }) = self.pending.take()
        {
            old.send(ok(json!({
                "proposal": id,
                "state": "replaced by another proposal before the player chose",
            })));
        }
        self.next += 1;
        let id = self.next;
        let news = proposal_of(chunks, id, &about, &variants, across);
        self.pending = Some(Pending {
            id,
            thread,
            about,
            variants,
            reply: Some((reply, Instant::now())),
        });
        news
    }

    /// The player's choice of the proposal `id`: the variant `variant`, or none. Nothing when it
    /// is not the one shown, or the variant does not exist.
    pub fn choose(&mut self, id: u32, variant: Option<u8>) -> Option<Decision> {
        let pending = self.pending.as_ref()?;
        if pending.id != id || variant.is_some_and(|v| usize::from(v) >= pending.variants.len()) {
            return None;
        }
        let mut pending = self.pending.take()?;
        let accepted = variant.map(|v| pending.variants.swap_remove(usize::from(v)));
        Some(Decision {
            id,
            thread: pending.thread,
            about: pending.about,
            reply: pending.reply.map(|(reply, _)| reply),
            accepted,
        })
    }

    /// The calls that waited `PROPOSAL_WAIT` for the choice, answered: the proposal stays
    /// shown, and the choice will come as a line.
    pub fn expire(&mut self, now: Instant) {
        let Some(pending) = &mut self.pending else {
            return;
        };
        if pending
            .reply
            .as_ref()
            .is_some_and(|(_, since)| now.duration_since(*since) >= PROPOSAL_WAIT)
        {
            if let Some((reply, _)) = pending.reply.take() {
                reply.send(waiting(pending.id));
            }
        }
    }

    /// Drops the proposal shown, as the bridge closes: whether there was one.
    pub fn clear(&mut self) -> bool {
        match self.pending.take() {
            Some(Pending { reply, id, .. }) => {
                if let Some((reply, _)) = reply {
                    reply.send(ok(json!({ "proposal": id, "state": "the bridge closed" })));
                }
                true
            }
            None => false,
        }
    }

    /// The id of the proposal shown.
    pub fn shown(&self) -> Option<u32> {
        self.pending.as_ref().map(|pending| pending.id)
    }
}

/// The tool `propose`, its variants drawn with `shape`, the shape of `build`.
pub fn tool(shape: Value) -> Value {
    json!({
        "name": "propose",
        "description": format!("Shows the player an edit before making it: a hologram of 1 to \
            {PROPOSAL_VARIANTS} `variants` side by side, each `shapes`, `palette` and `cells` \
            as `build` takes them and a short `label` (\"stone\", \"timber\"). A renovation \
            shows what goes in red and what comes in green. The player accepts one (its number \
            or Enter) or refuses (Escape); the one accepted is built as one edit, which `undo` \
            takes back. The call answers with their choice (`accepted`, or `refused`); if they \
            take long it answers that the proposal is still shown, and their choice comes later \
            as a line `[Joueur] ...`. Use it for a choice of style, or before a large or \
            destructive change; not for each small edit. A new proposal replaces the one shown."),
        "inputSchema": {
            "type": "object",
            "properties": {
                "about": { "type": "string", "description": "What it is, in a few words." },
                "variants": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": PROPOSAL_VARIANTS,
                    "items": {
                        "type": "object",
                        "properties": {
                            "label": { "type": "string" },
                            "shapes": { "type": "array", "items": shape },
                            "palette": { "type": "array", "items": { "type": "string" } },
                            "cells": { "type": "array", "items": { "type": "integer" } },
                        },
                        "additionalProperties": false,
                    },
                },
            },
            "required": ["variants"],
            "additionalProperties": false,
        },
    })
}

/// The answer of a call that waited long enough.
fn waiting(id: u32) -> Value {
    ok(json!({
        "proposal": id,
        "state": "still shown: the player has not chosen yet. Do not propose it again: their \
                  choice comes to you as a line `[Joueur] ...`",
    }))
}

/// The proposal as the game draws it: each variant the cells it changes beside what the world
/// holds (a cell it leaves as it is is not drawn), the first at its place, the others beside it
/// along `across` (the side of the player's view), a gap between them.
pub fn proposal_of(
    chunks: &ChunkMap,
    id: u32,
    about: &str,
    variants: &[(String, CellEdit)],
    across: Vec3,
) -> Proposal {
    // the side along which the variants stand: the horizontal axis nearest `across`
    let side = if across.x.abs() >= across.z.abs() {
        IVec3::new(across.x.signum() as i32, 0, 0)
    } else {
        IVec3::new(0, 0, across.z.signum() as i32)
    };
    let side = if side == IVec3::ZERO { IVec3::X } else { side };
    let mut offset = IVec3::ZERO;
    let mut drawn = Vec::new();
    for (label, edit) in variants.iter().take(PROPOSAL_VARIANTS) {
        let mut cells: Vec<ProposedCell> = edit
            .cells()
            .filter_map(|(at, block)| {
                let here = chunks.get_block(at).map(|held| held.id);
                let block = block.map(|block| block.id);
                let change = match (here, block) {
                    (None, None) => return None,
                    (Some(here), Some(block)) if here == block => return None,
                    (None, Some(_)) => CellChange::Added,
                    (Some(_), None) => CellChange::Removed,
                    (Some(_), Some(_)) => CellChange::Replaced,
                };
                Some(ProposedCell {
                    at: at.to_array(),
                    block,
                    change,
                })
            })
            .collect();
        cells.sort_by_key(|cell| (cell.at[1], cell.at[0], cell.at[2]));
        cells.truncate(PROPOSAL_CELLS);
        drawn.push(ProposalVariant {
            label: label.clone(),
            offset: offset.to_array(),
            cells,
        });
        // the next one beyond this one's box, along the side
        if let Some(area) = edit.area() {
            let size = area.max - area.min + IVec3::ONE;
            let width = (size * side.abs()).max_element();
            offset += side * (width + GAP);
        }
    }
    Proposal {
        id,
        about: about.to_string(),
        variants: drawn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::{BlockData, BlockDirection, BlockId};

    fn floor() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-16, -16, -16), IVec3::new(31, 15, 15));
        chunks.fill_box(
            IVec3::new(-16, -4, -16),
            IVec3::new(31, 0, 15),
            BlockId::Stone,
        );
        chunks
    }

    fn edit(cells: &[(IVec3, Option<BlockId>)]) -> CellEdit {
        let mut edit = CellEdit::default();
        for (at, block) in cells {
            edit.put(
                *at,
                block.map(|id| BlockData::new(id, BlockDirection::Front)),
            );
        }
        edit
    }

    /// The bug caught: a renovation drawn as a whole new building, with no way to tell what
    /// goes from what comes, or the cells it leaves as they are drawn over the world. Each cell
    /// is told added, removed or replaced beside what the world holds, and those it leaves as
    /// they are are not drawn.
    #[test]
    fn a_variant_tells_what_it_adds_removes_and_replaces_and_leaves_the_rest_out() {
        let chunks = floor();
        let other = BlockId::all()
            .find(|block| *block != BlockId::Stone && block.name().is_some())
            .expect("another block");
        let variant = edit(&[
            (IVec3::new(0, 1, 0), Some(other)),          // on the air: added
            (IVec3::new(1, 0, 0), None),                 // the stone taken: removed
            (IVec3::new(2, 0, 0), Some(other)),          // the stone changed: replaced
            (IVec3::new(3, 0, 0), Some(BlockId::Stone)), // as it is
            (IVec3::new(4, 2, 0), None),                 // air to air
        ]);
        let proposal = proposal_of(&chunks, 1, "x", &[("a".into(), variant)], Vec3::X);
        let cells = &proposal.variants[0].cells;
        let change = |at: [i32; 3]| cells.iter().find(|cell| cell.at == at).map(|c| c.change);
        assert_eq!(change([0, 1, 0]), Some(CellChange::Added));
        assert_eq!(change([1, 0, 0]), Some(CellChange::Removed));
        assert_eq!(change([2, 0, 0]), Some(CellChange::Replaced));
        assert_eq!(change([3, 0, 0]), None);
        assert_eq!(change([4, 2, 0]), None);
    }

    /// The bug caught: variants drawn over one another, so that the player saw one blur. Each
    /// variant stands beside the last one, beyond its box, along the side of the view.
    #[test]
    fn the_variants_stand_side_by_side_without_overlapping() {
        let chunks = floor();
        let wall = |len: i32| {
            let cells: Vec<_> = (0..len)
                .map(|x| (IVec3::new(x, 1, 0), Some(BlockId::Stone)))
                .collect();
            edit(&cells)
        };
        let variants: Vec<(String, CellEdit)> =
            (0..3).map(|i| (format!("{i}"), wall(4 + i * 3))).collect();
        let proposal = proposal_of(&chunks, 1, "walls", &variants, Vec3::new(1.0, 0.0, 0.2));
        let boxes: Vec<(i32, i32)> = proposal
            .variants
            .iter()
            .map(|variant| {
                let xs = variant
                    .cells
                    .iter()
                    .map(|cell| cell.at[0] + variant.offset[0]);
                (xs.clone().min().unwrap(), xs.max().unwrap())
            })
            .collect();
        for pair in boxes.windows(2) {
            assert!(pair[0].1 < pair[1].0, "overlapping: {boxes:?}");
        }
        assert_eq!(
            proposal.variants[0].offset,
            [0, 0, 0],
            "the first at its place"
        );
    }

    /// The bug caught: a choice of another proposal, or of a variant that does not exist,
    /// built something. Only the proposal shown is chosen, once, and the variant chosen is the
    /// one built.
    #[test]
    fn only_the_proposal_shown_is_chosen_and_only_once() {
        let chunks = floor();
        let mut proposals = Proposals::default();
        let variants = vec![
            (
                "a".to_string(),
                edit(&[(IVec3::new(0, 1, 0), Some(BlockId::Stone))]),
            ),
            (
                "b".to_string(),
                edit(&[(IVec3::new(0, 2, 0), Some(BlockId::Stone))]),
            ),
        ];
        let (reply, answer) = Reply::new();
        let news = proposals.propose(&chunks, Some(0), "two".into(), variants, Vec3::X, reply);
        assert!(
            proposals.choose(news.id + 1, Some(0)).is_none(),
            "another id"
        );
        assert!(
            proposals.choose(news.id, Some(5)).is_none(),
            "no such variant"
        );
        let decision = proposals.choose(news.id, Some(1)).expect("the one shown");
        let (label, edit) = decision.accepted.expect("accepted");
        assert_eq!(label, "b");
        assert!(edit.at(IVec3::new(0, 2, 0)).is_some());
        assert!(decision.reply.is_some(), "the call still waits");
        assert!(proposals.choose(news.id, Some(0)).is_none(), "chosen once");
        drop(answer);
    }

    /// A call does not wait for good: past `PROPOSAL_WAIT` it is answered, the proposal still
    /// shown, and the choice then comes without a call to answer.
    #[test]
    fn a_call_waits_for_the_choice_no_longer_than_it_may() {
        let chunks = floor();
        let mut proposals = Proposals::default();
        let (reply, answer) = Reply::new();
        let variants = vec![(
            "a".to_string(),
            edit(&[(IVec3::new(0, 1, 0), Some(BlockId::Stone))]),
        )];
        let news = proposals.propose(&chunks, None, "one".into(), variants, Vec3::Z, reply);
        proposals.expire(Instant::now());
        assert!(answer.try_recv().is_err(), "answered too soon");
        proposals.expire(Instant::now() + PROPOSAL_WAIT);
        let told = answer.try_recv().expect("answered");
        assert_eq!(told["proposal"], news.id);
        assert_eq!(proposals.shown(), Some(news.id), "still shown");
        let decision = proposals.choose(news.id, None).expect("refused");
        assert!(decision.reply.is_none() && decision.accepted.is_none());
        assert!(decision.line().starts_with(CHOICE_NEWS));
    }
}
