use stratum_core::config::{GhostConfig, StratumConfig};
use stratum_core::structs::ghost::{GhostBorderPalette, GhostBorderWidth};

#[test]
fn a_config_that_still_sets_the_old_opacity_loads() {
    let config: StratumConfig = hcl::from_str(
        "ghost {
  opacity = 80
  draw_distance = 6
}
",
    )
    .unwrap();

    assert_eq!(config.ghost.draw_distance, 6);
}

#[test]
fn a_config_without_the_miniature_field_shows_the_mini_ghost() {
    let config: StratumConfig = hcl::from_str(
        "ghost {
  draw_distance = 6
}
",
    )
    .unwrap();
    let off: StratumConfig = hcl::from_str(
        "ghost {
  miniature = false
}
",
    )
    .unwrap();

    assert!(config.ghost.miniature);
    assert!(!off.ghost.miniature);
}

#[test]
fn budgets_never_drop_below_one_section() {
    let empty_budget = GhostConfig { mesh_budget_mb: 0, ..GhostConfig::default() };
    let no_cells = GhostConfig { cells_per_frame: 0, ..GhostConfig::default() };

    assert!(empty_budget.mesh_budget_bytes() >= GhostConfig::MIN_BUDGET_BYTES);
    assert_eq!(no_cells.cells_per_frame(), GhostConfig::MIN_CELLS_PER_FRAME);
    assert_eq!(GhostConfig::default().mesh_budget_bytes(), 1024 * 1024 * 1024);
}

#[test]
fn zero_draw_distance_follows_the_game() {
    let follows = GhostConfig { draw_distance: 0, ..GhostConfig::default() };
    let fixed = GhostConfig { draw_distance: 6, ..GhostConfig::default() };

    assert_eq!(follows.draw_distance_chunks(12), 12);
    assert_eq!(fixed.draw_distance_chunks(12), 6);
}

#[test]
fn border_is_off_by_default() {
    assert!(!GhostConfig::default().border);
}

#[test]
fn border_colours_default_to_okabe_ito_blue_and_orange() {
    let colours = GhostConfig::default().border_colours();

    assert_eq!(colours.empty, [86, 180, 233, 255]);
    assert_eq!(colours.wrong, [230, 159, 0, 255]);
}

#[test]
fn border_colour_with_nan_falls_back_to_default() {
    let config = GhostConfig {
        border_palette: GhostBorderPalette::Custom,
        border_empty_colour: [f32::NAN, 0.0, 0.0, 1.0],
        ..GhostConfig::default()
    };

    assert_eq!(config.border_colours().empty, GhostConfig::default().border_colours().empty);
}

#[test]
fn border_colour_out_of_range_falls_back_to_default() {
    let config = GhostConfig {
        border_palette: GhostBorderPalette::Custom,
        border_wrong_colour: [1.5, 0.0, 0.0, 1.0],
        ..GhostConfig::default()
    };

    assert_eq!(config.border_colours().wrong, GhostConfig::default().border_colours().wrong);
}

#[test]
fn border_colours_parse_from_hcl_float_array() {
    let config: StratumConfig = hcl::from_str(
        "ghost {
  border_palette = \"custom\"
  border_wrong_colour = [1.0, 0.0, 0.0, 1.0]
}
",
    )
    .unwrap();

    assert_eq!(config.ghost.border_colours().wrong, [255, 0, 0, 255]);
}

#[test]
fn border_look_defaults_keep_plain_thin_light() {
    let look = GhostConfig::default().border_look();

    assert!(!look.outlined);
    assert_eq!(look.width, GhostBorderWidth::Thin);
    assert_eq!(look.colours.empty, [86, 180, 233, 255]);
    assert_eq!(look.colours.wrong, [230, 159, 0, 255]);
}

#[test]
fn dark_palette_gives_okabe_ito_dark_pair() {
    let config = GhostConfig { border_palette: GhostBorderPalette::Dark, ..GhostConfig::default() };

    assert_eq!(config.border_colours().empty, [0, 114, 178, 255]);
    assert_eq!(config.border_colours().wrong, [213, 94, 0, 255]);
}

#[test]
fn custom_palette_uses_colour_fields() {
    let config = GhostConfig {
        border_palette: GhostBorderPalette::Custom,
        border_empty_colour: [1.0, 0.0, 0.0, 1.0],
        border_wrong_colour: [0.0, 1.0, 0.0, 1.0],
        ..GhostConfig::default()
    };

    assert_eq!(config.border_colours().empty, [255, 0, 0, 255]);
    assert_eq!(config.border_colours().wrong, [0, 255, 0, 255]);
}

#[test]
fn light_palette_ignores_colour_fields() {
    let config = GhostConfig { border_empty_colour: [1.0, 0.0, 0.0, 1.0], ..GhostConfig::default() };

    assert_eq!(config.border_colours(), GhostConfig::default().border_colours());
}

#[test]
fn look_names_load_from_hcl() {
    let config: StratumConfig = hcl::from_str(
        "ghost {
  border_style = \"outlined\"
  border_width = \"thick\"
  border_palette = \"dark\"
}
",
    )
    .unwrap();
    let look = config.ghost.border_look();

    assert!(look.outlined);
    assert_eq!(look.width, GhostBorderWidth::Thick);
    assert_eq!(look.colours.empty, [0, 114, 178, 255]);
}

#[test]
fn unknown_style_string_falls_back_to_plain() {
    let config: StratumConfig = hcl::from_str(
        "ghost {
  border_style = \"neon\"
  border_width = \"huge\"
  border_palette = \"pink\"
  draw_distance = 6
}
",
    )
    .unwrap();

    assert_eq!(config.ghost.border_look(), GhostConfig::default().border_look());
    assert_eq!(config.ghost.draw_distance, 6);
}

#[test]
fn config_alpha_is_ignored() {
    let config = GhostConfig {
        border_palette: GhostBorderPalette::Custom,
        border_empty_colour: [1.0, 0.0, 0.0, 0.2],
        border_wrong_colour: [0.0, 1.0, 0.0, f32::NAN],
        ..GhostConfig::default()
    };

    assert_eq!(config.border_colours().empty, [255, 0, 0, 255]);
    assert_eq!(config.border_colours().wrong, [0, 255, 0, 255]);
}
