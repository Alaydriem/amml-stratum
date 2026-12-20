use stratum_tools::{VanillaBlocks, VanillaValue};

#[test]
fn a_line_gives_the_block_its_states_and_their_typed_values() {
    let text = "# a comment\n\nminecraft:jungle_door door_hinge_bit=b:0,1 minecraft:cardinal_direction=s:south,west \
                age=i:0,7\nminecraft:stone\n";

    let blocks = VanillaBlocks::parse(text).unwrap();

    assert_eq!(blocks.len(), 2);
    let door = &blocks[0];
    assert_eq!(door.name, "minecraft:jungle_door");
    let states: Vec<(&str, &[VanillaValue])> =
        door.states.iter().map(|state| (state.name.as_str(), state.values.as_slice())).collect();
    assert_eq!(
        states,
        [
            ("door_hinge_bit", &[VanillaValue::Byte(0), VanillaValue::Byte(1)][..]),
            (
                "minecraft:cardinal_direction",
                &[VanillaValue::Text("south".to_string()), VanillaValue::Text("west".to_string())][..]
            ),
            ("age", &[VanillaValue::Int(0), VanillaValue::Int(7)][..]),
        ]
    );
    assert!(blocks[1].states.is_empty());
}

#[test]
fn a_line_that_is_not_a_block_names_its_line() {
    for bad in ["minecraft:a open_bit=b:2", "minecraft:a open_bit", "minecraft:a age=q:1", "minecraft:a age=i:x"] {
        let error = VanillaBlocks::parse(&format!("minecraft:stone\n{bad}\n")).unwrap_err();
        assert!(error.starts_with("line 2:"), "{bad}: {error}");
    }
}

#[test]
fn the_bundled_list_holds_the_new_blocks_of_the_game() {
    let blocks = VanillaBlocks::bundled().unwrap();

    assert!(blocks.len() > 1300, "{}", blocks.len());
    // The Education Edition chemistry blocks are left out.
    for name in ["minecraft:element_1", "minecraft:element_constructor", "minecraft:hard_glass", "minecraft:lab_table"]
    {
        assert!(!blocks.iter().any(|block| block.name == name), "kept {name}");
    }
    for name in ["minecraft:ice_crystal", "minecraft:red_poplar_leaves", "minecraft:jungle_door", "minecraft:stone"] {
        assert!(blocks.iter().any(|block| block.name == name), "missing {name}");
    }
}
