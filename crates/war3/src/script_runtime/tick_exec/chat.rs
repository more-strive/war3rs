//! Host delivery of submitted chat to script registrations.
//!
//! E-0263 §2/§6, `FUN_6f25edc0`, supplies the source-side matching arms.
//! E-0327 B10 supplies the internal event key and the two chat string fields.
//!
//! Use the session's registration and string tables, then open a fresh chat
//! context for each matching registration and run the standard trigger path.
//!
//! The host seam uses synchronous registration order and unmodified UTF-8.
//! Original command scheduling, string normalization and slot 3 remain open.

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::{VmError, VmExit};
use crate::script_runtime::trigger_events::DispatchOutcome;
use crate::world_runtime::player_trig_geom::trigger_event::{
    EventContextExt, EVT_PLAYER_CHAT_INTERNAL,
};

use super::{native::player_slot_of, CtxSlot3, TickExecDomain, PLAYER_HANDLE_BASE};

/// Matching registrations and their execution outcomes, in registration order.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerChatReport {
    pub sender_slot: i32,
    pub matches: Vec<PlayerChatDispatch>,
}

/// One textual match, even when the trigger's own dispatch gate declines it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerChatDispatch {
    pub registration_seq: u32,
    pub trigger: i32,
    pub pattern_id: i32,
    pub outcome: DispatchOutcome,
    pub action_runs: Vec<(u32, Result<VmExit, VmError>)>,
}

/// Input or registration data rejected before any script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerChatError {
    InvalidSenderSlot(i32),
    MessageContainsNul,
    MissingMatchArguments {
        registration_seq: u32,
    },
    PatternUnavailable {
        registration_seq: u32,
        pattern_id: i32,
    },
}

impl std::fmt::Display for PlayerChatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSenderSlot(slot) => write!(f, "invalid chat sender slot {slot}"),
            Self::MessageContainsNul => write!(f, "submitted chat contains a NUL byte"),
            Self::MissingMatchArguments { registration_seq } => {
                write!(
                    f,
                    "chat registration {registration_seq} has no match arguments"
                )
            }
            Self::PatternUnavailable {
                registration_seq,
                pattern_id,
            } => {
                write!(
                    f,
                    "chat registration {registration_seq} has unavailable pattern {pattern_id}"
                )
            }
        }
    }
}

impl std::error::Error for PlayerChatError {}

impl TickExecDomain {
    /// Deliver one already-submitted message using the running session's program.
    /// An empty string yields no matches. A registration created by a callback
    /// participates in the next submission. VM errors remain on the action runs.
    pub fn emit_player_chat(
        &mut self,
        program: &CompiledProgram<'_>,
        sender_slot: i32,
        text: &str,
    ) -> Result<PlayerChatReport, PlayerChatError> {
        if PLAYER_HANDLE_BASE
            .checked_add(sender_slot)
            .and_then(player_slot_of)
            != Some(sender_slot)
        {
            return Err(PlayerChatError::InvalidSenderSlot(sender_slot));
        }
        if text.contains('\0') {
            return Err(PlayerChatError::MessageContainsNul);
        }
        let mut report = PlayerChatReport {
            sender_slot,
            matches: Vec::new(),
        };
        if text.is_empty() {
            return Ok(report);
        }

        let mut matches = Vec::new();
        for reg in self.core.registry.registrations().iter().filter(|reg| {
            reg.native.name == "TriggerRegisterPlayerChatEvent" && reg.player == Some(sender_slot)
        }) {
            let args = reg.chat.ok_or(PlayerChatError::MissingMatchArguments {
                registration_seq: reg.seq,
            })?;
            // A zero id in the existing record can mean null or symbol index 0.
            let pattern = (args.pattern_id != 0)
                .then(|| self.string_text(program.symbol_names, args.pattern_id))
                .flatten()
                .filter(|pattern| !pattern.contains('\0'))
                .ok_or(PlayerChatError::PatternUnavailable {
                    registration_seq: reg.seq,
                    pattern_id: args.pattern_id,
                })?;

            let mut ctx = EventContextExt::default();
            if ctx.forward_player_chat_0x80260(
                text,
                0,
                &pattern,
                args.pattern_id,
                args.exact_match && !pattern.is_empty(),
            ) {
                matches.push((*reg, ctx));
            }
        }

        if matches.is_empty() {
            return Ok(report);
        }
        // Preserve the string identity used by VM equality and concatenation.
        let message_id = program
            .symbol_names
            .iter()
            .position(|literal| literal == text)
            .map(|id| id as i32)
            .unwrap_or_else(|| self.core.strings.intern(text));
        for (reg, mut ctx) in matches {
            ctx.chat_string_id = message_id;
            let pattern_id = ctx.chat_string_matched_id;
            let saved_ctx =
                std::mem::replace(&mut self.core.player_trig_geom.triggers.event_ctx, ctx);
            let saved_key = self.core.ctx_event_key.replace(EVT_PLAYER_CHAT_INTERNAL);
            let saved_slot3 = std::mem::replace(&mut self.core.ctx_slot3, CtxSlot3::Undetermined);
            let saved_slot5 = self.core.ctx_slot5.take();
            let saved_source = self.core.ctx_event_source.take();

            let (outcome, action_runs) =
                self.fire_trigger(program, reg.trigger, EVT_PLAYER_CHAT_INTERNAL, true);

            self.core.ctx_event_source = saved_source;
            self.core.ctx_slot5 = saved_slot5;
            self.core.ctx_slot3 = saved_slot3;
            self.core.ctx_event_key = saved_key;
            self.core.player_trig_geom.triggers.event_ctx = saved_ctx;
            report.matches.push(PlayerChatDispatch {
                registration_seq: reg.seq,
                trigger: reg.trigger,
                pattern_id,
                outcome,
                action_runs,
            });
        }
        Ok(report)
    }
}
