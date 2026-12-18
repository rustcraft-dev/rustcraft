//! The incidents of a request: a body stuck, or dead, kept in `incidents/NN-<type>/` of its
//! request with what led there. `incident.json` tells the goal, its plan, the needs, the body,
//! its target and the last way refused, from what the body noted before (`Witness`);
//! `cells.ron` the blocks around the body, for the reader (`just claude-run`) to draw them in
//! slices. The picture of the client (`shot.jpg`) is the client's to write.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use bevy::math::IVec3;
use serde_json::{json, Map, Value};
use shared::world::ChunkMap;

use super::{Note, Src};

/// How far around the body `cells.ron` goes, in cells.
pub const REACH: i32 = 12;
/// The most incidents a request keeps.
pub const MOST: u32 = 8;

/// What a body noted last that an incident tells: its goal and plan, its step, its needs, its
/// target, the last way refused.
#[derive(Debug, Clone, Default)]
pub struct Witness {
    goal: Option<String>,
    plan: Vec<Value>,
    stage: Option<String>,
    needs: Map<String, Value>,
    target: Option<Value>,
    refused: Option<Value>,
}

impl Witness {
    /// Reads the note `note` of the body.
    pub fn read(&mut self, note: &Note) {
        let (src, ev, fields) = note;
        match (src, *ev) {
            (Src::Brain, "goal_started" | "replanned") => {
                self.goal = fields["goal"].as_str().map(str::to_string);
                self.plan = fields["plan"].as_array().cloned().unwrap_or_default();
            }
            (Src::Brain, "step_started") => {
                self.stage = fields["step"].as_str().map(str::to_string);
            }
            (Src::Brain, "need_raised") => {
                if let Some(need) = fields["need"].as_str() {
                    self.needs.insert(need.to_string(), fields.clone());
                }
            }
            (Src::Brain, "need_released") => {
                if let Some(need) = fields["need"].as_str() {
                    self.needs.remove(need);
                }
            }
            (Src::Brain, "target_chosen") => self.target = Some(fields["at"].clone()),
            (Src::Legs, "path_refused") => self.refused = Some(fields.clone()),
            (Src::Legs, "path_found") => self.refused = None,
            _ => {}
        }
    }

    /// The type of the incident the note `note` of the body is, if it is one.
    pub fn incident_of(note: &Note) -> Option<&'static str> {
        match note {
            (Src::Body, "stuck", _) => Some("stuck"),
            (Src::Body, "died", _) => Some("died"),
            _ => None,
        }
    }

    /// The target the body went to, if it noted one.
    pub fn target(&self) -> Option<IVec3> {
        let at = self.target.as_ref()?.as_array()?;
        let at: Vec<i32> = at
            .iter()
            .filter_map(|v| v.as_i64())
            .map(|v| v as i32)
            .collect();
        (at.len() == 3).then(|| IVec3::new(at[0], at[1], at[2]))
    }

    /// What `incident.json` tells of the incident `kind` of the request `req`, at `t_ms`: what
    /// the note `note` said, the body's state `body`.
    pub fn incident(
        &self,
        kind: &str,
        req: Option<u32>,
        t_ms: u64,
        note: &Value,
        body: Value,
    ) -> Value {
        let rule = self.refused.as_ref().map(|refused| refused["rule"].clone());
        let reason = match kind {
            "died" => note["line"].clone(),
            _ => note["rule"]
                .as_str()
                .or(rule.as_ref().and_then(Value::as_str))
                .map(|rule| json!(rule.replace('_', " ")))
                .unwrap_or(Value::Null),
        };
        let summary = match kind {
            "died" => format!("the body died: {}", note["line"].as_str().unwrap_or("?")),
            _ => format!(
                "the body stayed {} s at {} toward {}, stuck there {} times",
                note["seconds"], note["at"], note["goal"], note["times"]
            ),
        };
        json!({
            "type": kind,
            "req": req,
            "t_ms": t_ms,
            "goal": self.goal,
            "stage": self.stage.clone().or_else(|| note["task"].as_str().map(str::to_string)),
            "reason": reason,
            "summary": summary,
            "plan": self.plan,
            "needs": self.needs,
            "body": body,
            "target": self.target,
            "refused_path": self.refused.as_ref().map(|refused| json!({
                "rule": refused["rule"],
                "at": refused["at"],
                "goal": refused["goal"],
            })),
            "note": note,
        })
    }
}

/// `cells.ron`: the blocks within `REACH` of `feet` in `chunks`, with the body and its target.
/// The cells go x first, then z, then y, each the index of its block in the palette.
pub fn cells_ron(chunks: &ChunkMap, feet: IVec3, target: Option<IVec3>) -> String {
    let origin = feet - IVec3::splat(REACH);
    let side = 2 * REACH + 1;
    let mut palette: Vec<String> = vec!["air".to_string()];
    let mut index: BTreeMap<String, usize> = BTreeMap::from([("air".to_string(), 0)]);
    let mut cells = Vec::with_capacity((side * side * side) as usize);
    for y in 0..side {
        for z in 0..side {
            for x in 0..side {
                let at = origin + IVec3::new(x, y, z);
                let name = chunks
                    .get_block(at)
                    .and_then(|block| block.id.name().map(|name| name.to_string()))
                    .unwrap_or_else(|| "air".to_string());
                let next = palette.len();
                let i = *index.entry(name.clone()).or_insert_with(|| {
                    palette.push(name);
                    next
                });
                cells.push(i);
            }
        }
    }
    let triple = |at: IVec3| format!("({}, {}, {})", at.x, at.y, at.z);
    let mut out =
        format!("// the blocks within {REACH} cells of the body, x first, then z, then y\n(\n");
    let _ = writeln!(out, "    origin: {},", triple(origin));
    let _ = writeln!(out, "    size: ({side}, {side}, {side}),");
    let names: Vec<String> = palette.iter().map(|name| format!("{name:?}")).collect();
    let _ = writeln!(out, "    palette: [{}],", names.join(", "));
    let _ = writeln!(out, "    body: Some({}),", triple(feet));
    match target {
        Some(target) => {
            let _ = writeln!(out, "    target: Some({}),", triple(target));
        }
        None => out.push_str("    target: None,\n"),
    }
    out.push_str("    cells: [\n");
    for row in cells.chunks(side as usize) {
        let row: Vec<String> = row.iter().map(usize::to_string).collect();
        let _ = writeln!(out, "        {},", row.join(", "));
    }
    out.push_str("    ],\n)\n");
    out
}
