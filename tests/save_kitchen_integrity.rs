//! Reject corrupt kitchen references before restoring a saved session.
use feast_frenzy::data::GameData;
use feast_frenzy::persistence::{validate_guests, validate_kitchen, FoodFrenzySave, SAVE_VERSION};
use feast_frenzy::state::{GameState, GuestState, ProgressionState, Timers};

#[test]
fn kitchen_validation_accepts_valid_and_legacy_incomplete_stations() {
    let data = GameData::load_embedded_strict().unwrap();
    let mut save = snapshot(&data);
    assert!(validate_kitchen(&save, &data).is_ok());
    save.game_state.cooking_stations.clear();
    assert!(validate_kitchen(&save, &data).is_ok());
}

#[test]
fn kitchen_validation_rejects_bad_references_and_timers() {
    let data = GameData::load_embedded_strict().unwrap();
    let save = snapshot(&data);
    let mut invalid = save.clone();
    invalid.progression_state.recipes[0].id = "missing".into();
    assert!(validate_kitchen(&invalid, &data)
        .unwrap_err()
        .contains("recipe"));
    invalid = save.clone();
    invalid
        .progression_state
        .recipes
        .push(invalid.progression_state.recipes[0].clone());
    assert!(validate_kitchen(&invalid, &data)
        .unwrap_err()
        .contains("duplicate"));
    invalid = save.clone();
    invalid
        .game_state
        .cooking_stations
        .get_mut("blue")
        .unwrap()
        .color = "red".into();
    assert!(validate_kitchen(&invalid, &data)
        .unwrap_err()
        .contains("station"));
    invalid = save.clone();
    invalid
        .game_state
        .cooking_stations
        .get_mut("blue")
        .unwrap()
        .remaining_ms = -1.0;
    assert!(validate_kitchen(&invalid, &data)
        .unwrap_err()
        .contains("timer"));
    invalid = save;
    invalid.game_state.player.carried_station = Some("missing".into());
    assert!(validate_kitchen(&invalid, &data)
        .unwrap_err()
        .contains("carried"));
}

#[test]
fn guest_validation_rejects_corrupt_references_and_clocks() {
    let data = GameData::load_embedded_strict().unwrap();
    let mut save = snapshot(&data);
    let kind = &data.customer_types[0].id;
    save.guest_state.guests.push(
        serde_json::from_value(serde_json::json!({
            "id": "guest-1", "name": "Guest", "customer_type": kind,
            "visits": 0, "feedings": 0, "processed_count": 0, "last_seen_at": 0
        }))
        .unwrap(),
    );
    save.game_state.customers.push(
        serde_json::from_value(serde_json::json!({
            "id": 1, "guest_id": "guest-1", "display_name": "Guest", "customer_type": kind,
            "satisfaction": {"blue": 0, "green": 0, "yellow": 0, "red": 0},
            "max_satisfaction": {"blue": 10, "green": 10, "yellow": 10, "red": 10},
            "deliciousness": 1, "total_satisfaction": 0, "overfed": false,
            "table_index": 0, "arrived_at_ms": 0
        }))
        .unwrap(),
    );
    assert!(validate_guests(&save, &data).is_ok());
    let mut invalid = save.clone();
    invalid.game_state.customers[0].guest_id = "missing".into();
    assert!(validate_guests(&invalid, &data).is_err());
    invalid = save.clone();
    invalid.game_state.customers[0].eating_ms = -1.0;
    assert!(validate_guests(&invalid, &data).is_err());
    invalid = save.clone();
    invalid
        .game_state
        .customers
        .push(invalid.game_state.customers[0].clone());
    assert!(validate_guests(&invalid, &data).is_err());
    invalid = save;
    invalid.guest_state.guests[0].customer_type = "unknown".into();
    assert!(validate_guests(&invalid, &data).is_err());
}

fn snapshot(data: &GameData) -> FoodFrenzySave {
    FoodFrenzySave {
        version: SAVE_VERSION,
        game_state: GameState::new(data),
        progression_state: ProgressionState::from_game_data(data),
        guest_state: GuestState::new(),
        timers: Timers::new(),
        selected_station: None,
    }
}
