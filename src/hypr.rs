use cel::{Context, Program, Value};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use subprocess::Exec;

use std::fmt::Display;

use crate::AnyResult;

fn hyprctl_exec(input: impl Display) -> AnyResult<String> {
    Ok(Exec::shell(format!("hyprctl {input}"))
        .capture()?
        .stdout_str())
}

fn hyprctl_command(input: impl Display) {
    _ = hyprctl_exec(input);
}

fn hyprctl_json<T: DeserializeOwned>(input: impl Display) -> AnyResult<T> {
    Ok(serde_json::from_str(&hyprctl_exec(format!("{input} -j"))?)?)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename = "camelCase")]
pub struct Workspace {
    pub id: u32,
    pub name: String,
}

/**
```json
{
    "id": 2,
    "name": "DVI-I-4",
    "description": "Dell Inc. DELL P2212H NDMRP354AACU",
    "make": "Dell Inc.",
    "model": "DELL P2212H",
    "serial": "NDMRP354AACU",
    "width": 1920,
    "height": 1080,
    "refreshRate": 60.00000,
    "x": 0,
    "y": 0,
    "activeWorkspace": {
        "id": 1,
        "name": "1"
    },
    "specialWorkspace": {
        "id": 0,
        "name": ""
    },
    "reserved": [0, 26, 0, 0],
    "scale": 1.00,
    "transform": 0,
    "focused": true,
    "dpmsStatus": true,
    "vrr": false,
    "solitary": "0",
    "activelyTearing": false,
    "directScanoutTo": "0",
    "disabled": false,
    "currentFormat": "XRGB8888",
    "mirrorOf": "none",
    "availableModes": ["1920x1080@60.00Hz","1280x1024@75.03Hz","1280x1024@60.02Hz","1152x864@75.00Hz","1024x768@75.03Hz","1024x768@60.00Hz","800x600@75.00Hz","800x600@60.32Hz","640x480@75.00Hz","640x480@59.94Hz","720x400@70.08Hz"]
}
```
*/

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub make: String,
    pub model: String,
    pub serial: String,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: f64,
    pub x: f64,
    pub y: f64,
    pub active_workspace: Workspace,
    pub special_workspace: Workspace,
    pub reserved: Vec<u32>,
    pub scale: f64,
    pub transform: u8,
    pub focused: bool,
    pub dpms_status: bool,
    pub vrr: bool,
    pub solitary: String,
    pub actively_tearing: bool,
    pub direct_scanout_to: String,
    pub disabled: bool,
    pub current_format: String,
    pub mirror_of: String,
    pub available_modes: Vec<String>,
}

pub struct HyprCtl;
impl HyprCtl {
    pub fn reload() {
        hyprctl_command("reload");
    }

    pub fn disable(name: &str) {
        hyprctl_command(format!(r#"keyword monitor "{}, disable""#, name));
    }

    /// `hyprctl keyword monitor "DVI-I-1, preferred, auto, 1, mirror, eDP-1"`
    pub fn mirror(name: &str, target: &str) {
        hyprctl_command(format!(
            r#"keyword monitor "{}, preferred, auto, 1, mirror, {}""#,
            name, target
        ));
    }

    pub fn bind_workspace(name: &str, workspace: u32) {
        hyprctl_command(format!(
            "dispatch moveworkspacetomonitor {workspace} {name}",
        ))
    }

    pub fn set(name: &str, width: u32, height: u32, x: f64, y: f64, scale: f64, transform: u8) {
        hyprctl_command(format!(
            r#"keyword monitor "{},{},{},{},transform,{}""#,
            name,
            format!("{}x{}", width, height),
            format!("{}x{}", x, y),
            scale,
            transform,
        ))
    }
}

impl Monitor {
    /// `hyprctl dispatch moveworkspacetomonitor 1 HDMI-A-1`
    pub fn bind_workspace(&self, workspace_id: u32) {
        hyprctl_command(format!(
            "dispatch moveworkspacetomonitor {workspace_id} {}",
            self.name
        ))
    }

    pub fn disable(&self) {
        hyprctl_command(format!(r#"keyword monitor "{}, disable""#, self.name));
    }

    /// `hyprctl keyword monitor "HDMI-A-1,1920x1080,0x0,1,transform,1"`
    pub fn update(&self) {
        // let action = if self.disabled { "disable" } else { "enable" };
        // hyprctl_command(format!(r#"keyword monitor "{}, {}""#, self.name, action));
        if self.disabled {
            self.disable();
            return;
        }

        hyprctl_command(format!(
            r#"keyword monitor "{},{},{},{},transform,{}""#,
            self.name,
            format!("{}x{}", self.width, self.height),
            format!("{}x{}", self.x, self.y),
            self.scale,
            self.transform,
        ))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Monitors(pub Vec<Monitor>);
impl std::ops::Deref for Monitors {
    type Target = Vec<Monitor>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Monitors {
    pub fn get() -> Result<Self, Box<dyn std::error::Error>> {
        hyprctl_json("monitors all")
    }
}

fn two_monitors() {
    let mut mon = Monitors::get().unwrap();
    dbg!(&mon);

    if let Some(laptop) = mon.0.iter_mut().find(|m| m.model == "LQ156M1JW03") {
        laptop.disabled = true;
        // laptop.update();
    }

    if let Some(right) = mon.0.iter_mut().find(|m| m.serial == "174R725VAT3U") {
        for i in 11..=20 {
            right.bind_workspace(i);
        }

        right.width = 1920;
        right.height = 1080;
        right.x = 1920.0;
        right.y = -540.0;

        right.transform = crate::setup::Orientation::Right.num();
    }

    if let Some(main) = mon.0.iter_mut().find(|m| m.serial == "NDMRP354AACU") {
        for i in 1..=10 {
            main.bind_workspace(i);
        }

        main.width = 1920;
        main.height = 1080;
        main.x = 0.0;
        main.y = 0.0;
    }

    for mon in mon.0 {
        mon.update();
    }
}
