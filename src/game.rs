use rand::seq::SliceRandom;
use rand::thread_rng;

// --- Card (Lap) és Deck (Pakli) Struktúrák ---

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub rank: String,
    pub value: u32,
}

#[derive(Clone)]
pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Self {
        let ranks = vec![
            ("2", 2), ("3", 3), ("4", 4), ("5", 5), ("6", 6),
            ("7", 7), ("8", 8), ("9", 9), ("10", 10), ("J", 10),
            ("Q", 10), ("K", 10), ("A", 11),
        ];

        // Létrehozzuk az 52 lapot
        let cards: Vec<Card> = ranks.iter()
            .flat_map(|(r, v)| {
                std::iter::repeat(Card {
                    rank: r.to_string(),
                    value: *v,
                }).take(4)
            })
            .collect();

        Deck { cards }
    }

    pub fn shuffle(&mut self) {
        let mut rng = thread_rng();
        self.cards.shuffle(&mut rng);
    }

    pub fn deal(&mut self) -> Card {
        // Alapértelmezett viselkedés: a pakli nem ürül ki egy kör alatt
        self.cards.pop().unwrap() 
    }
}

// --- GameState (Játék Állapot) Struktúra ---

#[derive(Clone)]
pub struct GameState {
    pub deck: Deck,
    pub player_hand: Vec<Card>,
    pub dealer_hand: Vec<Card>,
    pub game_running: bool,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            deck: Deck::new(),
            player_hand: Vec::new(),
            dealer_hand: Vec::new(),
            game_running: false,
        }
    }
    
    pub fn start_game(&mut self) {
        self.deck = Deck::new();
        self.deck.shuffle();
        self.player_hand.clear();
        self.dealer_hand.clear();

        // Két lap a játékosnak, két lap az osztónak
        self.player_hand.push(self.deck.deal());
        self.dealer_hand.push(self.deck.deal());
        self.player_hand.push(self.deck.deal());
        self.dealer_hand.push(self.deck.deal());

        self.game_running = true;
    }

    // A Dioxus implementációból átvett "valószínűség alapú" osztó húzás
    pub fn dealer_turn_with_logic(&mut self) {
        let mut current_dealer_value = calculate_hand_value(&self.dealer_hand);

        // A dealer húz 16-ig
        while current_dealer_value < 16 {
            self.dealer_hand.push(self.deck.deal());
            current_dealer_value = calculate_hand_value(&self.dealer_hand);
        }
        
        // Valószínűség alapú húzás (ha a deck nem üres)
        let deck_size = self.deck.cards.len() as u32;
        let current_value = calculate_hand_value(&self.dealer_hand);

        if deck_size > 0 {
            // Megszámolja, hány lap okozna kiesést (bust)
            let bust_prob = self.deck.cards.iter()
                .filter(|card| current_value + card.value > 21)
                .count() as u32;

            let bust_chance = (bust_prob as f32 / deck_size as f32) * 100.0;
            
            // Ha a kiesés esélye 50% alatt van, húz egyet
            if bust_chance < 50.0 {
                self.dealer_hand.push(self.deck.deal());
            }
        }
    }
}


// --- Segédfüggvény a Kézi Érték Számításához ---

pub fn calculate_hand_value(hand: &[Card]) -> u32 {
    // Összegzi az értékeket
    let mut value = hand.iter().map(|card| card.value).sum::<u32>();
    // Megszámolja az Ászokat (A)
    let mut ace_count = hand.iter().filter(|card| card.rank == "A").count();

    // Csökkenti az Ász értékét 11-ről 1-re, ha az összeg 21 felett van
    while value > 21 && ace_count > 0 {
        value -= 10;
        ace_count -= 1;
    }

    value
}

// A `Card` struktúrát exportáljuk, de Slint-ben egy String listával fogjuk 
// reprezentálni, hogy ne kelljen `slint::SharedString`-gé konvertálni.