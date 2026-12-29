//! The points of a terrain on their own, for a map kept as text: its
//! header is the text ([`crate::text`], `war3map.w3e.bni`), its points a
//! file beside it (`war3map.w3e.bin`), one read and written by its offset.
//!
//! | At (u32 each) | |
//! |---|---|
//! | 0 | `W3EP` |
//! | 4 | this form's version (1) |
//! | 8 | bytes a point: 7, 8 in version 12 |
//! | 12 | the `w3e` version its bits are of |
//! | 16, 20 | width, height, in points |
//! | 24 | where the points start (32) |
//! | 28 | where the lists start: after the points |
//!
//! Point (`x`, `y`) is at `start + (y * width + x) * size`, as in the
//! game's file. The lists are the ground's and the cliffs' codes the points
//! were written with (each a count and its codes): [`join`] compares them
//! with the text's.

use parser_rs::{BinError, BinResult, Reader, Writer};

use crate::text::{Header, Refused};
use crate::{Terrain, Version, write_points};

const MAGIC: [u8; 4] = *b"W3EP";
const FORM: u32 = 1;

/// Where the points start.
pub const START: usize = 32;

/// Bytes a point of a file of `version`.
pub fn size(version: u32) -> usize {
    if Version::of(version) == Version::of(12) { 8 } else { 7 }
}

/// The points of `t`, with its texture lists.
pub fn to_bytes(t: &Terrain) -> BinResult<Vec<u8>> {
    let mut w = Writer::new();
    w.bytes(&MAGIC);
    let size = size(t.version);
    let lists = START + t.points.len() * size;
    for n in [FORM, size as u32, t.version, t.width, t.height, START as u32] {
        w.u32(n);
    }
    w.count(lists)?;
    write_points(&mut w, t)?;
    for list in [&t.ground, &t.cliffs] {
        w.count(list.len())?;
        for &c in list {
            w.rawcode(c);
        }
    }
    Ok(w.into_bytes())
}

/// Reads the points: a terrain of them and their lists, the rest of its
/// header (the tileset, where it is) empty.
pub fn parse(bytes: &[u8]) -> BinResult<Terrain> {
    let mut r = Reader::new(bytes);
    if r.array::<4>()? != MAGIC {
        return Err(BinError::new(0, "not a terrain's points: it doesn't start with W3EP"));
    }
    let form = r.u32()?;
    if form != FORM {
        return Err(BinError::new(4, format!("points of form {form}, made by a later version of the tools (this one reads {FORM})")));
    }
    let (wide, version) = (r.u32()?, r.u32()?);
    if !(11..=12).contains(&version) || wide as usize != size(version) {
        return Err(BinError::new(8, format!("{wide} bytes a point of version {version}: 7 of 11, 8 of 12")));
    }
    let (width, height, start, lists) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
    let end = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(wide as usize)).and_then(|n| n.checked_add(START));
    if start as usize != START || end != Some(lists as usize) || lists as usize > bytes.len() {
        return Err(BinError::new(16, format!("a {width}x{height} grid's points aren't all in the file")));
    }
    let points = crate::read_points(&mut r, width as usize * height as usize, version)?;
    let ground = r.list(4, |r| r.rawcode())?;
    let cliffs = r.list(4, |r| r.rawcode())?;
    r.finish()?;
    Ok(Terrain { version, tileset: 0, custom_tilesets: 0, ground, cliffs, width, height, offset_x: 0.0, offset_y: 0.0, points })
}

/// The terrain of the text's `header` and the `points` beside it
/// ([`parse`]): their textures by their codes ([`Header::apply`]).
pub fn join(header: &Header, points: Terrain) -> Result<Terrain, Refused> {
    let missing = [("tileset", header.tileset.is_none()), ("offset_x", header.offset_x.is_none()), ("offset_y", header.offset_y.is_none())];
    if let Some((key, _)) = missing.into_iter().find(|(_, m)| *m) {
        return Err(Refused { key, message: format!("`{key}` is needed: the points beside the text don't say it") });
    }
    let mut t = points;
    header.apply(&mut t)?;
    Ok(t)
}

/// Where bytes `new` of the points differ from `old`, each run of them
/// (`from`, `to`), when only points do: the rest of the file is the same.
pub fn changed(old: &[u8], new: &[u8]) -> Option<Vec<(usize, usize)>> {
    let lists = |b: &[u8]| Some(u32::from_le_bytes(b.get(28..32)?.try_into().ok()?) as usize);
    let at = lists(new)?;
    if old.len() != new.len() || old[..START] != new[..START] || old.get(at..)? != new.get(at..)? {
        return None;
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in (START..at).filter(|i| old[*i] != new[*i]) {
        match out.last_mut() {
            // (Near ones in one.)
            Some((_, to)) if i - *to < 64 => *to = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "points.test.rs"]
mod tests;
