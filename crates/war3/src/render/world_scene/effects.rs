//! Script point-effect placement and draw-slot lifetime (E-0313 E3).
//!
//! The script effect manager owns creation and destroy actions. The scene owns the
//! model cache and presentation slots. Attached effects and death-sequence playback
//! are separate consumers of the native effect records.

use std::collections::HashMap;

use crate::render::entity_binding::ModelTransform;
use crate::world_entities::EntityId;
use crate::world_runtime::fx_env::effect::{EffectDestroyAction, EffectManager};

use super::{InstanceDomain, SceneInstance, WorldScene};

#[derive(Default)]
pub(super) struct GroundEffects {
    by_handle: HashMap<i32, GroundEffect>,
    free_slots: Vec<usize>,
}

#[derive(Default)]
struct GroundEffect {
    slot: Option<usize>,
    destroy_clock: Option<(u32, i32)>,
}

impl WorldScene {
    /// Sync script point effects before building the frame's model and particle draws.
    pub fn sync_ground_effects(
        &mut self,
        manager: Option<&EffectManager>,
        game_ms: i32,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) {
        let stale = self
            .ground_effects
            .by_handle
            .keys()
            .copied()
            .filter(|handle| manager.is_none_or(|manager| !manager.records.contains_key(handle)))
            .collect::<Vec<_>>();
        for handle in stale {
            if let Some(effect) = self.ground_effects.by_handle.remove(&handle) {
                if let Some(slot) = effect.slot {
                    self.release_ground_effect(slot);
                }
            }
        }
        let Some(manager) = manager else { return };
        for (&handle, record) in &manager.records {
            if record.target_widget.is_some() || !record.domain.passes() {
                continue;
            }
            let Some(path) = record.path.as_deref().filter(|path| !path.is_empty()) else {
                continue;
            };
            if !self.ground_effects.by_handle.contains_key(&handle) {
                let mut effect = GroundEffect::default();
                if record.destroy_action != Some(EffectDestroyAction::ImmediateDestroy) {
                    effect.slot = self.load_ground_effect(handle, path, record.pos, &mut read);
                }
                self.ground_effects.by_handle.insert(handle, effect);
            }
            let effect = self
                .ground_effects
                .by_handle
                .get_mut(&handle)
                .expect("effect keyed");
            let Some(slot) = effect.slot else { continue };
            let expired = match record.destroy_action {
                Some(EffectDestroyAction::ImmediateDestroy) => true,
                Some(EffectDestroyAction::TimedEffectDeath { duration, .. })
                | Some(EffectDestroyAction::TimedDeathAnim { duration, .. }) => {
                    let (revision, start) = effect
                        .destroy_clock
                        .get_or_insert((record.destroy_revision, game_ms));
                    if *revision != record.destroy_revision {
                        *revision = record.destroy_revision;
                        *start = game_ms;
                    }
                    let elapsed_ms = i64::from(game_ms) - i64::from(*start);
                    duration.is_finite()
                        && duration >= 0.0
                        && elapsed_ms as f64 >= f64::from(duration) * 1000.0
                }
                _ => false,
            };
            if expired {
                effect.slot = None;
                self.release_ground_effect(slot);
            }
        }
    }

    fn load_ground_effect(
        &mut self,
        handle: i32,
        path: &str,
        position: [f32; 3],
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Option<usize> {
        // Script effects have their own handle range. Reserve the scene namespace
        // below the dynamic unit store's high bit and reject any existing key.
        let handle = u32::try_from(handle).ok()?;
        if handle >= 0x4000_0000 {
            return None;
        }
        let entity = EntityId::new(0x4000_0000 | handle);
        if self.instance_index.contains_key(&entity) {
            return None;
        }
        let [x, y, _] = position;
        let z = self.terrain_z.as_ref()?.sample(x, y)?;
        let path = match path.rsplit_once('.') {
            Some((_, ext)) if ext.eq_ignore_ascii_case("mdl") => {
                crate::render::terrain_model_load::rewrite_tail_x(path)
            }
            _ => path.to_owned(),
        };
        let model = self.ensure_model(path, None, None, false, None, read);
        let instance = SceneInstance {
            entity,
            obj_id: [0; 4],
            domain: InstanceDomain::GroundEffect,
            model: Some(model),
            transform: Some(ModelTransform {
                translation: [x, y, z],
                ..ModelTransform::identity()
            }),
            visible: true,
            script_pose: None,
            team: None,
        };
        if let Some(slot) = self.ground_effects.free_slots.pop() {
            self.instances[slot] = instance;
            self.instance_index.insert(entity, slot);
            Some(slot)
        } else {
            let slot = self.instances.len();
            self.push_instance(instance);
            Some(slot)
        }
    }

    fn release_ground_effect(&mut self, slot: usize) {
        let instance = &mut self.instances[slot];
        instance.visible = false;
        instance.model = None;
        instance.transform = None;
        self.instance_index.remove(&instance.entity);
        self.ground_effects.free_slots.push(slot);
    }
}
