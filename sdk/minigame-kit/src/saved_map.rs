//! The saved maps of a pack (`maps/*.ron`, `docs/MODS.md`, "Saved maps") a game builds in its own
//! code: its common crate lays the blocks of a [`Map`], its tests write the file and check that
//! it is still that map.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A saved map as it is built: its size, its palette (the blocks' names, 1 the first), each cell
/// by `x`, then `z`, then `y`, and its marks.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub size: [i32; 3],
    pub palette: Vec<&'static str>,
    pub cells: Vec<u16>,
    pub marks: BTreeMap<String, [i32; 3]>,
}

impl Map {
    /// A map of `size`, all air.
    pub fn new(size: [i32; 3]) -> Self {
        Map {
            size,
            palette: Vec::new(),
            cells: vec![0; (size[0] * size[1] * size[2]) as usize],
            marks: BTreeMap::new(),
        }
    }

    /// The index in `cells` of the cell `at`, if it is in the box.
    pub fn index(&self, [x, y, z]: [i32; 3]) -> Option<usize> {
        let [sx, sy, sz] = self.size;
        ((0..sx).contains(&x) && (0..sy).contains(&y) && (0..sz).contains(&z))
            .then(|| (x + sx * (z + sz * y)) as usize)
    }

    /// Puts `block` in the cell `at` (none is air); a cell out of the box is left out.
    pub fn set(&mut self, at: [i32; 3], block: Option<&'static str>) {
        let Some(index) = self.index(at) else {
            return;
        };
        self.cells[index] = match block {
            None => 0,
            Some(name) => match self.palette.iter().position(|&known| known == name) {
                Some(i) => i as u16 + 1,
                None => {
                    self.palette.push(name);
                    self.palette.len() as u16
                }
            },
        };
    }

    /// Puts `block` in every cell from `a` to `b`, both included.
    pub fn fill(&mut self, a: [i32; 3], b: [i32; 3], block: &'static str) {
        for x in a[0].min(b[0])..=a[0].max(b[0]) {
            for y in a[1].min(b[1])..=a[1].max(b[1]) {
                for z in a[2].min(b[2])..=a[2].max(b[2]) {
                    self.set([x, y, z], Some(block));
                }
            }
        }
    }

    /// The block of the cell `at`; none for air or a cell out of the box.
    pub fn get(&self, at: [i32; 3]) -> Option<&'static str> {
        let cell = self.cells[self.index(at)?];
        (cell > 0).then(|| self.palette[cell as usize - 1])
    }

    /// Puts the mark `name` in the cell `at`.
    pub fn mark(&mut self, name: &str, at: [i32; 3]) {
        self.marks.insert(name.to_string(), at);
    }

    /// The mark `name`. Panics without it.
    pub fn at(&self, name: &str) -> [i32; 3] {
        self.marks[name]
    }

    /// The map as the server reads it (`crates/server/src/world/saved_map.rs`), under the comment
    /// `header`: whole lines, which say what writes the file.
    pub fn to_ron(&self, header: &str) -> String {
        let mut out = String::from(header);
        out.push_str("(\n    version: 1,\n");
        let [x, y, z] = self.size;
        let _ = writeln!(out, "    size: ({x}, {y}, {z}),");
        out.push_str("    palette: [\n");
        for name in &self.palette {
            let _ = writeln!(out, "        (block: \"{name}\"),");
        }
        out.push_str("    ],\n    marks: {\n");
        for (name, [x, y, z]) in &self.marks {
            let _ = writeln!(out, "        \"{name}\": ({x}, {y}, {z}),");
        }
        out.push_str("    },\n    cells: [\n");
        let mut runs: Vec<(u32, u16)> = Vec::new();
        for &cell in &self.cells {
            match runs.last_mut() {
                Some((count, last)) if *last == cell => *count += 1,
                _ => runs.push((1, cell)),
            }
        }
        for line in runs.chunks(12) {
            let parts: Vec<String> = line.iter().map(|(n, c)| format!("({n}, {c})")).collect();
            let _ = writeln!(out, "        {},", parts.join(", "));
        }
        out.push_str("    ],\n)\n");
        out
    }

    /// The map cut to its first `length` columns along x and to the height its blocks and marks
    /// reach, with three cells of room over them.
    pub fn cut(&self, length: i32) -> Map {
        let [_, sy, sz] = self.size;
        let mut top = self.marks.values().map(|at| at[1]).max().unwrap_or(0);
        for y in 0..sy {
            for x in 0..length {
                for z in 0..sz {
                    if self.get([x, y, z]).is_some() {
                        top = top.max(y);
                    }
                }
            }
        }
        let mut cut = Map::new([length, (top + 4).min(sy), sz]);
        for y in 0..cut.size[1] {
            for z in 0..sz {
                for x in 0..length {
                    cut.set([x, y, z], self.get([x, y, z]));
                }
            }
        }
        cut.marks = self.marks.clone();
        cut
    }
}
