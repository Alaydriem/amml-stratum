use stratum_core::structs::nbt::NbtTag;
use stratum_tools::{VanillaBlocks, VanillaLayout};

fn layout(text: &str) -> VanillaLayout {
    VanillaLayout::of(&VanillaBlocks::parse(text).unwrap())
}

// The palette entry of the cell at (x, y, z).
fn entry(layout: &VanillaLayout, x: usize, y: usize, z: usize) -> Option<&(String, Vec<(String, NbtTag)>)> {
    usize::try_from(layout.cell(x, y, z)).ok().and_then(|index| layout.palette.get(index))
}

fn state<'a>(states: &'a [(String, NbtTag)], name: &str) -> Option<&'a NbtTag> {
    states.iter().find(|(state, _)| state == name).map(|(_, tag)| tag)
}

#[test]
fn each_block_has_a_row_and_each_variant_a_cell_with_a_gap_between() {
    let layout = layout("minecraft:stone\nminecraft:ice_crystal minecraft:block_face=s:down,up,north");

    // Three cells across at most: x 1, 3, 5 and a ring of empty cells; two rows at z 1 and 3; two cells high.
    assert_eq!(layout.size, [7, 2, 5]);
    assert_eq!(entry(&layout, 1, 0, 1).map(|entry| entry.0.as_str()), Some("minecraft:stone"));
    assert_eq!(layout.cell(3, 0, 1), VanillaLayout::NONE);
    assert_eq!(layout.cell(2, 0, 3), VanillaLayout::NONE);
    let faces: Vec<Option<&NbtTag>> = [1, 3, 5]
        .iter()
        .map(|x| entry(&layout, *x, 0, 3).and_then(|entry| state(&entry.1, "minecraft:block_face")))
        .collect();
    let text = |face: &str| NbtTag::String(face.to_string());
    assert_eq!(faces, [Some(&text("down")), Some(&text("up")), Some(&text("north"))]);
    assert_eq!(layout.palette.len(), 4);
}

#[test]
fn a_door_has_its_upper_half_above_its_lower_half() {
    let layout = layout("minecraft:jungle_door minecraft:cardinal_direction=s:south,west upper_block_bit=b:0,1");

    for x in [1, 3] {
        let lower = entry(&layout, x, 0, 1).unwrap();
        let upper = entry(&layout, x, 1, 1).unwrap();
        assert_eq!(state(&lower.1, "upper_block_bit"), Some(&NbtTag::Byte(0)));
        assert_eq!(state(&upper.1, "upper_block_bit"), Some(&NbtTag::Byte(1)));
        assert_eq!(state(&lower.1, "minecraft:cardinal_direction"), state(&upper.1, "minecraft:cardinal_direction"));
    }
}

#[test]
fn a_bed_head_lies_beside_its_foot_the_way_it_points() {
    let layout = layout("minecraft:bed direction=i:0,1,2,3 head_piece_bit=b:0,1");

    // Foot cells at x 1, 3, 5, 7 on row z 1: south puts the head at +z, west at -x, north at -z, east at +x.
    for (foot_x, head) in [(1, [1, 2]), (3, [2, 1]), (5, [5, 0]), (7, [8, 1])] {
        let foot = entry(&layout, foot_x, 0, 1).unwrap();
        assert_eq!(state(&foot.1, "head_piece_bit"), Some(&NbtTag::Byte(0)), "foot {foot_x}");
        let head = entry(&layout, head[0], 0, head[1]).unwrap();
        assert_eq!(state(&head.1, "head_piece_bit"), Some(&NbtTag::Byte(1)), "head of {foot_x}");
        assert_eq!(state(&head.1, "direction"), state(&foot.1, "direction"));
    }
}

#[test]
fn many_blocks_lie_in_bands_side_by_side_so_the_whole_is_about_square() {
    let text: String = (0..100).map(|index| format!("minecraft:block_{index} pillar_axis=s:y,x,z\n")).collect();

    let layout = layout(&text);

    // Rows of three cells, six wide; 100 rows make 6 bands of 17 rows: 37 wide, 35 deep.
    assert_eq!(layout.size, [37, 2, 35]);
    // The first block of the second band starts a band width further on x, at the first row.
    let name = |x: usize, z: usize| entry(&layout, x, 0, z).map(|entry| entry.0.clone());
    assert_eq!(name(1, 1).as_deref(), Some("minecraft:block_0"));
    assert_eq!(name(7, 1).as_deref(), Some("minecraft:block_17"));
    assert_eq!(name(1, 33).as_deref(), Some("minecraft:block_16"));
}
