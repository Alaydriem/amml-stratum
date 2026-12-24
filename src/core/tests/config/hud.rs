use stratum_core::config::StratumConfig;
use stratum_core::structs::hud::HudCorner;

#[test]
fn each_corner_name_loads() {
    let corner = |name: &str| {
        let config: StratumConfig = hcl::from_str(&format!("hud {{\n  corner = \"{name}\"\n}}\n")).unwrap();
        config.hud.corner
    };

    assert_eq!(corner("bottom_right"), HudCorner::BottomRight);
    assert_eq!(corner("bottom_left"), HudCorner::BottomLeft);
    assert_eq!(corner("top_left"), HudCorner::TopLeft);
}

#[test]
fn an_unknown_corner_falls_back_and_keeps_the_other_settings() {
    let config: StratumConfig = hcl::from_str(
        "hud {
  corner = \"middle\"
}
ghost {
  draw_distance = 6
}
",
    )
    .unwrap();

    assert_eq!(config.hud.corner, HudCorner::BottomRight);
    assert_eq!(config.ghost.draw_distance, 6);
}

#[test]
fn an_absent_hud_block_keeps_the_bottom_right() {
    let config: StratumConfig = hcl::from_str("ghost {\n  draw_distance = 6\n}\n").unwrap();

    assert_eq!(config.hud.corner, HudCorner::BottomRight);
}
