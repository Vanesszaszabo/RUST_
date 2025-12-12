use slint::{Model, SharedString, VecModel}; // Slint UI-hoz szükséges importok
use std::rc::Rc; // Slint-hez gyakran szükséges Rc

// MODUL DEKLARÁCIÓ: Ez mondja meg a fordítónak, hogy a src/game.rs létezik
mod game;
// Importáljuk a game modul szükséges elemeit
use game::{Card, GameState, calculate_hand_value}; 

// Slint UI fájl importálása (a build.rs generálja)
slint::include_modules!(); 

// --- Segédfüggvény a UI frissítéséhez ---
fn update_ui(ui: &MainWindow, state: &GameState, dealer_is_hidden: bool, game_status: &str) {
    
    // Konvertáljuk a lapokat Slint-kompatibilis String listává
    let player_cards_model: Rc<VecModel<SharedString>> = Rc::new(VecModel::from(
        state.player_hand.iter()
            .map(|card| SharedString::from(card.rank.clone()))
            .collect::<Vec<SharedString>>()
    ));
    
    let dealer_cards_model: Rc<VecModel<SharedString>> = Rc::new(VecModel::from(
        state.dealer_hand.iter().enumerate()
            .map(|(i, card)| {
                // A Dioxus logika átvétele: ha rejtett, és ez az első lap, "?"
                if dealer_is_hidden && i == 0 {
                    SharedString::from("?")
                } else {
                    SharedString::from(card.rank.clone())
                }
            })
            .collect::<Vec<SharedString>>()
    ));

    let player_value = calculate_hand_value(&state.player_hand);
    let dealer_value = calculate_hand_value(&state.dealer_hand);

    println!("[debug] update_ui: player_cards={}, dealer_cards={}, player_value={}, dealer_value={}, game_running={}",
        state.player_hand.len(), state.dealer_hand.len(), player_value, dealer_value, state.game_running);
    
    // Slint tulajdonságok beállítása
    ui.set_player_cards(player_cards_model.into());
    ui.set_dealer_cards(dealer_cards_model.into());
    
    ui.set_player_value(player_value.to_string().into());
    ui.set_dealer_value(
        if dealer_is_hidden { 
            "?".into() 
        } else { 
            dealer_value.to_string().into() 
        }
    );

    ui.set_game_status(game_status.into());
    ui.set_game_is_running(state.game_running);
}

// --- Fő alkalmazás ---
fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // GameState tárolása Rc<slint::ModelHandle<GameState>>-ben (vagy Rc<RefCell<...>>)
    // A Slint-ben a Mutex/RefCell használata gyakori a megosztott, mutálható állapotokhoz.
    let game_state_rc = Rc::new(std::cell::RefCell::new(GameState::new()));
    let dealer_hidden_rc = Rc::new(std::cell::RefCell::new(true));
    let game_status_rc = Rc::new(std::cell::RefCell::new("Press 'New Game' to start.".to_string()));

    // Frissítés a kezdeti állapottal
    let state_ref = game_state_rc.borrow();
    let dealer_hidden = *dealer_hidden_rc.borrow();
    let game_status_ref = game_status_rc.borrow();
    update_ui(&ui, &*state_ref, dealer_hidden, &*game_status_ref);
    // drop temporary borrows so later `borrow_mut()` calls won't panic
    drop(state_ref);
    drop(game_status_ref);
    
    // --- New Game (Új Játék) Callback ---
    let ui_handle_new = ui.as_weak();
    let game_state_new = game_state_rc.clone();
    let dealer_hidden_new = dealer_hidden_rc.clone();
    let game_status_new = game_status_rc.clone();

    ui.on_new_game_clicked(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            println!("[debug] new_game callback entered");
            let ui = match ui_handle_new.upgrade() {
                Some(u) => u,
                None => return,
            };
            let mut state = game_state_new.borrow_mut();

            state.start_game();
            *dealer_hidden_new.borrow_mut() = true;
            // Ensure UI buttons reflect the running state immediately
            ui.set_game_is_running(state.game_running);

            println!("[debug] new_game: after start_game game_running={}", state.game_running);

            let start_player_value = calculate_hand_value(&state.player_hand);
            
            // Blackjack ellenőrzés
            if start_player_value == 21 {
                *game_status_new.borrow_mut() = "Blackjack! You win!".to_string();
                *dealer_hidden_new.borrow_mut() = false;
                state.game_running = false;
            } else {
                *game_status_new.borrow_mut() = "Choose: Hit or Stand".to_string();
            }

            // Sync UI running-flag after any change
            ui.set_game_is_running(state.game_running);

            let dealer_hidden = *dealer_hidden_new.borrow();
            let game_status_ref = game_status_new.borrow();
            update_ui(&ui, &*state, dealer_hidden, &*game_status_ref);
        }));

        if result.is_err() {
            // Attempt to set an error message on the UI state (best-effort)
            if let Some(u) = ui_handle_new.upgrade() {
                if let Ok(mut gs) = game_status_new.try_borrow_mut() {
                    *gs = "Internal error occurred".to_string();
                }
                // No need to panic — swallow the error to avoid aborting
            }
        }
    });

    // --- Hit (Lap) Callback ---
    let ui_handle_hit = ui.as_weak();
    let game_state_hit = game_state_rc.clone();
    let dealer_hidden_hit = dealer_hidden_rc.clone();
    let game_status_hit = game_status_rc.clone();

    ui.on_hit_clicked(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            println!("[debug] hit callback entered");
            let ui = match ui_handle_hit.upgrade() {
                Some(u) => u,
                None => return,
            };
            let mut state = game_state_hit.borrow_mut();

            if state.game_running {
                // Deal a card from the deck first, then push it to avoid simultaneous mutable borrows
                let card = state.deck.deal();
                state.player_hand.push(card);

                let new_value = calculate_hand_value(&state.player_hand);

                if new_value > 21 {
                    *game_status_hit.borrow_mut() = "Your hand exceeded 21. You lose!".to_string();
                    state.game_running = false;
                    *dealer_hidden_hit.borrow_mut() = false; // Osztó lapjának felfedése
                    ui.set_game_is_running(false);
                } else {
                    // still running — ensure UI enabled
                    ui.set_game_is_running(true);
                }

                let dealer_hidden = *dealer_hidden_hit.borrow();
                let game_status_ref = game_status_hit.borrow();
                update_ui(&ui, &*state, dealer_hidden, &*game_status_ref);
            }
        }));

        if result.is_err() {
            if let Some(u) = ui_handle_hit.upgrade() {
                if let Ok(mut gs) = game_status_hit.try_borrow_mut() {
                    *gs = "Internal error occurred".to_string();
                }
            }
        }
    });

    // --- Stand (Marad) Callback ---
    let ui_handle_stand = ui.as_weak();
    let game_state_stand = game_state_rc.clone();
    let dealer_hidden_stand = dealer_hidden_rc.clone();
    let game_status_stand = game_status_rc.clone();

    ui.on_stand_clicked(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            println!("[debug] stand callback entered");
            let ui = match ui_handle_stand.upgrade() {
                Some(u) => u,
                None => return,
            };
            let mut state = game_state_stand.borrow_mut();

            if state.game_running {
                state.game_running = false;
                *dealer_hidden_stand.borrow_mut() = false;
                ui.set_game_is_running(false);

                // Osztó köre
                state.dealer_turn_with_logic(); // A módosított logikát használjuk

                let final_player_value = calculate_hand_value(&state.player_hand);
                let final_dealer_value = calculate_hand_value(&state.dealer_hand);

                // Eredmény meghatározása
                let result_message = if final_dealer_value > 21 {
                    "Dealer busts! You win!"
                } else if final_player_value > final_dealer_value {
                    "You win!"
                } else if final_player_value < final_dealer_value {
                    "You lose!"
                } else {
                    "It's a tie!"
                };

                *game_status_stand.borrow_mut() = result_message.to_string();

                let dealer_hidden = *dealer_hidden_stand.borrow();
                let game_status_ref = game_status_stand.borrow();
                update_ui(&ui, &*state, dealer_hidden, &*game_status_ref);
            }
        }));

        if result.is_err() {
            if let Some(u) = ui_handle_stand.upgrade() {
                if let Ok(mut gs) = game_status_stand.try_borrow_mut() {
                    *gs = "Internal error occurred".to_string();
                }
            }
        }
    });

    ui.run()
}