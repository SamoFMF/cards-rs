use cards::card::common::{CommonCard, Suit};
use cards::rules::GameRules;
use cards::schnapsen::card::{SchnapsenCard, SchnapsenValue};
use cards::schnapsen::r#move::SchnapsenMove;
use cards::schnapsen::rules::trick::SchnapsenTrickRules;
use cards::schnapsen::state::SchnapsenState;
use cards::state::common::{ActiveMarriageState, CloseStockState, DeckState, TrickState, TrumpState};
use cards::state::game::GameState;
use cards::state::player::PlayerState;

enum SetTrump<C: CommonCard> {
    Card(C),
    Suit(C::Suit),
}

struct GameStateOptions {
    starting_player: usize,
    num_players: usize,
    deck: Option<Vec<SchnapsenCard>>,
    trick: Option<Vec<SchnapsenCard>>,
    trump: Option<SetTrump<SchnapsenCard>>,
    active_marriage: Option<Suit>,
    is_closed: bool,
}

impl GameStateOptions {
    fn new(starting_player: usize, num_players: usize) -> Self {
        Self {
            starting_player,
            num_players,
            deck: None,
            trick: None,
            trump: None,
            active_marriage: None,
            is_closed: false,
        }
    }

    fn with_deck(mut self, deck: Vec<SchnapsenCard>) -> Self {
        self.deck = Some(deck);
        self
    }

    fn with_trick(mut self, trick: Vec<SchnapsenCard>) -> Self {
        self.trick = Some(trick);
        self
    }

    fn with_trump(mut self, trump: SetTrump<SchnapsenCard>) -> Self {
        self.trump = Some(trump);
        self
    }

    fn with_active_marriage(mut self, active_marriage: Suit) -> Self {
        self.active_marriage = Some(active_marriage);
        self
    }

    fn with_is_closed(mut self, is_closed: bool) -> Self {
        self.is_closed = is_closed;
        self
    }
}

fn setup_game_state(options: GameStateOptions) -> SchnapsenState<SchnapsenCard> {
    let mut state = SchnapsenState::new(options.starting_player, options.num_players);

    if let Some(deck) = options.deck {
        *DeckState::get_mut_deck(&mut state) = deck;
    }

    if let Some(trick) = options.trick {
        for card in trick {
            TrickState::clear_trick(&mut state);
            TrickState::play_card(&mut state, card);
        }
    }

    if let Some(trump) = options.trump {
        match trump {
            SetTrump::Card(trump) => TrumpState::swap_trump_card(&mut state, trump),
            SetTrump::Suit(suit) => {
                TrumpState::swap_trump_card(
                    &mut state,
                    SchnapsenCard::new(suit, SchnapsenValue::Jack),
                );
                TrumpState::take_trump_card(&mut state)
            }
        };
    }

    if let Some(active_marriage) = options.active_marriage {
        ActiveMarriageState::set_active_marriage(&mut state, active_marriage);
    }

    CloseStockState::update_is_closed(&mut state, options.is_closed);

    state
}

fn add_current_player_cards(state: &mut SchnapsenState<SchnapsenCard>, hand: Vec<SchnapsenCard>) {
    let player = GameState::get_mut_current_player(state).unwrap();
    PlayerState::add_cards_to_hand(player, hand);
}

#[test]
#[should_panic(expected = "Game cannot be started at this level.")]
fn test_start() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));
    SchnapsenTrickRules::start(&mut state, 0);
}

#[test]
#[should_panic(expected = "No player score available at this level.")]
fn test_get_player_score() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));
    SchnapsenTrickRules::get_player_score(&mut state, 0);
}

#[test]
fn test_next_player() {
    let starting_player = 3;
    let num_players = 10;
    let mut state = setup_game_state(GameStateOptions::new(starting_player, num_players));
    assert_eq!(
        Some(starting_player),
        GameState::get_current_player_idx(&state)
    );

    for i in 0..(2 * num_players) {
        let next_player = SchnapsenTrickRules::next_player(&mut state);
        let expected_player = (starting_player + 1 + i) % num_players;
        assert_eq!(Some(expected_player), next_player);
        assert_eq!(next_player, GameState::get_current_player_idx(&state));
    }
}

mod get_legal_moves {
    use cards::state::common::CloseStockState;

    use super::*;

    #[test]
    fn test_no_current_player() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));
        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
            ],
        );

        GameState::set_current_player_idx(&mut state, None);
        SchnapsenTrickRules::get_legal_moves(&state, player);
    }

    #[test]
    fn test_opponent_to_move() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player + 1, 2));
        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
            ],
        );

        assert_eq!(Some(player + 1), GameState::get_current_player_idx(&state));
        SchnapsenTrickRules::get_legal_moves(&state, player);
    }

    #[test]
    fn test_empty_trick() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2).with_trump(SetTrump::Card(
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ace),
        ));
        let mut state = setup_game_state(options);

        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
            ],
        );

        // Player to move
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(9, moves.len());
        for card in PlayerState::get_hand(GameState::get_current_player(&state).unwrap()) {
            assert!(moves.contains(&SchnapsenMove::Card(*card)));
        }
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Hearts)));
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Diamonds)));
        assert!(moves.contains(&SchnapsenMove::TrumpSwap));
        assert!(moves.contains(&SchnapsenMove::CloseStock));

        // Closed stock
        CloseStockState::update_is_closed(&mut state, true);
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(8, moves.len());
        for card in PlayerState::get_hand(GameState::get_current_player(&state).unwrap()) {
            assert!(moves.contains(&SchnapsenMove::Card(*card)));
        }
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Hearts)));
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Diamonds)));
        assert!(moves.contains(&SchnapsenMove::TrumpSwap));
        assert!(!moves.contains(&SchnapsenMove::CloseStock));

        // Opponent to move
        SchnapsenTrickRules::next_player(&mut state);
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(0, moves.len());
    }

    /// When there are existing cards in the trick, but the stock is not closed, player on turn can
    /// play any card in their hand, but they cannot close stock, swap talon or play a marriage.
    #[test]
    fn test_active_trick_open_stock() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);

        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
            ],
        );

        // Player to move
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(5, moves.len());
        for card in PlayerState::get_hand(GameState::get_current_player(&state).unwrap()) {
            assert!(moves.contains(&SchnapsenMove::Card(*card)));
        }

        // Opponent to move
        SchnapsenTrickRules::next_player(&mut state);
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(0, moves.len());
    }

    /// When the stock is closed or the deck is empty, and there is already at least one (1) card
    /// in the trick, players must follow the first rule they are able to follow:
    /// 1. play a higher card of the same suit,
    /// 2. play a lower card of the same suit,
    /// 3. play a trump
    /// 4. play anything
    mod active_trick_closed_stock {
        use super::*;

        #[test]
        fn test_rule_1_closed_stock() {
            let options = GameStateOptions::new(0, 2).with_is_closed(true);
            assert_rule_1(options);
        }

        #[test]
        fn test_rule_1_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_1(options);
        }

        #[test]
        fn test_rule_2_closed_stock() {
            let options = GameStateOptions::new(0, 2).with_is_closed(true);
            assert_rule_2(options);
        }

        #[test]
        fn test_rule_2_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_2(options);
        }

        #[test]
        fn test_rule_3_closed_stock() {
            let options = GameStateOptions::new(0, 2).with_is_closed(true);
            assert_rule_3(options);
        }

        #[test]
        fn test_rule_3_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_3(options);
        }

        #[test]
        fn test_rule_4_closed_stock() {
            let options = GameStateOptions::new(0, 2).with_is_closed(true);
            assert_rule_4(options);
        }

        #[test]
        fn test_rule_4_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_4(options);
        }

        fn assert_rule_1(options: GameStateOptions) {
            let options = options
                .with_trump(SetTrump::Suit(Suit::Clubs))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::King)]);
            let current_player = options.starting_player;
            let mut state = setup_game_state(options);

            let hand = vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace),
            ];
            add_current_player_cards(&mut state, hand.clone());

            // Player to move
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&SchnapsenMove::Card(hand[3])));
            assert!(moves.contains(&SchnapsenMove::Card(hand[4])));

            // Opponent to move
            SchnapsenTrickRules::next_player(&mut state);
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(0, moves.len());
        }

        fn assert_rule_2(options: GameStateOptions) {
            let options = options
                .with_trump(SetTrump::Suit(Suit::Clubs))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::King)]);
            let current_player = options.starting_player;
            let mut state = setup_game_state(options);

            let hand = vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Queen),
            ];
            add_current_player_cards(&mut state, hand.clone());

            // Player to move
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&SchnapsenMove::Card(hand[2])));
            assert!(moves.contains(&SchnapsenMove::Card(hand[4])));

            // Opponent to move
            SchnapsenTrickRules::next_player(&mut state);
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(0, moves.len());
        }

        /// Note that this rule only applies if played card is not a trump.
        fn assert_rule_3(options: GameStateOptions) {
            let options = options
                .with_trump(SetTrump::Suit(Suit::Clubs))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::King)]);
            let current_player = options.starting_player;
            let mut state = setup_game_state(options);

            let hand = vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ten),
            ];
            add_current_player_cards(&mut state, hand.clone());

            // Player to move
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&SchnapsenMove::Card(hand[1])));
            assert!(moves.contains(&SchnapsenMove::Card(hand[4])));

            // Opponent to move
            SchnapsenTrickRules::next_player(&mut state);
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(0, moves.len());
        }

        fn assert_rule_4(options: GameStateOptions) {
            let options = options
                .with_trump(SetTrump::Suit(Suit::Clubs))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::King)]);
            let current_player = options.starting_player;
            let mut state = setup_game_state(options);

            let hand = vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ten),
            ];
            add_current_player_cards(&mut state, hand.clone());

            // Player to move
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(5, moves.len());
            for card in PlayerState::get_hand(GameState::get_current_player(&state).unwrap()) {
                assert!(moves.contains(&SchnapsenMove::Card(*card)));
            }

            // Opponent to move
            SchnapsenTrickRules::next_player(&mut state);
            let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
            assert_eq!(0, moves.len());
        }
    }

    #[test]
    fn test_get_legal_moves_active_marriage() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_active_marriage(Suit::Hearts);
        let mut state = setup_game_state(options);

        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
            ],
        );

        // Player to move
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(2, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::Queen
        ))));
        assert!(moves.contains(&SchnapsenMove::Card(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::King
        ))));

        // Closed stock
        CloseStockState::update_is_closed(&mut state, true);
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(2, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::Queen
        ))));
        assert!(moves.contains(&SchnapsenMove::Card(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::King
        ))));

        // Opponent to move
        SchnapsenTrickRules::next_player(&mut state);
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(0, moves.len());
    }
}

mod play_move {
    use cards::schnapsen::result::TrickPlayResult;

    use super::*;

    #[test]
    fn test_empty_trick_play_card() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let hand = vec![
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ten),
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(hand[0]))
                .unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert_eq!(Some(player + 1), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_empty_trick_swap_talon() {
        let player = 0;
        let trump_card = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ten);
        let options = GameStateOptions::new(player, 2).with_trump(SetTrump::Card(trump_card));
        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(trump_card.suit, SchnapsenValue::Jack);
        add_current_player_cards(&mut state, vec![card]);

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::TrumpSwap).unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert_eq!(Some(player), GameState::get_current_player_idx(&state));
        assert!(
            PlayerState::get_hand(GameState::get_current_player(&state).unwrap())
                .contains(&trump_card)
        );
        assert_eq!(Some(&card), TrumpState::get_trump_card(&state));
    }

    #[test]
    fn test_empty_trick_marriage() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let suit = Suit::Diamonds;
        let hand = vec![
            SchnapsenCard::new(suit, SchnapsenValue::Queen),
            SchnapsenCard::new(suit, SchnapsenValue::King),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(result, TrickPlayResult::Marriage));
        assert_eq!(
            Some(&suit),
            ActiveMarriageState::get_active_marriage(&state)
        );
        assert_eq!(Some(player), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_empty_trick_active_marriage_queen() {
        let player = 0;
        let suit = Suit::Diamonds;
        let options = GameStateOptions::new(player, 2).with_active_marriage(suit);
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(suit, SchnapsenValue::Queen),
            SchnapsenCard::new(suit, SchnapsenValue::King),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(hand[0]))
                .unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert!(ActiveMarriageState::get_active_marriage(&state).is_none());
        assert_eq!(Some(player + 1), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_empty_trick_active_marriage_king() {
        let player = 0;
        let suit = Suit::Diamonds;
        let options = GameStateOptions::new(player, 2).with_active_marriage(suit);
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(suit, SchnapsenValue::Queen),
            SchnapsenCard::new(suit, SchnapsenValue::King),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(hand[1]))
                .unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert!(ActiveMarriageState::get_active_marriage(&state).is_none());
        assert_eq!(Some(player + 1), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_empty_trick_active_marriage_other() {
        let player = 0;
        let suit = Suit::Diamonds;
        let options = GameStateOptions::new(player, 2).with_active_marriage(suit);
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(suit, SchnapsenValue::Queen),
            SchnapsenCard::new(suit, SchnapsenValue::King),
            SchnapsenCard::new(suit, SchnapsenValue::Ace),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(hand[2]));
        assert!(result.is_err());
        assert_eq!(
            Some(&suit),
            ActiveMarriageState::get_active_marriage(&state)
        );
        assert_eq!(Some(player), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_empty_trick_close_talon() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::CloseStock).unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert_eq!(Some(player), GameState::get_current_player_idx(&state));
    }

    #[test]
    fn test_active_trick_continue() {
        let player = 0;
        let options = GameStateOptions::new(player, 3)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);
        assert_eq!(1, TrickState::get_trick_cards(&state).len());

        let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(result, TrickPlayResult::Continue));
        assert_eq!(2, TrickState::get_trick_cards(&state).len());
    }

    #[test]
    fn test_active_trick_over() {
        let player = 0;
        let options = GameStateOptions::new(player, 2)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);
        assert_eq!(1, TrickState::get_trick_cards(&state).len());

        let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let result =
            SchnapsenTrickRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(result, TrickPlayResult::Over(_)));
        assert!(TrickState::get_trick_cards(&state).is_empty());
    }
}

#[test]
fn test_is_game_over() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));
    assert!(!SchnapsenTrickRules::is_game_over(&state));

    GameState::set_current_player_idx(&mut state, None);
    assert!(SchnapsenTrickRules::is_game_over(&state));
}
