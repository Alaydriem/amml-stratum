use amm_client::test_support::{ControlUpdate, FakeControlsTable, FakeTable};

use super::CoreSession;
use alaydriem_stratum::services::ManagerSession;

// The deck keys of a session, as the manager sees them.
pub struct Deck;

impl Deck {
    pub const IDS: [&'static str; 9] =
        ["move_x", "move_y", "move_z", "layer", "opacity", "rotate", "structure", "shown", "easy_place"];

    // A session whose manager takes controls.
    pub fn provide(session: &CoreSession) {
        FakeControlsTable::provide(&FakeTable::ctx_of(&session.game, ManagerSession::DESCRIPTOR)).unwrap();
    }

    // One press or dial step of the key, then one tick.
    pub fn press(session: &CoreSession, control: &str, step: i8) {
        FakeControlsTable::press(FakeControlsTable::id_of(control).unwrap(), step);
        assert_eq!(session.tick(&CoreSession::in_world()), Some(()));
    }

    // What the key shows now.
    pub fn state(control: &str) -> ControlUpdate {
        let id = FakeControlsTable::id_of(control).unwrap().0;
        FakeControlsTable::states().into_iter().rfind(|state| state.id == id).unwrap()
    }

    pub fn text(control: &str) -> String {
        Self::state(control).text
    }

    pub fn available(control: &str) -> bool {
        Self::state(control).available
    }
}
