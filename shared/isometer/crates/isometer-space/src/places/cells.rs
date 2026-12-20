use super::{Cover, Rules};
use crate::volume::Volume;
use std::cell::RefCell;
use std::collections::BTreeMap;

pub(super) const HEADROOM: i64 = crate::lift::CLIFF;

pub(super) const DIRECTIONS: [[i64; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cell {
    Air,
    Water,
    Solid,
    Out,
}

pub(super) struct Cells<'a> {
    pub v: &'a Volume,
    pub rules: Rules,
    pub floor: i64,
    pub top: i64,
    roofs: RefCell<BTreeMap<[i64; 2], Option<i64>>>,
    tops: RefCell<BTreeMap<[i64; 2], Option<i64>>>,
    steps: RefCell<BTreeMap<[i64; 3], Vec<([i64; 3], i64)>>>,
    #[cfg(test)]
    pub reuse_steps: bool,
    #[cfg(test)]
    pub step_reads: std::cell::Cell<usize>,
}

impl<'a> Cells<'a> {
    pub fn new(v: &'a Volume, rules: Rules) -> Self {
        Self {
            v,
            rules,
            floor: v.datum,
            top: v.ceiling(),
            roofs: RefCell::default(),
            tops: RefCell::default(),
            steps: RefCell::default(),
            #[cfg(test)]
            reuse_steps: true,
            #[cfg(test)]
            step_reads: std::cell::Cell::new(0),
        }
    }

    pub fn cell(&self, [x, y, z]: [i64; 3]) -> Cell {
        if !self.v.holds(x, z) {
            return Cell::Out;
        }
        if y >= self.top {
            return Cell::Air;
        }
        let m = self.v.material([x, y, z]).unwrap_or(self.v.materials.rock);
        if m == self.v.materials.air {
            Cell::Air
        } else if m == self.v.materials.water {
            Cell::Water
        } else {
            Cell::Solid
        }
    }

    pub fn air(&self, at: [i64; 3]) -> bool {
        self.cell(at) == Cell::Air
    }

    pub fn stance(&self, [x, y, z]: [i64; 3]) -> bool {
        self.air([x, y, z]) && self.cell([x, y - 1, z]) == Cell::Solid
    }

    pub fn headroom(&self, [x, y, z]: [i64; 3]) -> i64 {
        let top = *self
            .tops
            .borrow_mut()
            .entry([x, z])
            .or_insert_with(|| self.v.surface(x, z));
        if top.is_some_and(|top| y > top) {
            return HEADROOM;
        }
        (0..HEADROOM)
            .take_while(|d| self.air([x, y + d, z]))
            .count() as i64
    }

    fn roof(&self, x: i64, z: i64) -> Option<i64> {
        if let Some(r) = self.roofs.borrow().get(&[x, z]) {
            return *r;
        }
        let r = (self.floor..self.top)
            .rev()
            .find(|&y| self.cell([x, y, z]) == Cell::Solid);
        self.roofs.borrow_mut().insert([x, z], r);
        r
    }

    pub fn open(&self, [x, y, z]: [i64; 3]) -> bool {
        match self.rules.cover {
            Cover::Sealed => true,
            Cover::Roofed => self.roof(x, z).is_none_or(|r| r < y),
        }
    }

    pub fn climbable(&self, rise: i64) -> bool {
        rise.unsigned_abs() * u64::from(self.rules.climb.run) <= u64::from(self.rules.climb.rise)
    }

    pub fn steps(&self, a: [i64; 3]) -> Vec<([i64; 3], i64)> {
        #[cfg(test)]
        if !self.reuse_steps {
            return self.read_steps(a);
        }
        if let Some(found) = self.steps.borrow().get(&a) {
            return found.clone();
        }
        let found = self.read_steps(a);
        self.steps.borrow_mut().insert(a, found.clone());
        found
    }

    fn read_steps(&self, a: [i64; 3]) -> Vec<([i64; 3], i64)> {
        #[cfg(test)]
        self.step_reads.set(self.step_reads.get() + 1);
        let room = self.headroom(a);
        DIRECTIONS
            .iter()
            .flat_map(|[dx, dz]| self.step_into(a, room, self, [a[0] + dx, a[2] + dz]))
            .collect()
    }

    pub fn step_into(
        &self,
        a: [i64; 3],
        room: i64,
        far: &Cells<'_>,
        [nx, nz]: [i64; 2],
    ) -> Vec<([i64; 3], i64)> {
        let y = a[1];
        let mut out = Vec::new();
        let mut below = far.cell([nx, y - 1, nz]);
        for ny in y..(y + room).min(far.top + 1) {
            let here = far.cell([nx, ny, nz]);
            if here == Cell::Air && below == Cell::Solid {
                out.push(([nx, ny, nz], ny - y));
            }
            below = here;
        }
        if far.air([nx, y, nz]) {
            let mut ny = y - 1;
            while ny >= far.floor && ny > y - HEADROOM && far.air([nx, ny, nz]) {
                if far.stance([nx, ny, nz]) {
                    out.push(([nx, ny, nz], ny - y));
                    break;
                }
                ny -= 1;
            }
        }
        out
    }

    #[cfg(test)]
    pub fn everywhere(&self) -> Vec<[i64; 3]> {
        let mut out = Vec::new();
        for x in self.v.min[0]..self.v.max[0] {
            for z in self.v.min[1]..self.v.max[1] {
                let mut previous = Cell::Solid;
                for y in self.floor..=self.top {
                    let here = self.cell([x, y, z]);
                    if here != previous && matches!(here, Cell::Air | Cell::Water) {
                        out.push([x, y, z]);
                    }
                    previous = here;
                }
            }
        }
        out
    }

    pub fn columns(&self, columns: impl IntoIterator<Item = [i64; 2]>) -> Vec<[i64; 3]> {
        let mut out = Vec::new();
        for [x, z] in columns {
            if self.v.holds(x, z) {
                out.extend((self.floor..=self.top).map(|y| [x, y, z]));
            }
        }
        out
    }
}
