pub mod action;
pub mod ui;

use std::rc::Rc;

use crate::action::{
    builtin::{BuiltinFactoryFull, BuiltinFull},
    Prompt,
};

const OWN_URL: &str = "zellij:OWN_URL";

pub fn execute_action(command: Rc<dyn BuiltinFull>) {
    command.execute();
}
