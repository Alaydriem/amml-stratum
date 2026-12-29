use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use amm_client::link::EventDrain;
use amm_client::test_support::{FakeControlsTable, FakeTable};
use stratum_core::structs::action::{HudAction, LibraryAction};
use stratum_core::structs::marker::{Axis, Rotation};
use stratum_core::structs::snapshot::HudRow;

use crate::support::{CoreSession, Deck, GhostScene, Keys, LiveMarker};

#[test]
fn the_manager_takes_all_nine_keys_each_with_its_own_id() {
    let mut keys = Keys::new();
    keys.sync(Some(&Keys::row()), false);

    let published: Vec<String> = FakeControlsTable::published().into_iter().map(|control| control.id).collect();

    assert_eq!(published, Deck::IDS);
    let numbers: HashSet<u16> = Deck::IDS.iter().map(|id| FakeControlsTable::id_of(id).unwrap().0).collect();
    assert_eq!(numbers.len(), Deck::IDS.len(), "two keys with one number");
}

#[test]
fn each_stepper_gives_its_hud_action() {
    let mut keys = Keys::new();
    let row = Keys::row();
    keys.sync(Some(&row), false);

    let steppers = [
        ("move_x", HudAction::Move(Axis::X, -1), HudAction::Move(Axis::X, 1)),
        ("move_y", HudAction::Move(Axis::Y, -1), HudAction::Move(Axis::Y, 1)),
        ("move_z", HudAction::Move(Axis::Z, -1), HudAction::Move(Axis::Z, 1)),
        ("layer", HudAction::LayerDown, HudAction::LayerUp),
        ("opacity", HudAction::OpacityDown, HudAction::OpacityUp),
        ("rotate", HudAction::Rotate(-1), HudAction::Rotate(1)),
        ("structure", HudAction::StructurePrev, HudAction::StructureNext),
    ];
    for (control, down, up) in steppers {
        assert_eq!(keys.action(control, -1, Some(&row), false), Some(down), "{control}");
        assert_eq!(keys.action(control, 1, Some(&row), false), Some(up), "{control}");
        assert_eq!(keys.action(control, 0, Some(&row), false), None, "{control} is not a button");
    }
    for (control, action) in [("shown", HudAction::ToggleShown), ("easy_place", HudAction::ToggleEasyPlace)] {
        assert_eq!(keys.action(control, 0, Some(&row), false), Some(action), "{control}");
        assert_eq!(keys.action(control, 1, Some(&row), false), None, "{control} is not a dial");
    }
}

#[test]
fn texts_show_the_marker() {
    let mut keys = Keys::new();
    keys.sync(Some(&Keys::row()), false);

    let texts: Vec<String> = Deck::IDS.iter().map(|id| Deck::text(id)).collect();
    assert_eq!(texts, ["64", "-12", "2000", "3/12", "70%", "90°", "2/5", "Shown", ""]);
    assert!(Deck::state("shown").on);
    assert!(!Deck::state("easy_place").on);

    keys.sync(Some(&HudRow { layer: None, shown: false, easy_place: true, ..Keys::row() }), false);

    assert_eq!(Deck::text("layer"), "All");
    assert_eq!(Deck::text("shown"), "Hidden");
    assert!(!Deck::state("shown").on);
    assert!(Deck::state("easy_place").on);
}

#[test]
fn a_target_that_is_gone_has_no_layer_to_step() {
    let mut keys = Keys::new();
    let row = HudRow { layers: 0, layer: None, position: None, has_structures: false, ..Keys::row() };
    keys.sync(Some(&row), false);

    assert!(!Deck::available("layer"));
    assert_eq!(Deck::text("layer"), "");
    assert_eq!(keys.action("layer", 1, Some(&row), false), None);
}

#[test]
fn structure_is_unavailable_without_a_project() {
    let mut keys = Keys::new();
    let row = HudRow { position: None, has_structures: false, ..Keys::row() };
    keys.sync(Some(&row), false);

    assert!(!Deck::available("structure"));
    assert_eq!(Deck::text("structure"), "");
    assert_eq!(keys.action("structure", 1, Some(&row), false), None);
    for control in Deck::IDS.iter().filter(|id| **id != "structure") {
        assert!(Deck::available(control), "{control}");
    }
}

#[test]
fn move_rotate_and_structure_are_unavailable_while_markers_are_locked() {
    let mut keys = Keys::new();
    let row = Keys::row();
    keys.sync(Some(&row), true);

    for control in ["move_x", "move_y", "move_z", "rotate", "structure"] {
        assert!(!Deck::available(control), "{control}");
        assert_eq!(keys.action(control, 1, Some(&row), true), None, "{control}");
    }
    for (control, step) in [("layer", 1), ("opacity", 1), ("shown", 0), ("easy_place", 0)] {
        assert!(Deck::available(control), "{control}");
        assert!(keys.action(control, step, Some(&row), true).is_some(), "{control}");
    }
}

#[test]
fn without_a_live_hud_every_control_is_unavailable() {
    let mut keys = Keys::new();
    keys.sync(Some(&Keys::row()), false);
    keys.sync(None, false);

    for control in Deck::IDS {
        assert!(!Deck::available(control), "{control}");
        assert!(!Deck::state(control).on, "{control}");
        assert_eq!(Deck::text(control), "", "{control}");
        for step in [-1, 0, 1] {
            assert_eq!(keys.action(control, step, None, false), None, "{control}");
        }
    }
}

#[test]
fn a_press_changes_the_active_marker() {
    let session = LiveMarker::start();
    assert_eq!(Deck::text("move_x"), "10");
    assert_eq!(Deck::text("layer"), "All");

    for (control, step) in [("move_x", 1), ("move_y", -1), ("move_z", 1), ("layer", 1), ("opacity", 1), ("rotate", 1)] {
        Deck::press(&session, control, step);
    }
    Deck::press(&session, "easy_place", 0);
    Deck::press(&session, "shown", 0);

    let marker = LiveMarker::marker(&session);
    assert_eq!(marker.origin, [11, 63, -19]);
    assert_eq!(marker.layer, Some(0));
    assert_eq!(marker.opacity_step, 3);
    assert_eq!(marker.rotation, Rotation::R90);
    assert!(marker.easy_place);
    assert!(!marker.shown);
    assert_eq!(Deck::text("move_x"), "11", "the key shows the new place");
    assert_eq!(Deck::text("layer"), "1/2");
    assert_eq!(Deck::text("opacity"), "60%");
    assert_eq!(Deck::text("rotate"), "90°");
    assert_eq!(Deck::text("shown"), "Hidden");
}

#[test]
fn the_structure_key_steps_through_a_project() {
    let session = CoreSession::new();
    Deck::provide(&session);
    GhostScene::import(&session);
    let second = session.data.path().join("wall.mcstructure");
    std::fs::write(&second, GhostScene::stone([1, 1, 1])).unwrap();
    session.handle().with_state(|state| state.files_picked(vec![second])).unwrap();
    LiveMarker::until(&session, "no second structure", |session| session.shared().snapshot().unsorted.len() == 2);
    session.shared().send(&mut vec![LibraryAction::CreateProject("Keep".to_string())]);
    session.tick(&CoreSession::in_world());
    let snapshot = session.shared().snapshot();
    let project = snapshot.projects[0].id;
    let moves = snapshot.unsorted.iter().map(|entry| LibraryAction::MoveStructure(entry.id, Some(project)));
    let place = LibraryAction::PlaceMarker {
        name: "Home".to_string(),
        target: stratum_core::structs::marker::MarkerTarget::Project(project),
    };
    session.shared().send(&mut moves.chain([place]).collect());
    LiveMarker::until(&session, "no structure to step", |_| Deck::available("structure"));
    assert_eq!(Deck::text("structure"), "1/2");

    Deck::press(&session, "structure", 1);
    assert_eq!(Deck::text("structure"), "2/2");

    Deck::press(&session, "structure", -1);
    assert_eq!(Deck::text("structure"), "1/2");
}

#[test]
fn a_press_with_the_library_open_does_nothing() {
    let session = LiveMarker::start();
    let before = LiveMarker::marker(&session);
    session.open();
    assert!(!Deck::available("move_x"));

    Deck::press(&session, "move_x", 1);
    Deck::press(&session, "shown", 0);

    assert_eq!(LiveMarker::marker(&session), before);
    FakeTable::push_event(CoreSession::OPEN_KEY);
    session.tick(&CoreSession::in_world());
    session.tick(&CoreSession::in_world());
    assert_eq!(LiveMarker::marker(&session), before, "no press waits for the library to close");
    assert!(Deck::available("move_x"));
}

#[test]
fn one_tick_applies_every_press_up_to_the_bound() {
    let session = LiveMarker::start();
    let id = FakeControlsTable::id_of("move_x").unwrap();
    for _ in 0..EventDrain::CAPACITY + 8 {
        FakeControlsTable::press(id, 1);
    }

    session.tick(&CoreSession::in_world());

    let moved = usize::try_from(LiveMarker::marker(&session).origin[0] - 10).unwrap();
    assert_eq!(moved, EventDrain::CAPACITY);
}

#[test]
fn a_running_build_locks_the_place_keys_only() {
    let session = LiveMarker::start();
    let before = LiveMarker::marker(&session);
    LiveMarker::start_build(&session);
    let build = session.shared().snapshot().build.clone().unwrap();

    for control in ["move_x", "move_y", "move_z", "rotate"] {
        assert!(!Deck::available(control), "{control}");
        Deck::press(&session, control, 1);
    }
    Deck::press(&session, "opacity", 1);
    Deck::press(&session, "layer", 1);
    Deck::press(&session, "easy_place", 0);

    let marker = LiveMarker::marker(&session);
    assert_eq!((marker.origin, marker.rotation), (before.origin, before.rotation));
    assert_eq!(marker.opacity_step, before.opacity_step + 1);
    assert_eq!(marker.layer, Some(0));
    assert!(marker.easy_place);
    let after = session.shared().snapshot().build.clone().unwrap();
    assert!(after.phase.is_running(), "{:?}", after.phase);
    assert_eq!((after.structure, after.layers, after.total), (build.structure, build.layers, build.total));
    assert!(session.logged("marker action could not be applied").is_empty());
}

#[test]
fn after_a_panic_every_key_is_unavailable() {
    let session = LiveMarker::start();
    assert!(Deck::available("move_x"));

    let panicked = catch_unwind(AssertUnwindSafe(|| session.handle().with_state(|_| panic!("tick"))));
    assert!(panicked.is_err());
    // the first call that finds the lock poisoned gives the UI back
    assert_eq!(session.tick(&CoreSession::in_world()), None);

    for control in Deck::IDS {
        assert!(!Deck::available(control), "{control}");
    }
}
