//! Small composable controls. Each widget returns interaction data to its caller;
//! no document model, command protocol, file dialog or runtime is required.
pub mod buttons;
pub mod dialog;
pub mod search;
pub mod section;
pub mod slider;
pub mod tree;
pub use buttons::{FlatButton, flat_button, icon_button, icon_button_at};
pub use dialog::ModalDialog;
pub use search::{SearchAction, SearchItem, SearchPopup};
pub use section::{property_section, section_header};
pub use slider::{SliderRow, SliderRowOptions, slider_row};
pub use tree::{TreeResponse, TreeRowOptions, tree_row};
