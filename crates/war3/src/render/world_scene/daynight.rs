//! E-0313 normal world frame DNC sprites and their explicit sequence time.

use crate::math::cvtt::cvttss2si_i32;
use crate::model::{self, MdlxModel};
use crate::render::anima::{SeqTime, Skeleton};
use crate::render::anima_seqclock::{wrap_core, SequenceSpan};
use crate::render::model_lights::evaluate_light_band_in_sequence;
use crate::render::model_shading::EngineLight;
use crate::render::terrain_model_load::{extension_probe, rewrite_tail_x};
use crate::world_runtime::fx_env::daynight::{DayNightState, LightModelSlot};

use super::{read_world_asset, world_display_sequence, WorldScene};

#[derive(Default)]
pub(super) struct DayNightLights {
    terrain: Option<LightSprite>,
    units: Option<LightSprite>,
}

struct LightSprite {
    request: (u32, u32, String),
    model: Result<LightModel, String>,
}

struct LightModel {
    model: MdlxModel,
    skeleton: Skeleton,
    sequence: usize,
    span: Option<SequenceSpan>,
    lights: Vec<EngineLight>,
    last_time: Option<i64>,
}

impl LightModel {
    fn load(
        path: &str,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Result<Self, String> {
        let source = match extension_probe(path) {
            0 => rewrite_tail_x(path),
            1 => path.to_owned(),
            _ => return Err(format!("unsupported DNC model extension: {path}")),
        };
        let bytes = read(&source).map_err(|error| format!("{source}: {error}"))?;
        let model = model::parse(&bytes).map_err(|error| format!("{source}: {error}"))?;
        let sequence = world_display_sequence(&model.sequences).unwrap_or(0);
        let span = model
            .sequences
            .get(sequence)
            .map(SequenceSpan::from_sequence);
        let skeleton = Skeleton::build(&model);
        let lights = model
            .lights
            .iter()
            .map(|light| EngineLight::from_lite(light, [0.0; 3], true))
            .collect();
        Ok(Self {
            model,
            skeleton,
            sequence,
            span,
            lights,
            last_time: None,
        })
    }

    fn update(&mut self, phase_ms: i64) {
        let time = self.span.map_or(0, |span| {
            i64::from(span.start_ms) + wrap_core(span, phase_ms, true).0
        });
        if self.last_time == Some(time) {
            return;
        }
        self.last_time = Some(time);
        let time = SeqTime {
            seq: self.sequence,
            t_abs: time,
            global_durs: self.skeleton.global_sequences(),
            global_times: &[],
        };
        let world = self.skeleton.evaluate_in_sequence(&time);
        let samples = evaluate_light_band_in_sequence(&self.model, &self.skeleton, &world, &time);
        for (sample, light) in samples.iter().zip(&mut self.lights) {
            sample.update_engine_light(light);
        }
    }
}

fn sync_slot(
    sprite: &mut Option<LightSprite>,
    slot: Option<&LightModelSlot>,
    phase_ms: i64,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) {
    let Some(slot) = slot else {
        *sprite = None;
        return;
    };
    if !sprite.as_ref().is_some_and(|sprite| {
        let (id, loads, path) = &sprite.request;
        *id == slot.object_id && *loads == slot.load_requests && *path == slot.path
    }) {
        *sprite = Some(LightSprite {
            request: (slot.object_id, slot.load_requests, slot.path.clone()),
            model: LightModel::load(&slot.path, read),
        });
    }
    if let Some(Ok(model)) = sprite.as_mut().map(|sprite| &mut sprite.model) {
        model.update(phase_ms);
    }
}

fn slot_lights(sprite: Option<&LightSprite>) -> Option<&[EngineLight]> {
    Some(sprite?.model.as_ref().ok()?.lights.as_slice())
}

impl WorldScene {
    /// Refresh both prepared DNC sprites from the post-script frame state.
    pub fn sync_daynight_lights(
        &mut self,
        state: &DayNightState,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) {
        let phase_ms = i64::from(cvttss2si_i32(state.read_light_day_blend() * 1000.0));
        let mut read = |path: &str| read_world_asset(self.map_assets.as_mut(), &mut read, path);
        sync_slot(
            &mut self.daynight_lights.terrain,
            state.light.day_slot.as_ref(),
            phase_ms,
            &mut read,
        );
        sync_slot(
            &mut self.daynight_lights.units,
            state.light.night_slot.as_ref(),
            phase_ms,
            &mut read,
        );
    }

    /// Terrain DNC sprite (+0x338), frame light group 1.
    pub fn terrain_lights(&self) -> Option<&[EngineLight]> {
        slot_lights(self.daynight_lights.terrain.as_ref())
    }

    /// Unit DNC sprite (+0x33c), frame light group 2.
    pub fn unit_lights(&self) -> Option<&[EngineLight]> {
        slot_lights(self.daynight_lights.units.as_ref())
    }

    /// Load errors from the current requests, retained until the slot changes.
    pub fn daynight_light_errors(&self) -> impl Iterator<Item = &str> {
        [
            self.daynight_lights.terrain.as_ref(),
            self.daynight_lights.units.as_ref(),
        ]
        .into_iter()
        .flatten()
        .filter_map(|sprite| sprite.model.as_ref().err().map(String::as_str))
    }
}
