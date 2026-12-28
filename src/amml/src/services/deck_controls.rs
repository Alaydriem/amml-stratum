use amm_client::control::{ControlId, ControlKind, ControlSet, ControlSpec, ControlState, ControlText};
use amm_client::link::ManagerLink;
use stratum_core::structs::action::HudAction;
use stratum_core::structs::marker::{Axis, OpacityStep};
use stratum_core::structs::snapshot::HudRow;

// The keys the mod shows on a deck: one for each change the player can make to the active marker. What they show
// comes from the card row of that marker, and None, when the HUD keys are not live, makes every key unavailable
pub struct DeckControls {
    set: ControlSet,
}

impl DeckControls {
    const ACCENT: Option<&'static str> = Some("#30E4DC");
    const COUNT: usize = 9;
    // the places of the keys in `SPECS`
    const MOVE_X: usize = 0;
    const MOVE_Y: usize = 1;
    const MOVE_Z: usize = 2;
    const LAYER: usize = 3;
    const OPACITY: usize = 4;
    const ROTATE: usize = 5;
    const STRUCTURE: usize = 6;
    const SHOWN: usize = 7;
    const EASY_PLACE: usize = 8;

    // a stepper shows `icon` for a step down and `icon_on` for a step up
    const SPECS: [ControlSpec; Self::COUNT] = [
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/move_x_down.svg")),
            icon_on: Some(include_str!("../../icons/controls/move_x_up.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("move_x", "X", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/move_y_down.svg")),
            icon_on: Some(include_str!("../../icons/controls/move_y_up.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("move_y", "Y", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/move_z_down.svg")),
            icon_on: Some(include_str!("../../icons/controls/move_z_up.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("move_z", "Z", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/layer_down.svg")),
            icon_on: Some(include_str!("../../icons/controls/layer_up.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("layer", "Layer", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/opacity_down.svg")),
            icon_on: Some(include_str!("../../icons/controls/opacity_up.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("opacity", "Opacity", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/rotate_left.svg")),
            icon_on: Some(include_str!("../../icons/controls/rotate_right.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("rotate", "Rotate", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/structure_prev.svg")),
            icon_on: Some(include_str!("../../icons/controls/structure_next.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("structure", "Structure", ControlKind::Stepper)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/shown.svg")),
            icon_on: Some(include_str!("../../icons/controls/shown_on.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("shown", "Build", ControlKind::Toggle)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/easy_place.svg")),
            icon_on: Some(include_str!("../../icons/controls/easy_place_on.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("easy_place", "Easy Place", ControlKind::Toggle)
        },
    ];

    pub fn new() -> Self {
        Self { set: ControlSet::new(&Self::SPECS) }
    }

    // once per client tick; `locked` while the marker must not move. A tick with no change sends nothing and
    // allocates nothing
    pub fn sync(&mut self, link: &ManagerLink, hud: Option<&HudRow>, locked: bool) {
        let states: [ControlState; Self::COUNT] = std::array::from_fn(|index| Self::state(index, hud, locked));
        self.set.sync(link, &states);
    }

    // the change a press of `control` makes; None for a key that is unavailable now, or a step that does not fit
    // its kind
    pub fn action(&self, control: ControlId, step: i8, hud: Option<&HudRow>, locked: bool) -> Option<HudAction> {
        let index = self.set.action(control)?;
        if !Self::is_available(index, hud?, locked) {
            return None;
        }
        let up = step > 0;
        match (index, step) {
            (Self::SHOWN, 0) => Some(HudAction::ToggleShown),
            (Self::EASY_PLACE, 0) => Some(HudAction::ToggleEasyPlace),
            (_, 0) => None,
            (Self::MOVE_X, _) => Some(HudAction::Move(Axis::X, step.signum())),
            (Self::MOVE_Y, _) => Some(HudAction::Move(Axis::Y, step.signum())),
            (Self::MOVE_Z, _) => Some(HudAction::Move(Axis::Z, step.signum())),
            (Self::LAYER, _) => Some(if up { HudAction::LayerUp } else { HudAction::LayerDown }),
            (Self::OPACITY, _) => Some(if up { HudAction::OpacityUp } else { HudAction::OpacityDown }),
            (Self::ROTATE, _) => Some(HudAction::Rotate(step.signum())),
            (Self::STRUCTURE, _) => Some(if up { HudAction::StructureNext } else { HudAction::StructurePrev }),
            _ => None,
        }
    }

    fn is_available(index: usize, hud: &HudRow, locked: bool) -> bool {
        match index {
            Self::MOVE_X | Self::MOVE_Y | Self::MOVE_Z | Self::ROTATE => !locked,
            Self::STRUCTURE => !locked && hud.has_structures,
            Self::LAYER => hud.layers > 0,
            _ => true,
        }
    }

    fn state(index: usize, hud: Option<&HudRow>, locked: bool) -> ControlState {
        let Some(hud) = hud else {
            return ControlState { available: false, ..ControlState::new() };
        };
        let text = match index {
            Self::MOVE_X => ControlText::new(format_args!("{}", hud.origin[Axis::X.index()])),
            Self::MOVE_Y => ControlText::new(format_args!("{}", hud.origin[Axis::Y.index()])),
            Self::MOVE_Z => ControlText::new(format_args!("{}", hud.origin[Axis::Z.index()])),
            Self::LAYER => match hud.layer {
                Some(layer) => ControlText::new(format_args!("{}/{}", layer.saturating_add(1), hud.layers)),
                None if hud.layers > 0 => ControlText::new(format_args!("All")),
                None => ControlText::EMPTY,
            },
            Self::OPACITY => {
                let percent = OpacityStep::new(hud.opacity_step).alpha() * 100.0;
                ControlText::new(format_args!("{percent:.0}%"))
            }
            Self::ROTATE => ControlText::new(format_args!("{}°", hud.rotation.degrees())),
            Self::STRUCTURE => match hud.position {
                Some((at, count)) => ControlText::new(format_args!("{at}/{count}")),
                None => ControlText::EMPTY,
            },
            Self::SHOWN => ControlText::new(format_args!("{}", if hud.shown { "Shown" } else { "Hidden" })),
            _ => ControlText::EMPTY,
        };
        let on = match index {
            Self::SHOWN => hud.shown,
            Self::EASY_PLACE => hud.easy_place,
            _ => false,
        };
        ControlState { on, text, available: Self::is_available(index, hud, locked) }
    }
}

impl Default for DeckControls {
    fn default() -> Self {
        Self::new()
    }
}
