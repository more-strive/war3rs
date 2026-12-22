//! Keep window sales tied to the selection that produced the displayed card.
use war3::game_hud::cmdbar_cards::CardCell;
use war3::script_runtime::tick_exec::PurchaseReport;
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;

/// Input can change the world selection between two HUD refreshes.
/// Use the same primary selection order as command_card::selected_face.
pub(super) fn submit(
    chain: &mut WorldEntryChain,
    plan: &[(usize, CardCell)],
    cell: usize,
    record: u32,
    seller: EntityId,
) -> Option<PurchaseReport> {
    let (_, CardCell::Sell { unit_id, .. }) = plan.iter().find(|(index, _)| *index == cell)? else {
        return None;
    };
    if *unit_id != record || chain.selection().ids().first() != Some(&seller) {
        return None;
    }
    chain.purchase_for_entity_gated(seller, record as i32)
}
