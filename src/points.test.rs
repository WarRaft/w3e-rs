use super::*;
use crate::{Point, Rawcode};
use crate::text::{from_text, to_text};

fn code(c: &str) -> Rawcode {
    Rawcode::parse(c).unwrap()
}

/// 4 x 3 points, each of three ground textures and two cliffs' in turn.
fn terrain(version: u32) -> Terrain {
    let v = Version::of(version);
    let points = (0..12)
        .map(|i| {
            let mut p = Point { height: 0x2000 + i, water: 0x2000, flags: 0, variation: i as u8, layer: 2 };
            p.set_texture(v, i % 3);
            p.set_cliff_texture(if i % 3 == 2 { 15 } else { (i % 3) as u8 });
            p.set_blight(v, i == 5);
            p
        })
        .collect();
    Terrain {
        version,
        tileset: b'L',
        custom_tilesets: 0,
        ground: ["Ldrt", "Lgrs", "Lrok"].map(code).into(),
        cliffs: ["CLdi", "CLgr"].map(code).into(),
        width: 4,
        height: 3,
        offset_x: -256.0,
        offset_y: -128.0,
        points,
    }
}

/// Each point's ground and cliff codes.
fn codes(t: &Terrain) -> Vec<(Rawcode, Option<Rawcode>)> {
    t.points.iter().map(|p| (t.ground[p.texture(t.flags_version()) as usize], t.cliffs.get(p.cliff_texture() as usize).copied())).collect()
}

fn with(t: &Terrain, from: &str, to: &str) -> Result<Terrain, Refused> {
    let text = to_text(t);
    assert!(text.contains(from), "{text}");
    join(&from_text(&text.replace(from, to)).header.unwrap(), parse(&to_bytes(t).unwrap()).unwrap())
}

#[test]
fn the_pair_is_the_file() {
    for version in [11, 12] {
        let t = terrain(version);
        let bytes = to_bytes(&t).unwrap();
        let size = super::size(version);
        assert_eq!((bytes[8] as usize, bytes.len()), (size, 32 + 12 * size + 4 + 12 + 4 + 8));
        // Point (1, 2) by its offset.
        assert_eq!(bytes[32 + (2 * 4 + 1) * size..][..2], (0x2000u16 + 9).to_le_bytes());
        assert_eq!(with(&t, "[w3e]", "[w3e]").unwrap().to_bytes().unwrap(), t.to_bytes().unwrap());
    }
    let bytes = to_bytes(&terrain(11)).unwrap();
    assert!(parse(&bytes[..60]).is_err() && parse(b"W3E!").is_err());
    let mut later = bytes.clone();
    later[4] = 2;
    assert!(parse(&later).unwrap_err().to_string().contains("later version"));
}

#[test]
fn lists_are_told_by_their_codes() {
    let t = terrain(11);
    // Moved, one put before, an unused one taken away: the ground's the same.
    for to in ["Lrok,Ldrt,Lgrs", "Ldro,Ldrt,Lgrs,Lrok", "Ldrt,Lgrs,Lrok,Ldro"] {
        let new = with(&t, "Ldrt,Lgrs,Lrok", to).unwrap();
        assert_eq!((codes(&new), new.points[5].blight(new.flags_version())), (codes(&t), true), "{to}");
    }
    assert_eq!(codes(&with(&t, "CLdi,CLgr", "CLgr,CLdi").unwrap()), codes(&t));
    // Another in one's place: its points the other's.
    let new = with(&t, "Lgrs", "Ldro").unwrap();
    assert_eq!((new.points.clone(), new.ground[1]), (t.points.clone(), code("Ldro")));
    // Gone while used; gone while others moved.
    let gone = with(&t, "Ldrt,Lgrs,Lrok", "Ldrt,Lgrs").unwrap_err();
    assert!(gone.key == "ground" && gone.message.contains("4 points use Lrok"), "{gone}");
    let unclear = with(&t, "Ldrt,Lgrs,Lrok", "Lgrs,Ldrt,Ldro").unwrap_err();
    assert!(unclear.message.contains("can't be told"), "{unclear}");
    assert_eq!(with(&t, "width=4", "width=5").unwrap_err().key, "width");
}

#[test]
fn versions_and_the_textures_they_hold() {
    let t = terrain(11);
    let many: Vec<String> = (0..17).map(|i| format!("X{i:03}")).collect();
    // The 18th texture used: version 12's alone.
    let list = format!("{},Ldrt,Lgrs,Lrok", many.join(","));
    assert!(with(&t, "Ldrt,Lgrs,Lrok", &list).unwrap_err().message.contains("holds 16"));
    let wide = with(&t, "version=11", "version=12").unwrap();
    assert_eq!((super::size(wide.version), codes(&wide)), (8, codes(&t)));
    let wide = with(&wide, "Ldrt,Lgrs,Lrok", &list).unwrap();
    assert_eq!(codes(&wide), codes(&t));
    assert_eq!(with(&wide, "version=12", "version=11").unwrap_err().key, "version");
    // Back with them moved to where 11 has them, in one text.
    let back = with(&wide, &format!("{},", many.join(",")), "").unwrap();
    assert_eq!(with(&back, "version=12", "version=11").unwrap().to_bytes().unwrap(), t.to_bytes().unwrap());
}

#[test]
fn only_the_points_that_change() {
    let t = terrain(11);
    let mut u = t.clone();
    u.points[0].height += 1;
    u.points[11].height += 1;
    let (a, b) = (to_bytes(&t).unwrap(), to_bytes(&u).unwrap());
    assert_eq!(changed(&a, &b).unwrap(), [(32, 33), (32 + 77, 32 + 78)]);
    assert_eq!(changed(&a, &a).unwrap(), []);
    u.ground.push(code("Ldro"));
    assert_eq!(changed(&a, &to_bytes(&u).unwrap()), None);
}
