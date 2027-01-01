//! The `world` content edit: a larger map around towers and bloons of their real size
//! (`game/world.rs` does the scaling). Authors: mods/README.md, "Squads, crowds and big worlds".
use super::rules::Num;
use crate::game::world::WorldSize;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The `world` edit: `WorldSize`, its scale possibly a setting.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub scale: Num,
    #[serde(default = "one_lane")]
    pub lanes: u8,
    #[serde(default)]
    pub gap: f32,
    #[serde(default)]
    pub strays: u8,
    #[serde(default)]
    pub weave: f32,
    /// 0 (or a setting at 0): no boss effects that cover the whole map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss_screens: Option<Num>,
    /// `weave` times this (0 to 3; left out: 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wander: Option<Num>,
    /// 0 (or a setting at 0): nobody strays, whatever `strays` says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts: Option<Num>,
    /// Does nothing (there was a performance mode): kept so a manifest written with it still loads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<Num>,
}
fn one_lane() -> u8 { 1 }

impl World {
    pub fn validate(&self) -> Result<(), String> {
        let scale = if let Num::Value(v) = &self.scale { *v as f32 } else { 1.0 };
        WorldSize { scale, lanes: self.lanes, gap: self.gap, strays: self.strays, weave: self.weave, boss_screens: 1 }.validate()
    }
    pub fn apply(&self, game: &mut Value) -> Result<(), String> {
        if !game["world"].is_null() { return Err("the world size is already set by another enabled mod".into()); }
        let boss_screens = match &self.boss_screens { Some(v) => u8::from(v.value()? != 0.0), None => 1 };
        let wander = match &self.wander { Some(v) => v.value()?.clamp(0.0, 3.0) as f32, None => 1.0 };
        let strays = match &self.shortcuts { Some(v) if v.value()? == 0.0 => 0, _ => self.strays };
        let size = WorldSize { scale: self.scale.value()? as f32, lanes: self.lanes, gap: self.gap, strays, weave: (self.weave * wander).min(40.0), boss_screens };
        size.validate()?;
        game["world"] = serde_json::to_value(size).map_err(|e| e.to_string())?;
        Ok(())
    }
}
