//! The terrain's ramps: what each point is of one and how far up it's
//! taken, as World Editor has them.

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
