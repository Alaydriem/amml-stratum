use stratum_core::structs::nbt::NbtTag;
use stratum_tools::{VanillaBlock, VanillaBlocks};

fn block(line: &str) -> VanillaBlock {
    VanillaBlocks::parse(line).unwrap().remove(0)
}

fn text(value: &str) -> NbtTag {
    NbtTag::String(value.to_string())
}

#[test]
fn a_door_gets_its_default_then_each_turn_hinge_and_open_state_with_every_state_named() {
    let door = block(
        "minecraft:jungle_door door_hinge_bit=b:0,1 minecraft:cardinal_direction=s:south,west,north,east \
         open_bit=b:0,1 upper_block_bit=b:0,1",
    );

    let variants = door.variants();

    // The default, three more directions, the other hinge and open.
    assert_eq!(variants.len(), 6);
    let defaults = vec![
        ("door_hinge_bit".to_string(), NbtTag::Byte(0)),
        ("minecraft:cardinal_direction".to_string(), text("south")),
        ("open_bit".to_string(), NbtTag::Byte(0)),
        ("upper_block_bit".to_string(), NbtTag::Byte(0)),
    ];
    assert_eq!(variants[0], defaults);
    // The states in list order: the other hinge, then the three other directions, then open.
    assert_eq!(variants[1][0].1, NbtTag::Byte(1));
    let directions: Vec<NbtTag> = variants[2..5].iter().map(|states| states[1].1.clone()).collect();
    assert_eq!(directions, [text("west"), text("north"), text("east")]);
    assert_eq!(variants[5][2].1, NbtTag::Byte(1));
    assert!(variants.iter().all(|states| states.len() == 4));
    assert_eq!(door.pair_state(), Some(VanillaBlock::UPPER_HALF));
}

#[test]
fn a_block_without_a_turning_state_gets_only_its_default() {
    let wheat = block("minecraft:wheat growth=i:0,1,2,3,4,5,6,7");

    assert_eq!(wheat.variants(), vec![vec![("growth".to_string(), NbtTag::Int(0))]]);
    assert_eq!(wheat.pair_state(), None);
}

#[test]
fn a_standing_sign_gets_every_fourth_rotation() {
    let sign = block("minecraft:standing_sign ground_sign_direction=i:0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15");

    let rotations: Vec<NbtTag> = sign.variants().into_iter().map(|states| states[0].1.clone()).collect();

    assert_eq!(rotations, [0, 1, 5, 9, 13].map(NbtTag::Int));
}

#[test]
fn a_bed_is_a_head_and_foot_pair() {
    let bed = block("minecraft:bed direction=i:0,1,2,3 head_piece_bit=b:0,1 occupied_bit=b:0,1");

    assert_eq!(bed.variants().len(), 4);
    assert_eq!(bed.pair_state(), Some(VanillaBlock::HEAD));
}
