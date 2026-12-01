pub mod assign;
pub mod build_dialog;
pub mod delete_dialog;
pub mod form;
pub mod move_dialog;
pub mod new_project_dialog;
pub mod rename_dialog;

pub use assign::{AssignChoice, AssignDialog, AssignSubject};
pub use build_dialog::BuildDialog;
pub use delete_dialog::DeleteDialog;
pub use form::DialogForm;
pub use move_dialog::MoveDialog;
pub use new_project_dialog::NewProjectDialog;
pub use rename_dialog::RenameDialog;

// Whether a dialog stays on the screen after a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogOutcome {
    Open,
    Closed,
}

// What the user did in a dialog frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormAnswer {
    Pending,
    Confirm,
    Cancel,
}
