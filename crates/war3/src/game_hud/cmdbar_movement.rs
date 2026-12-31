//! Installed profiles for built-in unit commands (E-0310).

use crate::objability::AbilityCardFields;
use crate::objtxt::parse_txt_object_table;
use crate::world_runtime::unit_orders::{ORDER_ATTACK, ORDER_HOLD, ORDER_MOVE, ORDER_STOP};

use super::{cmdbar_cards::CardCell, HudRuntime, TexturePresence};

impl HudRuntime {
    pub(super) fn load_builtin_commands(&mut self) -> Vec<(usize, CardCell)> {
        let Some(func) = self
            .read_bytes(r"Units\CommandFunc.txt")
            .ok()
            .and_then(|bytes| parse_txt_object_table(&bytes).ok())
        else {
            return Vec::new();
        };
        let strings = self
            .read_bytes(r"Units\CommandStrings.txt")
            .ok()
            .and_then(|bytes| parse_txt_object_table(&bytes).ok());
        [
            ("CmdMove", ORDER_MOVE),
            ("CmdStop", ORDER_STOP),
            ("CmdHoldPos", ORDER_HOLD),
            ("CmdAttack", ORDER_ATTACK),
        ]
        .into_iter()
        .filter_map(|(name, order_id)| {
            let (column, row) = func.get(name, "Buttonpos")?.split_once(',')?;
            let button = Some((column.trim().parse().ok()?, row.trim().parse().ok()?));
            let cell = AbilityCardFields {
                button,
                ..Default::default()
            }
            .cell()?;
            let art = func
                .art(name)
                .and_then(|key| match self.probe_texture_presence(key) {
                    TexturePresence::Direct => Some(key.to_owned()),
                    TexturePresence::Resolved(path) => Some(path),
                    TexturePresence::Missing => None,
                });
            let hotkey = strings
                .as_ref()
                .and_then(|table| table.get(name, "Hotkey"))
                .and_then(|value| match value.trim().as_bytes() {
                    [key] if key.is_ascii_alphanumeric() => Some(*key),
                    _ => None,
                });
            Some((
                cell,
                CardCell::Builtin {
                    name,
                    order_id,
                    art,
                    hotkey,
                },
            ))
        })
        .collect()
    }
}
