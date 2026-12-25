use super::*;

#[test]
fn a_ramps_middle_is_half_a_layer_up() {
    // Up along x: layer 2 to x 1, then the middle, then layer 3.
    let point = crate::Point { height: crate::ZERO_HEIGHT, water: 0, flags: 0, variation: 0, layer: 2 };
    let mut t = Terrain {
        version: 11,
        tileset: b'L',
        custom_tilesets: 0,
        ground: Vec::new(),
        cliffs: Vec::new(),
        width: 5,
        height: 5,
        offset_x: 0.0,
        offset_y: 0.0,
        points: vec![point; 25],
    };
    let v = t.flags_version();
    for y in 0..5 {
        for x in 0..5 {
            let p = &mut t.points[y * 5 + x];
            p.set_layer_height(if x >= 3 { 3 } else { 2 });
            p.set_ramp(v, (1..=3).contains(&x) && (1..=3).contains(&y));
        }
    }
    let ramps = Ramps::new(&t);
    assert_eq!([0, 1, 2, 3].map(|x| ramps.at(x, 2)), [Ramp::None, Ramp::Bottom, Ramp::Middle, Ramp::Top]);
    assert_eq!([1, 2, 3].map(|x| ramps.raise(x, 2)), [0.0, 64.0, 0.0]);
    assert_eq!((t.ground_z(256.0, 256.0), t.ramped_z(256.0, 256.0)), (Some(0.0), Some(64.0)));
    assert_eq!(t.ramped_z(192.0, 256.0), Some(32.0));
    // Its cells: the ramp's own ground, a model of two at each side.
    let model = |letters: &[u8; 4], other| Cell::Model { letters: *letters, other };
    assert_eq!([1, 2].map(|x| ramps.cell(x, 1)), [Cell::Ground; 2]);
    assert_eq!([0, 1, 2, 3].map(|x| ramps.cell(x, 3)), [Cell::None, Cell::Under, model(b"ABHL", (-1, 0)), Cell::None]);
    assert!((0..4).all(|y| (0..4).all(|x| !ramps.broken(x, y))));
}
