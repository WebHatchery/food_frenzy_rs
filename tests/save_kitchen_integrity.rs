//! Reject corrupt kitchen references before restoring a saved session.
use feast_frenzy::data::GameData;
use feast_frenzy::persistence::{validate_kitchen, FoodFrenzySave, SAVE_VERSION};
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
