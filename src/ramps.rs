//! The terrain's ramps: what each point is of one, how far up it's taken
//! and how each cell is drawn, as World Editor and the game have them.

use crate::Terrain;

/// What each point is of a ramp, as World Editor tells it (worldedit.exe
/// 0x5815E0, 0x581420, 0x5817F0).
pub struct Ramps<'a> {
    t: &'a Terrain,
    w: i64,
    h: i64,
}

/// A point of a ramp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ramp {
    /// Not one's, its top or its bottom: the ground as it is.
    None,
    Top,
    Bottom,
    /// The middle of a straight side, half a layer up.
    Middle,
    /// The middle where two ramps meet.
    Corner,
}

impl Ramp {
    /// What it counts for when a terrain cell's walked as a ramp: two.
    pub fn middle(self) -> u32 {
        match self {
            Ramp::Middle => 1,
            Ramp::Corner => 2,
            _ => 0,
        }
    }
}

/// How a cell (its bottom left point's `x`, `y`) is drawn, as the game does
/// (Game.dll 1.26a 0x6F768AE0, 0x6F754FC0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    /// No ramp's: its ground, or a cliff where its corners' layers differ.
    None,
    /// A ramp's ground, its corners up by [`Ramps::raise`].
    Ground,
    /// At a ramp's side, but no model has its shape: its ground is drawn.
    Loose,
    /// At a ramp's side: the model of these letters (`CliffTrans<letters>0`;
    /// top left, top right, bottom right, bottom left), over two cells, this
    /// one and the one `other` from it.
    Model { letters: [u8; 4], other: (i64, i64) },
    /// Under the model of the cell beside it.
    Under,
}

/// The game's table (0x6F981450): the letters of the cell a model is put
/// for, those of the other it covers, and where that one is from the first (the
/// model stands at the lower left of the two).
#[rustfmt::skip]
const SIDES: [(&[u8; 4], &[u8; 4], (i64, i64)); 16] = [
    (b"HRAA", b"RLAA", (1, 0)), (b"RHAA", b"LRAA", (-1, 0)), (b"AARH", b"AALR", (1, 0)), (b"AAHR", b"AARL", (-1, 0)),
    (b"AHRA", b"ARLA", (0, -1)), (b"ARHA", b"ALRA", (0, 1)), (b"HAAR", b"RAAL", (0, -1)), (b"RAAH", b"LAAR", (0, 1)),
    (b"HRAB", b"RLAA", (1, 0)), (b"RHBA", b"LRAA", (-1, 0)), (b"BARH", b"AALR", (1, 0)), (b"ABHR", b"AARL", (-1, 0)),
    (b"BHRA", b"ARLA", (0, -1)), (b"ARHB", b"ALRA", (0, 1)), (b"HBAR", b"RAAL", (0, -1)), (b"RABH", b"LAAR", (0, 1)),
];

impl Ramps<'_> {
    pub fn new(t: &Terrain) -> Ramps<'_> {
        Ramps { t, w: t.width as i64, h: t.height as i64 }
    }

    /// The point's layer and whether it's a ramp's; none off the map.
    fn point(&self, x: i64, y: i64) -> Option<(i32, bool)> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let p = &self.t.points[(y * self.w + x) as usize];
        Some((p.layer_height() as i32, p.ramp(self.t.flags_version())))
    }

    /// What the point is of a ramp.
    pub fn at(&self, x: usize, y: usize) -> Ramp {
        let (x, y) = (x as i64, y as i64);
        let Some((layer, true)) = self.point(x, y) else { return Ramp::None };
        let around = |dx: i64, dy: i64| self.point(x + dx, y + dy);
        let nine = || (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (dx, dy)));
        // The ramps' points of the cells it's a corner of.
        let of_ramps = || nine().filter_map(|(dx, dy)| around(dx, dy)).filter(|p| p.1).map(|p| p.0);
        let (low, high) = (of_ramps().min().unwrap_or(layer), of_ramps().max().unwrap_or(layer));
        if low != high && layer == high {
            return Ramp::Top;
        }
        let every = || nine().filter_map(|(dx, dy)| around(dx, dy)).map(|p| p.0);
        let spread = every().max().unwrap_or(layer) - every().min().unwrap_or(layer);
        let all = nine().all(|(dx, dy)| around(dx, dy).is_some_and(|p| p.1));
        if (all && spread == 0) || high - low > 1 {
            return Ramp::None;
        }
        // A ramp goes up across the point: its ends' layers differ.
        let rises = |a: (i64, i64), b: (i64, i64)| matches!((around(a.0, a.1), around(b.0, b.1)), (Some((m, true)), Some((n, true))) if m != n);
        match (rises((-1, 0), (1, 0)), rises((0, -1), (0, 1))) {
            (false, false) if all => Ramp::Corner,
            (false, false) => Ramp::Bottom,
            (true, true) if spread < 2 => Ramp::Corner,
            (true, false) | (false, true) if spread < 2 => Ramp::Middle,
            _ => Ramp::None,
        }
    }

    /// The point's letter in a ramp's model (0x6F74BAE0): `H` a ramp's top,
    /// `L` its bottom, `R` its middle, `S` where two meet, `!` a ramp's by
    /// its flag alone; no ramp's: `B` level with the top of one beside it,
    /// else `A`.
    pub fn letter(&self, x: usize, y: usize) -> u8 {
        let (px, py) = (x as i64, y as i64);
        let Some((layer, ramp)) = self.point(px, py) else { return b'A' };
        let layers = || (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (dx, dy))).filter_map(|(dx, dy)| self.point(px + dx, py + dy)).filter(|p| p.1).map(|p| p.0);
        let top = matches!((layers().min(), layers().max()), (Some(low), Some(high)) if low != high && layer == high);
        if !ramp {
            return if top { b'B' } else { b'A' };
        }
        match self.at(x, y) {
            Ramp::Top => b'H',
            Ramp::Bottom => b'L',
            Ramp::Middle => b'R',
            Ramp::Corner => b'S',
            Ramp::None => b'!',
        }
    }

    /// How the cell whose bottom left point is `x`, `y` is drawn.
    pub fn cell(&self, x: usize, y: usize) -> Cell {
        let corners = [(x, y + 1), (x + 1, y + 1), (x + 1, y), (x, y)];
        // Only a ramp's points are its middles: most cells have none.
        if !corners.iter().any(|&(i, j)| self.point(i as i64, j as i64).is_some_and(|p| p.1)) {
            return Cell::None;
        }
        let letters = corners.map(|(i, j)| self.letter(i, j));
        match letters.iter().map(|l| match l { b'R' => 1, b'S' => 2, _ => 0 }).sum::<u32>() {
            0 => Cell::None,
            1 => {
                if let Some(&(_, _, other)) = SIDES.iter().find(|s| *s.0 == letters) {
                    Cell::Model { letters: letters.map(|l| if l == b'R' { b'L' } else { l }), other }
                } else if SIDES.iter().any(|s| *s.1 == letters) {
                    Cell::Under
                } else {
                    Cell::Loose
                }
            }
            _ => Cell::Ground,
        }
    }

    /// Is the cell at a ramp's side with no model for it, or under one that
    /// isn't there (a hole in the game too)? World Editor's ramp brush lays
    /// no such one (0x6F750F50).
    pub fn broken(&self, x: usize, y: usize) -> bool {
        match self.cell(x, y) {
            Cell::Loose => true,
            Cell::Under => ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let (i, j) = (x as i64 + dx, y as i64 + dy);
                i >= 0 && j >= 0 && i + 1 < self.w && j + 1 < self.h
                    && matches!(self.cell(i as usize, j as usize), Cell::Model { other, .. } if other == (-dx, -dy))
            }),
            _ => false,
        }
    }

    /// The cliff texture (an index into the terrain's; none: its highest
    /// point has none) of a cell at a ramp's side: the highest point's of
    /// it and the ramp cells beside it (0x6F750DB0).
    pub fn cliff_texture(&self, x: usize, y: usize) -> Option<u8> {
        let mut best: Option<(i32, u8)> = None;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (i, j) = (x as i64 + dx, y as i64 + dy);
            if i < 0 || j < 0 || i + 1 >= self.w || j + 1 >= self.h || self.cell(i as usize, j as usize) == Cell::None {
                continue;
            }
            for (a, b) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                let p = &self.t.points[(b * self.w + a) as usize];
                let layer = p.layer_height() as i32;
                if best.is_none_or(|(l, _)| layer > l) {
                    best = Some((layer, p.cliff_texture()));
                }
            }
        }
        best.map(|b| b.1).filter(|c| *c != 15)
    }

    /// How far a ramp takes a point up, in the game's units.
    pub fn raise(&self, x: usize, y: usize) -> f32 {
        match self.at(x, y) {
            Ramp::Middle => 64.0,
            Ramp::Corner => self.corner(x, y),
            _ => 0.0,
        }
    }

    /// [`Ramps::raise`] where two ramps meet: by its four corners, with
    /// one at the bottom three quarters, with one at the top a quarter,
    /// half between four middles; else none.
    fn corner(&self, x: usize, y: usize) -> f32 {
        let (px, py) = (x as i64, y as i64);
        let of = |dx: i64, dy: i64| {
            self.point(px + dx, py + dy).map(|_| self.at((px + dx) as usize, (py + dy) as usize))
        };
        const CORNERS: [(i64, i64); 4] = [(-1, -1), (1, -1), (-1, 1), (1, 1)];
        if (-1..=1).any(|dy| (-1..=1).any(|dx| of(dx, dy).is_none())) {
            return 0.0;
        }
        let count = |r: Ramp| CORNERS.iter().filter(|c| of(c.0, c.1) == Some(r)).count();
        // The one of its corners alone: between two middles, against `far`.
        let alone = |one: Ramp, far: Ramp| {
            CORNERS.iter().any(|&(dx, dy)| {
                of(dx, dy) == Some(one) && of(dx, 0) == Some(Ramp::Middle) && of(0, dy) == Some(Ramp::Middle) && of(-dx, 0) == Some(far) && of(0, -dy) == Some(far)
            })
        };
        match (count(Ramp::Bottom), count(Ramp::Top)) {
            (1, 3) if alone(Ramp::Bottom, Ramp::Top) => 96.0,
            (3, 1) if alone(Ramp::Top, Ramp::Bottom) => 32.0,
            (2, 2) if [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().all(|&(dx, dy)| of(dx, dy) == Some(Ramp::Middle)) => 64.0,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
#[path = "ramps.test.rs"]
mod tests;
