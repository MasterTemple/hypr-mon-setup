use cel::{Context, Program, Value};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use subprocess::Exec;

use std::fmt::Display;

use crate::{
    AnyResult,
    hypr::{HyprCtl, Monitor, Monitors},
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Position {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Orientation {
    #[serde(alias = "up", alias = "u", alias = "0")]
    #[serde(alias = "normal", alias = "n")]
    Up,
    #[serde(alias = "right", alias = "r", alias = "1")]
    Right,
    #[serde(alias = "down", alias = "d", alias = "2")]
    #[serde(alias = "flipped", alias = "f")]
    #[serde(alias = "inverted", alias = "i")]
    Down,
    #[serde(alias = "left", alias = "l", alias = "3")]
    Left,
}

impl Default for Orientation {
    fn default() -> Self {
        Self::Up
    }
}

// impl std::str::FromStr for Orientation {
//     type Err = ();
//     fn from_str(input: &str) -> Result<Self, Self::Err> {
//         match input {}
//     }
// }

impl Orientation {
    pub fn num(&self) -> u8 {
        match self {
            Orientation::Up => 0,
            Orientation::Right => 1,
            Orientation::Down => 2,
            Orientation::Left => 3,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Identifiers {
    id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    make: Option<String>,
    model: Option<String>,
    serial: Option<String>,
}

/// - https://github.com/google/cel-spec
/// - https://cloud.google.com/eventarc/advanced/docs/receive-events/use-cel#string-manipulation-operators
#[derive(Clone, Debug, Serialize, Deserialize)]
// pub struct Where(String);
pub struct Where(String);
impl Default for Where {
    fn default() -> Self {
        Self("true".into())
    }
}

impl Where {
    pub fn new(query: impl Into<String>) -> Self {
        Self(query.into())
    }

    pub fn find<'a>(
        &'_ self,
        monitors: impl Iterator<Item = &'a Monitor> + 'a,
    ) -> Option<&'a Monitor> {
        let program = Program::compile(&self.0).unwrap();

        for mon in monitors {
            let mut context = Context::default();
            context.add_variable("mon", mon);
            if let Value::Bool(value) = program.execute(&context).unwrap() {
                if value {
                    return Some(mon);
                }
            }
        }

        None
    }

    pub fn filter<'a>(
        &'_ self,
        monitors: impl Iterator<Item = &'a Monitor> + 'a,
    ) -> impl Iterator<Item = &'a Monitor> + 'a {
        let program = Program::compile(&self.0).unwrap();

        monitors.filter(move |mon| {
            let mut context = Context::default();
            context.add_variable("mon", mon);
            if let Value::Bool(value) = program.execute(&context).unwrap() {
                if value {
                    return true;
                }
            }
            false
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MonitorConfig {
    #[serde(rename = "where")]
    id: Where,
    #[serde(flatten)]
    settings: MonitorSettings,
}

impl MonitorConfig {
    pub fn apply_to(self, monitors: &Monitors) -> AnyResult<()> {
        match self.settings {
            MonitorSettings::Disabled { disabled } => {
                let names = self.id.filter(monitors.iter()).map(|m| &m.name);
                for name in names {
                    HyprCtl::disable(name);
                }
            }
            MonitorSettings::Mirror { mirror } => {
                if let Some(target) = self.id.find(monitors.iter()) {
                    let names = self.id.filter(monitors.iter()).map(|m| &m.name);
                    for name in names {
                        HyprCtl::mirror(name, &target.name);
                    }
                }
            }
            MonitorSettings::Enabled {
                identifiers,
                height,
                width,
                position,
                scale,
                transform,
                workspaces,
            } => {
                let names = self.id.filter(monitors.iter()).map(|m| &m.name);
                for name in names {
                    for workspace in &workspaces {
                        HyprCtl::bind_workspace(name, *workspace);
                    }
                    HyprCtl::set(
                        name,
                        width,
                        height,
                        position.x,
                        position.y,
                        scale,
                        transform.num(),
                    );
                }
            }
        };
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MonitorSettings {
    Disabled {
        disabled: bool,
    },
    Mirror {
        mirror: Where,
    },
    Enabled {
        #[serde(flatten)]
        #[serde(default)]
        identifiers: Identifiers,
        #[serde(default = "height")]
        height: u32,
        #[serde(default = "width")]
        width: u32,
        #[serde(flatten)]
        #[serde(default)]
        position: Position,
        #[serde(default = "one")]
        scale: f64,
        #[serde(default)]
        transform: Orientation,
        #[serde(default)]
        workspaces: Vec<u32>,
    },
}

fn height() -> u32 {
    1080
}

fn width() -> u32 {
    1920
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Setup {
    pub name: String,
    pub description: Option<String>,
    pub monitors: Vec<MonitorConfig>,
}

impl Setup {
    pub fn menu_label(&self) -> String {
        if let Some(desc) = &self.description {
            format!("{} - {}", &self.name, desc)
        } else {
            self.name.clone()
        }
    }

    pub fn apply(&self) -> AnyResult<()> {
        HyprCtl::reload();
        let monitors = Monitors::get()?;
        for mon in self.monitors.clone() {
            mon.apply_to(&monitors)?;
        }
        Ok(())
    }
}

impl Default for Setup {
    fn default() -> Self {
        let monitors = vec![];
        Setup {
            name: "Default Setup".into(),
            description: None,
            monitors,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::APP;

    use super::*;

    fn msi_setup() -> Setup {
        Setup {
            name: "MSI - 2 Monitors".into(),
            description: None,
            monitors: vec![
                MonitorConfig {
                    id: Where::new(r#"mon.serial == "NDMRP354AACU""#),
                    settings: MonitorSettings::Enabled {
                        identifiers: Identifiers::default(),
                        height: 1920,
                        width: 1080,
                        position: Position { x: 0.0, y: 0.0 },
                        scale: 1.0,
                        transform: Orientation::Up,
                        workspaces: (1..=10).collect(),
                    },
                },
                MonitorConfig {
                    id: Where::new(r#"mon.serial == "174R725VAT3U""#),
                    settings: MonitorSettings::Enabled {
                        identifiers: Identifiers::default(),
                        height: 1920,
                        width: 1080,
                        position: Position {
                            x: 1920.0,
                            y: -540.0,
                        },
                        scale: 1.0,
                        transform: Orientation::Right,
                        workspaces: (11..=20).collect(),
                    },
                },
                MonitorConfig {
                    id: Where::new(r#"mon.model == "LQ156M1JW03""#),
                    settings: MonitorSettings::Disabled { disabled: true },
                },
            ],
        }
    }

    // #[test]
    // fn test_where() {
    //     let monitors = Monitors::get().unwrap();
    //     dbg!(Where::new("mon.id == 2").find(monitors.0.iter()));
    // }

    #[test]
    fn test_toml() {
        let cfg = msi_setup();
        confy::store(APP, "default-config", cfg).unwrap();
    }

    // #[test]
    // fn test_kdl() {
    //     let cfg = msi_setup();
    //     kdl::KdlDocument::parse(s)
    //     dbg!(serde_kdl::Value);
    // }
}
