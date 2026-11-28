//! Cross-platform persistence helpers and versioned save migration.

use crate::data::GameData;
use crate::state::{GameState, GuestState, ProgressionState, Timers};
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// Bump when the save schema changes; `migrate` upgrades older versions.
/// v1: pre-review-roadmap shape (bare-string plated dishes, no tutorial /
///     day-cycle / regulars / specialization state).
/// v2: the Phase 1-3 systems landed; new fields fill via serde defaults and
///     `PlatedDish` reads the legacy bare-string form.
pub const SAVE_VERSION: u32 = 2;
const GAME_NAME: &str = "feast_frenzy";
#[cfg(target_arch = "wasm32")]
const SAVE_KEY: &str = "feast-frenzy-save.json";
#[cfg(not(target_arch = "wasm32"))]
const SAVE_FILE_NAME: &str = "feast_frenzy.json";
#[cfg(not(target_arch = "wasm32"))]
const TEST_SAVE_PATH_ENV: &str = "feast_FRENZY_TEST_SAVE_PATH";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodFrenzySave {
    /// 0 = saves from before the version field existed.
    #[serde(default)]
    pub version: u32,
    pub game_state: GameState,
    pub progression_state: ProgressionState,
    pub guest_state: GuestState,
    pub timers: Timers,
    pub selected_station: Option<String>,
}

pub fn save_game(
    game_state: &GameState,
    progression_state: &ProgressionState,
    guest_state: &GuestState,
    timers: &Timers,
    selected_station: &Option<String>,
) -> Result<(), String> {
    let snapshot = FoodFrenzySave {
        version: SAVE_VERSION,
        game_state: game_state.clone(),
        progression_state: progression_state.clone(),
        guest_state: guest_state.clone(),
        timers: timers.clone(),
        selected_station: selected_station.clone(),
    };

    save_json(&snapshot)
}

pub fn load_game() -> Result<Option<FoodFrenzySave>, String> {
    if !save_exists() {
        return Ok(None);
    }

    let mut save = load_snapshot()?;
    validate_version(&save)?;
    migrate(&mut save);
    Ok(Some(save))
}

/// Check kitchen and recipe references before a decoded save replaces a live run.
/// Missing stations are allowed: initialization adds stations introduced since
/// the save was written. Unknown or internally inconsistent entries are not.
pub fn validate_kitchen(save: &FoodFrenzySave, data: &GameData) -> Result<(), String> {
    let known_station = |color: &str| data.dish_types.iter().any(|dish| dish.color == color);
    for (key, station) in &save.game_state.cooking_stations {
        if !known_station(key) || station.color != *key {
            return Err(format!(
                "invalid cooking station '{key}' (color '{}')",
                station.color
            ));
        }
        if !station.remaining_ms.is_finite() || station.remaining_ms < 0.0 {
            return Err(format!("station '{key}' has an invalid cooking timer"));
        }
        if station
            .dishes
            .iter()
            .any(|dish| !dish.age_ms.is_finite() || dish.age_ms < 0.0)
        {
            return Err(format!("station '{key}' has an invalid dish age"));
        }
    }
    for (label, color) in [
        ("selected station", save.selected_station.as_deref()),
        (
            "carried station",
            save.game_state.player.carried_station.as_deref(),
        ),
    ] {
        if let Some(color) = color {
            if !known_station(color) {
                return Err(format!("{label} references unknown station '{color}'"));
            }
        }
    }
    let mut recipes = std::collections::HashSet::new();
    for recipe in &save.progression_state.recipes {
        if !data.recipes.iter().any(|known| known.id == recipe.id) {
            return Err(format!("unknown saved recipe '{}'", recipe.id));
        }
        if !recipes.insert(&recipe.id) {
            return Err(format!("duplicate saved recipe '{}'", recipe.id));
        }
    }
    Ok(())
}

/// Reject broken guest references and clocks before a save replaces the live service.
pub fn validate_guests(save: &FoodFrenzySave, data: &GameData) -> Result<(), String> {
    let mut guests = std::collections::HashMap::new();
    for guest in &save.guest_state.guests {
        if guest.id.is_empty() || data.customer_type_by_id(&guest.customer_type).is_none() {
            return Err(format!("invalid guest '{}' or customer type", guest.id));
        }
        if guests.insert(&guest.id, &guest.customer_type).is_some() {
            return Err(format!("duplicate guest '{}'", guest.id));
        }
    }
    let mut customer_ids = std::collections::HashSet::new();
    let mut occupied_guests = std::collections::HashSet::new();
    let mut tables = std::collections::HashSet::new();
    for customer in &save.game_state.customers {
        if guests.get(&customer.guest_id) != Some(&&customer.customer_type) {
            return Err(format!(
                "customer {} has an invalid guest reference",
                customer.id
            ));
        }
        if !customer_ids.insert(customer.id)
            || !occupied_guests.insert(&customer.guest_id)
            || !tables.insert(customer.table_index)
        {
            return Err(format!(
                "customer {} duplicates a guest, ID, or table",
                customer.id
            ));
        }
        if customer.order.iter().any(|course| {
            !data
                .dish_types
                .iter()
                .any(|dish| dish.color == course.color)
        }) {
            return Err(format!("customer {} has an unknown course", customer.id));
        }
        if !customer.arrived_at_ms.is_finite()
            || customer.arrived_at_ms < 0.0
            || [
                customer.depart_timer_ms,
                customer.eating_ms,
                customer.waiting_ms,
            ]
            .iter()
            .any(|timer| !timer.is_finite() || *timer < 0.0)
            || customer
                .trait_alert
                .as_ref()
                .is_some_and(|alert| !alert.remaining_ms.is_finite() || alert.remaining_ms < 0.0)
        {
            return Err(format!("customer {} has an invalid timer", customer.id));
        }
    }
    Ok(())
}

/// Upgrade an older save in place. Most version gaps are absorbed by serde
/// defaults and `PlatedDish`'s legacy deserializer; anything that needs an
/// explicit fixup gets a version arm here.
pub fn migrate(save: &mut FoodFrenzySave) {
    if save.version < 2 {
        // v0/v1 saves predate the day cycle: their run effectively resumes at
        // the start of a fresh service day rather than mid-ledger.
        save.game_state.day_cycle.summary_pending = false;
        save.game_state.day_cycle.elapsed_ms = 0.0;
    }
    save.version = SAVE_VERSION;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_path() -> Result<PathBuf, String> {
    macroquad_toolkit::persistence::get_webhatchery_game_app_path(
        GAME_NAME,
        SAVE_FILE_NAME,
        Some(TEST_SAVE_PATH_ENV),
    )
    .ok_or_else(|| "Failed to resolve save directory".to_string())
}

fn save_json<T: Serialize>(value: &T) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        macroquad_toolkit::persistence::save_json_key(GAME_NAME, SAVE_KEY, value)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = save_path()?;
        macroquad_toolkit::persistence::save_json_atomic(&path, value)
            .map_err(|error| format!("Failed to write save file '{}': {error}", path.display()))
    }
}

fn load_snapshot() -> Result<FoodFrenzySave, String> {
    #[cfg(target_arch = "wasm32")]
    {
        macroquad_toolkit::persistence::load_json_key_with_legacy(
            GAME_NAME,
            SAVE_KEY,
            &[SAVE_KEY],
            validate_version,
        )
        .map(|loaded| loaded.value)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = save_path()?;
        macroquad_toolkit::persistence::load_json(&path)
            .map_err(|error| format!("Failed to read save file '{}': {error}", path.display()))
    }
}

pub fn validate_version(save: &FoodFrenzySave) -> Result<(), String> {
    if save.version > SAVE_VERSION {
        return Err(format!(
            "Save version {} is newer than supported version {SAVE_VERSION}",
            save.version
        ));
    }
    Ok(())
}

fn save_exists() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        macroquad_toolkit::persistence::json_key_exists(GAME_NAME, SAVE_KEY)
            || macroquad_toolkit::wasm_storage::storage_exists(SAVE_KEY)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(path) = save_path() {
            macroquad_toolkit::persistence::file_exists(path)
        } else {
            false
        }
    }
}
