use lazy_static::lazy_static;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use eldenring::cs::GameDataMan;

lazy_static!(
    static ref USE_QUICK_ITEM: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    static ref SELECTED_SPELL_INDEX: AtomicI32 = AtomicI32::new(-1);
    static ref SELECTED_QUICK_ITEM_INDEX: AtomicI32 = AtomicI32::new(-1);
);

pub fn queue_use_quick_item() {
    USE_QUICK_ITEM.store(true, Ordering::Relaxed);
}

pub fn poll_use_quick_item() -> bool {
    USE_QUICK_ITEM.fetch_and(false, Ordering::Relaxed)
}

pub fn set_selected_spell_index(idx: i32) {
    SELECTED_SPELL_INDEX.store(idx, Ordering::Relaxed);
}

pub fn set_selected_quick_item_index(idx: i32) {
    SELECTED_QUICK_ITEM_INDEX.store(idx, Ordering::Relaxed);
}

pub fn poll_switch_spell(game_data_man: &mut GameDataMan) {
    let selected_spell_index = SELECTED_SPELL_INDEX.load(Ordering::Relaxed);
    if selected_spell_index != -1 {
        let equip_magic_data = &mut game_data_man
            .main_player_game_data
            .equipment
            .equip_magic_data;
        #[cfg(feature = "extra-memory-slots-support")]
        match expanded_memory_slots::select_spell(
            equip_magic_data.as_ptr().cast(),
            selected_spell_index,
        ) {
            SelectionResult::Applied => {}
            SelectionResult::Unavailable => {
                equip_magic_data.selected_slot = selected_spell_index;
            }
            SelectionResult::Rejected => {
                tracing::warn!(
                        "Expanded Memory Slots rejected spell index {selected_spell_index}"
                    );
            }
        }
        #[cfg(not(feature = "extra-memory-slots-support"))]
        {
            equip_magic_data.selected_slot = selected_spell_index;
        }
        SELECTED_SPELL_INDEX.store(-1, Ordering::Relaxed);
    }
}

pub fn poll_switch_item(game_data_man: &mut GameDataMan) {
    let selected_quick_item_index = SELECTED_QUICK_ITEM_INDEX.load(Ordering::Relaxed);
    if selected_quick_item_index != -1 {
        game_data_man.main_player_game_data.equipment.equip_item_data.selected_quick_slot = selected_quick_item_index;
        SELECTED_QUICK_ITEM_INDEX.store(-1, Ordering::Relaxed);
    }
}