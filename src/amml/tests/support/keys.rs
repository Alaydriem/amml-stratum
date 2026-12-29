use alaydriem_stratum::services::{DeckControls, FrameRouter, ManagerSession, SharedUi};
use amm_client::link::ManagerLink;
use amm_client::test_support::{FakeConnection, FakeControlsTable, FakeTable};
use amml_api::testing::FakeGame;
use stratum_core::structs::action::HudAction;
use stratum_core::structs::marker::Rotation;
use stratum_core::structs::snapshot::HudRow;

// The keys on a link of their own, fed with a card row the test makes.
pub struct Keys {
    link: ManagerLink,
    controls: DeckControls,
    // the fake loader the link runs on; dropped after the link
    _game: FakeGame,
}

impl Keys {
    pub fn new() -> Self {
        FakeTable::set_config("");
        let FakeConnection { link, game } =
            FakeTable::link_with(ManagerSession::DESCRIPTOR, FrameRouter::new(SharedUi::new_shared(None)));
        FakeControlsTable::provide(&FakeTable::ctx_of(&game, ManagerSession::DESCRIPTOR)).unwrap();
        Self { link, controls: DeckControls::new(), _game: game }
    }

    pub fn sync(&mut self, hud: Option<&HudRow>, locked: bool) {
        self.controls.sync(&self.link, hud, locked);
    }

    pub fn action(&self, control: &str, step: i8, hud: Option<&HudRow>, locked: bool) -> Option<HudAction> {
        self.controls.action(FakeControlsTable::id_of(control).unwrap(), step, hud, locked)
    }

    // The second structure of five, layer 3 of 12, at the fifth opacity step, turned a quarter.
    pub fn row() -> HudRow {
        HudRow {
            marker_name: "Castle".to_owned(),
            target_name: "Main hall".to_owned(),
            position: Some((2, 5)),
            piece_name: None,
            layers: 12,
            layer: Some(2),
            y_level: Some(66),
            y_range: Some((64, 75)),
            shown: true,
            opacity_step: 4,
            origin: [64, -12, 2_000],
            rotation: Rotation::R90,
            has_structures: true,
            easy_place: false,
            notice: None,
            notice_item: None,
        }
    }
}
