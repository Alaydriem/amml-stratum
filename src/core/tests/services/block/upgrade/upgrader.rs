use stratum_core::services::{BlockUpgradeData, BlockUpgrader};
use stratum_core::structs::structure::{BlockState, BlockStates, StateValue};

use crate::support::BlockFactory;

// Block versions as files hold them: the game version, one byte a part.
const V1_16: i32 = 0x0110_0010;
const V1_20_40: i32 = 0x0114_2803;
const CURRENT: i32 = 0x0115_3c21;

fn text(value: &str) -> StateValue {
    StateValue::Text(value.to_string())
}

fn int(value: i32) -> StateValue {
    StateValue::Int(value)
}

fn on(value: bool) -> StateValue {
    StateValue::Bool(value)
}

fn sorted(block: &BlockState) -> BlockState {
    let mut pairs: Vec<_> = block.states.iter().map(|(key, value)| (key.to_string(), value.clone())).collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    BlockState::new(block.name.clone(), BlockStates::new(pairs))
}

// The block of an old file and the block of a current file both read as the current block.
#[track_caller]
fn assert_both_read_as(version: i32, old: BlockState, current: BlockState) {
    let upgrader = BlockUpgrader::new(BlockUpgradeData::load());
    assert_eq!(sorted(&upgrader.upgrade(old, version)), sorted(&current));
    assert_eq!(upgrader.upgrade(current.clone(), CURRENT), current);
}

#[test]
fn a_block_that_held_its_variant_in_a_state_gets_its_own_name() {
    for (old, key, value, current) in [
        ("concrete", "color", "gray", "gray_concrete"),
        ("concretePowder", "color", "silver", "light_gray_concrete_powder"),
        ("wool", "color", "light_blue", "light_blue_wool"),
        ("stained_hardened_clay", "color", "white", "white_terracotta"),
        ("planks", "wood_type", "dark_oak", "dark_oak_planks"),
        ("stone", "stone_type", "andesite", "andesite"),
    ] {
        assert_both_read_as(V1_16, BlockFactory::block(old, &[(key, text(value))]), BlockFactory::plain(current));
    }
}

#[test]
fn a_log_keeps_its_axis() {
    assert_both_read_as(
        V1_16,
        BlockFactory::block("log", &[("old_log_type", text("birch")), ("pillar_axis", text("x"))]),
        BlockFactory::block("birch_log", &[("pillar_axis", text("x"))]),
    );
}

#[test]
fn a_piston_arm_keeps_its_direction_under_the_new_name() {
    let facing = [("facing_direction", int(5))];
    assert_both_read_as(
        V1_16,
        BlockFactory::block("stickyPistonArmCollision", &facing),
        BlockFactory::block("sticky_piston_arm_collision", &facing),
    );
}

#[test]
fn an_observer_faces_the_same_side() {
    for (code, side) in ["down", "up", "north", "south", "west", "east"].into_iter().enumerate() {
        assert_both_read_as(
            V1_16,
            BlockFactory::block("observer", &[("facing_direction", int(code as i32)), ("powered_bit", on(true))]),
            BlockFactory::block("observer", &[("minecraft:facing_direction", text(side)), ("powered_bit", on(true))]),
        );
    }
}

#[test]
fn a_chest_faces_the_same_side() {
    for (code, side) in [(2, "north"), (3, "south"), (4, "west"), (5, "east")] {
        assert_both_read_as(
            V1_16,
            BlockFactory::block("trapped_chest", &[("facing_direction", int(code))]),
            BlockFactory::block("trapped_chest", &[("minecraft:cardinal_direction", text(side))]),
        );
    }
}

#[test]
fn a_slab_keeps_its_half() {
    for (top, half) in [(false, "bottom"), (true, "top")] {
        assert_both_read_as(
            V1_16,
            BlockFactory::block("polished_blackstone_slab", &[("top_slot_bit", on(top))]),
            BlockFactory::block("polished_blackstone_slab", &[("minecraft:vertical_half", text(half))]),
        );
    }
}

#[test]
fn a_door_of_a_newer_old_version_keeps_its_direction() {
    let rest = |facing| [facing, ("door_hinge_bit", on(true)), ("open_bit", on(false)), ("upper_block_bit", on(false))];
    for (code, side) in [(0, "south"), (1, "west"), (2, "north"), (3, "east")] {
        assert_both_read_as(
            V1_20_40,
            BlockFactory::block("spruce_door", &rest(("direction", int(code)))),
            BlockFactory::block("spruce_door", &rest(("minecraft:cardinal_direction", text(side)))),
        );
    }
}

#[test]
fn a_change_made_without_a_new_version_reaches_a_block_of_that_version() {
    let upgrader = BlockUpgrader::new(BlockUpgradeData::load());
    let repeater = BlockFactory::block(
        "unpowered_repeater",
        &[("minecraft:cardinal_direction", text("west")), ("repeater_delay", int(2))],
    );

    let upgraded = upgrader.upgrade(repeater, CURRENT);

    assert_eq!(upgraded.states.get("locked"), Some(&on(false)));
    assert_eq!(upgraded.states.get("repeater_delay"), Some(&int(2)));
}

#[test]
fn a_block_the_data_does_not_name_stays() {
    let block = BlockFactory::namespaced_with("other:concrete", &[("color", text("gray"))]);
    let upgrader = BlockUpgrader::new(BlockUpgradeData::load());

    assert_eq!(upgrader.upgrade(block.clone(), 0), block);
}
