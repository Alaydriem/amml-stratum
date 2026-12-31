use crate::services::BlockClassifier;
use crate::structs::material::{ItemCost, ItemId};
use crate::structs::structure::{BlockState, StateValue};

// Prefix of the light block family, which no player can hold.
const LIGHT_BLOCK_PREFIX: &str = "light_block_";

// Items that stack to 1. Items ending in `_bed` stack to 1 as well.
const STACK_ONE: &[&str] = &["bed", "cake", "lava_bucket", "powder_snow_bucket", "water_bucket"];

// Items that stack to 16. Items ending in `_sign` stack to 16 as well.
const STACK_SIXTEEN: &[&str] = &["armor_stand", "banner", "egg", "ender_pearl", "honey_bottle", "snowball"];

const NAMESPACE: &str = "minecraft:";
const DEFAULT_STACK_SIZE: u32 = 64;

// Maps a placed block to the items a player must gather to place it.
#[derive(Debug, Clone, Default)]
pub struct ItemRules;

impl ItemRules {
    // The namespace of vanilla block and item names.
    pub const NAMESPACE: &str = NAMESPACE;

    // Blocks that no player can hold, sorted by name.
    pub const NOT_HOLDABLE: &[&str] = &[
        "air",
        "bubble_column",
        "end_gateway",
        "end_portal",
        "fire",
        "flowing_lava",
        "flowing_water",
        "frosted_ice",
        "moving_block",
        "piston_arm_collision",
        "portal",
        "soul_fire",
        "sticky_piston_arm_collision",
        "structure_void",
    ];

    // Blocks whose item has another name, sorted by block name.
    pub const RENAMED: &[(&str, &str)] = &[
        ("bamboo_sapling", "bamboo"),
        ("beetroot", "beetroot_seeds"),
        ("carrots", "carrot"),
        ("cave_vines", "glow_berries"),
        ("cave_vines_body_with_berries", "glow_berries"),
        ("cave_vines_head_with_berries", "glow_berries"),
        ("cocoa", "cocoa_beans"),
        ("darkoak_standing_sign", "dark_oak_sign"),
        ("darkoak_wall_sign", "dark_oak_sign"),
        ("daylight_detector_inverted", "daylight_detector"),
        ("farmland", "dirt"),
        ("grass_path", "dirt"),
        ("lit_blast_furnace", "blast_furnace"),
        ("lit_deepslate_redstone_ore", "deepslate_redstone_ore"),
        ("lit_furnace", "furnace"),
        ("lit_redstone_lamp", "redstone_lamp"),
        ("lit_redstone_ore", "redstone_ore"),
        ("lit_smoker", "smoker"),
        ("melon_stem", "melon_seeds"),
        ("pitcher_crop", "pitcher_pod"),
        ("potatoes", "potato"),
        ("powder_snow", "powder_snow_bucket"),
        ("powered_comparator", "comparator"),
        ("powered_repeater", "repeater"),
        ("pumpkin_stem", "pumpkin_seeds"),
        ("redstone_wire", "redstone"),
        ("reeds", "sugar_cane"),
        ("standing_banner", "banner"),
        ("standing_sign", "oak_sign"),
        ("sweet_berry_bush", "sweet_berries"),
        ("torchflower_crop", "torchflower_seeds"),
        ("trip_wire", "string"),
        ("tripwire", "string"),
        ("unlit_redstone_torch", "redstone_torch"),
        ("unpowered_comparator", "comparator"),
        ("unpowered_repeater", "repeater"),
        ("wall_banner", "banner"),
        ("wall_sign", "oak_sign"),
        ("wheat", "wheat_seeds"),
    ];

    // Tall plants whose upper half is a second block, sorted by name.
    pub const TALL_PLANTS: &[&str] =
        &["large_fern", "lilac", "peony", "pitcher_plant", "rose_bush", "sunflower", "tall_grass"];

    pub fn new() -> Self {
        Self
    }

    pub fn items_for(&self, block: &BlockState) -> ItemCost {
        let Some(name) = block.name.strip_prefix(NAMESPACE) else {
            return ItemCost::One(ItemId(block.name.clone()), 1);
        };

        if Self::NOT_HOLDABLE.binary_search(&name).is_ok() || name.starts_with(LIGHT_BLOCK_PREFIX) {
            return ItemCost::None;
        }
        if BlockClassifier::is_second_half(block) {
            return ItemCost::None;
        }
        if let Some(slab) = Self::single_slab(name) {
            return ItemCost::One(Self::item(&slab), 2);
        }
        if name == "candle_cake" {
            return ItemCost::Two(Self::item("cake"), 1, Self::item("candle"), 1);
        }
        if let Some(base) = name.strip_suffix("_candle_cake") {
            return ItemCost::Two(Self::item("cake"), 1, Self::item(&format!("{base}_candle")), 1);
        }
        if name == "candle" || name.ends_with("_candle") {
            return ItemCost::One(Self::item(name), Self::count_state(block, "candles").saturating_add(1));
        }
        match name {
            "sea_pickle" => {
                return ItemCost::One(Self::item(name), Self::count_state(block, "cluster_count").saturating_add(1));
            }
            "snow_layer" => {
                return ItemCost::One(Self::item(name), Self::count_state(block, "height").saturating_add(1));
            }
            "turtle_egg" => return ItemCost::One(Self::item(name), Self::egg_count(block)),
            // One pod grows into both halves.
            "pitcher_crop" if Self::number(block, "upper_block_bit").is_some_and(|bit| bit != 0) => {
                return ItemCost::None;
            }
            "water" => return Self::bucket(block, "water_bucket"),
            "lava" => return Self::bucket(block, "lava_bucket"),
            _ => {}
        }
        if let Ok(position) = Self::RENAMED.binary_search_by(|(from, _)| (*from).cmp(name)) {
            return ItemCost::One(Self::item(Self::RENAMED[position].1), 1);
        }
        if let Some(wood) = name.strip_suffix("_wall_hanging_sign") {
            return ItemCost::One(Self::item(&format!("{wood}_hanging_sign")), 1);
        }
        if let Some(wood) = name.strip_suffix("_wall_sign") {
            return ItemCost::One(Self::item(&format!("{wood}_sign")), 1);
        }
        if let Some(wood) = name.strip_suffix("_standing_sign") {
            return ItemCost::One(Self::item(&format!("{wood}_sign")), 1);
        }
        if let Some(coral) = name.strip_suffix("_coral_wall_fan") {
            return ItemCost::One(Self::item(&format!("{coral}_coral_fan")), 1);
        }
        ItemCost::One(Self::item(name), 1)
    }

    // The slab that a double slab is made of, both without the namespace. `None` for any other block. The copper names
    // have `double` before the material: `waxed_double_cut_copper_slab`.
    pub fn single_slab(name: &str) -> Option<String> {
        if let Some(base) = name.strip_suffix("_double_slab") {
            return Some(format!("{base}_slab"));
        }
        name.strip_suffix("double_cut_copper_slab").map(|prefix| format!("{prefix}cut_copper_slab"))
    }

    pub fn stack_size(&self, item: &ItemId) -> u32 {
        let name = item.short_name();
        if STACK_ONE.contains(&name) || name.ends_with("_bed") {
            1
        } else if STACK_SIXTEEN.contains(&name) || name.ends_with("_sign") {
            16
        } else {
            DEFAULT_STACK_SIZE
        }
    }

    fn item(name: &str) -> ItemId {
        ItemId(format!("{NAMESPACE}{name}"))
    }

    // Only a source block (depth 0) can be picked up with a bucket.
    fn bucket(block: &BlockState, bucket: &str) -> ItemCost {
        match Self::number(block, "liquid_depth") {
            None | Some(0) => ItemCost::One(Self::item(bucket), 1),
            Some(_) => ItemCost::None,
        }
    }

    // A state that counts items, zero when it is missing.
    fn count_state(block: &BlockState, key: &str) -> u32 {
        let value = Self::number(block, key).unwrap_or(0).clamp(0, i64::from(u32::MAX) - 1);
        u32::try_from(value).unwrap_or(0)
    }

    fn egg_count(block: &BlockState) -> u32 {
        match block.states.get("turtle_egg_count") {
            Some(StateValue::Text(text)) => match text.as_str() {
                "two_egg" => 2,
                "three_egg" => 3,
                "four_egg" => 4,
                _ => 1,
            },
            _ => 1,
        }
    }

    // A numeric state. The parser reads the byte values 0 and 1 as booleans.
    fn number(block: &BlockState, key: &str) -> Option<i64> {
        match block.states.get(key)? {
            StateValue::Int(value) => Some(i64::from(*value)),
            StateValue::Bool(value) => Some(i64::from(*value)),
            StateValue::Text(_) => None,
        }
    }
}
