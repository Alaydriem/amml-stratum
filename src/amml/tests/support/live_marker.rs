use std::time::{Duration, Instant};

use alaydriem_stratum::traits::BuildCore;
use stratum_core::structs::action::{BuildAction, LibraryAction};
use stratum_core::structs::build::{BuildConditions, BuildKindsResult, BuildPhase, BuildProbeResult, PaletteOutcome};
use stratum_core::structs::snapshot::HudRow;

use super::{CoreSession, Deck, GhostScene};

// A session with a real marker, a 2 by 2 by 2 structure at the player's feet, and a manager that takes controls.
pub struct LiveMarker;

impl LiveMarker {
    pub const DEADLINE: Duration = Duration::from_secs(60);

    pub fn start() -> CoreSession {
        let session = CoreSession::new();
        // before the first tick, which connects the link and publishes the keys
        Deck::provide(&session);
        GhostScene::import(&session);
        GhostScene::place(&session);
        session.tick(&CoreSession::in_world());
        session
    }

    pub fn marker(session: &CoreSession) -> HudRow {
        session.shared().snapshot().hud.clone().expect("a marker is active")
    }

    pub fn until(session: &CoreSession, what: &str, mut ready: impl FnMut(&CoreSession) -> bool) {
        let start = Instant::now();
        while !ready(session) {
            assert!(start.elapsed() < Self::DEADLINE, "{what}");
            assert_eq!(session.tick(&CoreSession::in_world()), Some(()));
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    // Opens a build on the marker and starts it, answering what the build asks of the game.
    pub fn start_build(session: &CoreSession) {
        let allowed = BuildConditions { local: true, cheats: true, operator: true, creative: true };
        session.handle().with_state(|state| state.set_conditions(allowed)).unwrap();
        let id = session.shared().snapshot().unsorted[0].id;
        session.shared().send(&mut vec![LibraryAction::Build(BuildAction::Open(id))]);
        let mut probe = None;
        Self::until(session, "no palette request", |session| {
            probe = session.handle().with_state(|state| state.take_probe()).unwrap();
            probe.is_some()
        });
        let outcomes = vec![PaletteOutcome::Exact; probe.unwrap().entries.len()];
        let answer = BuildProbeResult { outcomes, turn_mismatches: Vec::new() };
        session.handle().with_state(|state| state.apply_probe(answer)).unwrap();
        Self::until(session, "the build never got ready", |session| {
            session.shared().snapshot().build.as_ref().is_some_and(|build| build.phase == BuildPhase::Ready)
        });
        session.shared().send(&mut vec![LibraryAction::Build(BuildAction::Start)]);
        Self::until(session, "the build never ran", |session| {
            if session.handle().with_state(|state| state.take_kinds()).unwrap().is_some() {
                let none = BuildKindsResult::Kinds(Vec::new());
                session.handle().with_state(|state| state.apply_kinds(none)).unwrap();
            }
            session.shared().snapshot().build.as_ref().is_some_and(|build| build.phase.is_running())
        });
        session.tick(&CoreSession::in_world());
    }
}
