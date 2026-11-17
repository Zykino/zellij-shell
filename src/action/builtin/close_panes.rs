use std::{fmt::Display, rc::Rc};

use crate::{action::Interface, ui::colors};

use zellij_tile::shim;

use crate::action::builtin::{Builtin, BuiltinFactory, BuiltinFull, Pickers};

// TODO@Errors: Do not use `&str`
const TRY_FROM_ERR_VALUE: &str =
    "Targeted pane should be written as `terminal_<id>` or `plugin_<id>`";

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum PaneType {
    Plugin(u32),
    Terminal(u32),
}

impl<'a> TryFrom<&'a str> for PaneType {
    // TODO@Errors: return correct errors instead of `&str`
    type Error = &'static str;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value.split_once('_').ok_or(TRY_FROM_ERR_VALUE)? {
            ("terminal", val) => Ok(PaneType::Terminal(
                val.parse::<u32>().map_err(|_| TRY_FROM_ERR_VALUE)?,
            )),
            ("plugin", val) => Ok(PaneType::Plugin(
                val.parse::<u32>().map_err(|_| TRY_FROM_ERR_VALUE)?,
            )),
            // TODO@Errors: return correct errors instead of `&str`
            _ => Err(TRY_FROM_ERR_VALUE),
        }
    }
}

// TODO@Minimize: transform this to manage all close actions at once?
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosePanes {
    id: Vec<PaneType>,
}

impl ClosePanes {
    pub const fn default() -> Self {
        Self { id: vec![] }
    }

    // pub fn new(pane: PaneType) -> Self {
    //     ClosePanes { id: vec![pane] }
    // }

    pub fn new_terminal(id: u32) -> Self {
        ClosePanes {
            id: vec![PaneType::Terminal(id)],
        }
    }

    pub fn new_plugin(id: u32) -> Self {
        ClosePanes {
            id: vec![PaneType::Plugin(id)],
        }
    }
}

impl Builtin for ClosePanes {
    fn execute(&self) {
        self.id.iter().for_each(|pane| match pane {
            PaneType::Terminal(id) => shim::close_terminal_pane(*id),
            PaneType::Plugin(id) => shim::close_plugin_pane(*id),
        });
    }

    fn pickers(&self) -> Vec<Pickers> {
        vec![Pickers::Pane]
    }
}

impl<'a> TryFrom<&'a [&'a str]> for ClosePanes {
    type Error = &'static str;

    fn try_from(value: &'a [&'a str]) -> Result<Self, Self::Error> {
        let mut panes_type = vec![];
        for v in value {
            panes_type.push(PaneType::try_from(*v)?);
        }

        Ok(ClosePanes { id: panes_type })
    }
}

impl Display for ClosePanes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut plugins = vec![];
        let mut terminals = vec![];

        for pane in &self.id {
            match pane {
                PaneType::Plugin(id) => {
                    plugins.push(id);
                }
                PaneType::Terminal(id) => {
                    terminals.push(id);
                }
            }
        }

        write!(
            f,
            "Close panes\n{} {:?}\n{} {:?}",
            shim::serialize_text(
                &shim::Text::new("PLUGIN:").color_substring(colors::AT_LEAST_ONE, "PLUGIN")
            ),
            plugins,
            shim::serialize_text(
                &shim::Text::new("TERMINAL:").color_substring(colors::AT_LEAST_ONE, "TERMINAL")
            ),
            terminals // id.unwrap_or_default() // TODO: not default when unset…
        )
    }
}

#[derive(Debug)]
pub struct ClosePanesFactory;

impl BuiltinFactory for ClosePanesFactory {
    fn names(&self) -> &[&str] {
        &["Close", "ClosePane"]
    }

    fn description(&self) -> &str {
        "Close some panes"
    }

    fn interface(&self) -> Interface {
        Interface::All
    }

    fn build<'a>(
        &self,
        _command: &'a str,
        arguments: &'a [&'a str],
    ) -> Result<Rc<dyn BuiltinFull>, &str> {
        Ok(Rc::new(ClosePanes::try_from(arguments)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::builtin;

    #[test]
    fn parse_factory() {
        assert_eq!(
            format!(
                "{:?}",
                builtin::BuiltinFactory::build(
                    &ClosePanesFactory,
                    "ClosePanes",
                    vec!["terminal_1"]
                )
                .unwrap()
            ),
            format!(
                "{:?}",
                (ClosePanes {
                    id: vec![PaneType::Terminal(1)]
                })
            )
        );

        assert_eq!(
            format!(
                "{:?}",
                builtin::BuiltinFactory::build(&ClosePanesFactory, "ClosePanes", vec!["plugin_1"])
                    .unwrap()
            ),
            format!(
                "{:?}",
                (ClosePanes {
                    id: vec![PaneType::Plugin(1)]
                })
            )
        );
    }

    #[test]
    fn parse_object() {
        assert_eq!(
            ClosePanes::try_from(vec!["Terminal_2"]),
            Ok(ClosePanes {
                id: vec![PaneType::Terminal(2)]
            })
        );

        assert_eq!(
            ClosePanes::try_from(vec!["plugin_2"]),
            Ok(ClosePanes {
                id: vec![PaneType::Plugin(2)]
            })
        );
    }

    #[test]
    fn multiple_parse() {
        assert_eq!(
            ClosePanes::try_from(vec!["terminal_1", "plugin_2"]),
            Ok(ClosePanes {
                id: vec![PaneType::Terminal(1), PaneType::Plugin(2)]
            })
        );

        assert_eq!(
            ClosePanes::try_from(vec!["plugin_3", "terminal_4", "terminal_5"]),
            Ok(ClosePanes {
                id: vec![
                    PaneType::Plugin(3),
                    PaneType::Terminal(4),
                    PaneType::Terminal(5)
                ]
            })
        );
    }

    #[test]
    fn multidigit_id() {
        assert_eq!(
            ClosePanes::try_from(vec!["terminal_42", "plugin_1337"]),
            Ok(ClosePanes {
                id: vec![PaneType::Terminal(42), PaneType::Plugin(1337),]
            })
        );
    }

    #[test]
    fn fail_parse_pane_type() {
        assert_eq!(
            ClosePanes::try_from(vec!["plop_1"]),
            Err(TRY_FROM_ERR_VALUE)
        );
    }

    #[test]
    fn fail_parse_id() {
        assert_eq!(
            ClosePanes::try_from(vec!["plugin_Plop"]),
            Err(TRY_FROM_ERR_VALUE)
        );
    }
}
