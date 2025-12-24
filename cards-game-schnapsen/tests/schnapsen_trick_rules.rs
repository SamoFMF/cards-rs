use cards_game::card::common::Suit;
use cards_game::rules::GameRules;
use cards_game::state::common::{ActiveMarriageState, TrickState};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
use cards_game_schnapsen::common::event::GameEvent;
use cards_game_schnapsen::trick::context::TrickContext;
use cards_game_schnapsen::trick::event::TrickEvent;
use cards_game_schnapsen::trick::rules::SchnapsenTrickRules;

use crate::common::{GameStateOptions, setup_game_state};

mod common;

#[test]
fn test_start() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));
    let ctx = TrickContext { leader: 0 };
    let events = SchnapsenTrickRules::start(&mut state, ctx).events;
    assert_eq!(2, events.len());
    assert!(matches!(
        events[0],
        GameEvent::Trick(TrickEvent::Started { .. })
    ));
    assert!(matches!(events[1], GameEvent::PlayerToMove(_)));
    assert!(state.get_trick_cards().is_empty());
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
    use crate::common::{SetTrump, add_current_player_cards};
    use cards_game::state::common::CloseStockState;
    use cards_game_schnapsen::state::SchnapsenClosedStock;
    use cards_game_schnapsen::trick::r#move::TrickMove;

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
        let legal_moves = SchnapsenTrickRules::get_legal_moves(&state, player);
        assert!(legal_moves.is_empty());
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
        let legal_moves = SchnapsenTrickRules::get_legal_moves(&state, player);
        assert!(legal_moves.is_empty());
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
        assert_eq!(5, moves.len());
        for card in PlayerState::get_hand(GameState::get_current_player(&state).unwrap()) {
            assert!(moves.contains(&TrickMove(*card)));
        }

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
            assert!(moves.contains(&TrickMove(*card)));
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
            let player = 0;
            let options =
                GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock {
                    player,
                    opponent_points: 0,
                });
            assert_rule_1(options);
        }

        #[test]
        fn test_rule_1_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_1(options);
        }

        #[test]
        fn test_rule_2_closed_stock() {
            let player = 0;
            let options =
                GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock {
                    player,
                    opponent_points: 0,
                });
            assert_rule_2(options);
        }

        #[test]
        fn test_rule_2_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_2(options);
        }

        #[test]
        fn test_rule_3_closed_stock() {
            let player = 0;
            let options =
                GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock {
                    player,
                    opponent_points: 0,
                });
            assert_rule_3(options);
        }

        #[test]
        fn test_rule_3_empty_deck() {
            let options = GameStateOptions::new(0, 2).with_deck(vec![]);
            assert_rule_3(options);
        }

        #[test]
        fn test_rule_4_closed_stock() {
            let player = 0;
            let options =
                GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock {
                    player,
                    opponent_points: 0,
                });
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
            assert!(moves.contains(&TrickMove(hand[3])));
            assert!(moves.contains(&TrickMove(hand[4])));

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
            assert!(moves.contains(&TrickMove(hand[2])));
            assert!(moves.contains(&TrickMove(hand[4])));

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
            assert!(moves.contains(&TrickMove(hand[1])));
            assert!(moves.contains(&TrickMove(hand[4])));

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
                assert!(moves.contains(&TrickMove(*card)));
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
        assert!(moves.contains(&TrickMove(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::Queen
        ))));
        assert!(moves.contains(&TrickMove(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::King
        ))));

        // Closed stock
        CloseStockState::close_stock(
            &mut state,
            SchnapsenClosedStock {
                player: current_player,
                opponent_points: 0,
            },
        );
        let moves = SchnapsenTrickRules::get_legal_moves(&state, current_player);
        assert_eq!(2, moves.len());
        assert!(moves.contains(&TrickMove(SchnapsenCard::new(
            Suit::Hearts,
            SchnapsenValue::Queen
        ))));
        assert!(moves.contains(&TrickMove(SchnapsenCard::new(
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
    use crate::common::{SetTrump, add_current_player_cards};
    use cards_game_schnapsen::trick::r#move::TrickMove;
    use cards_game_schnapsen::trick::result::{TrickOutcome, TrickPlayResult};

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

        let TrickPlayResult { outcome, events } =
            SchnapsenTrickRules::play_move(&mut state, player, TrickMove(hand[0])).unwrap();
        assert!(matches!(outcome, TrickOutcome::InProgress));
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Trick(TrickEvent::CardPlayed { .. })
        ));
        assert!(matches!(events[1], GameEvent::PlayerToMove(_)));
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

        let TrickPlayResult { outcome, events } =
            SchnapsenTrickRules::play_move(&mut state, player, TrickMove(hand[0])).unwrap();
        assert!(matches!(outcome, TrickOutcome::InProgress));
        assert!(state.get_active_marriage().is_none());
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Trick(TrickEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Trick(TrickEvent::ResetActiveMarriage)
        ));
        assert!(matches!(events[2], GameEvent::PlayerToMove(_)));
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

        let TrickPlayResult { outcome, events } =
            SchnapsenTrickRules::play_move(&mut state, player, TrickMove(hand[1])).unwrap();
        assert!(matches!(outcome, TrickOutcome::InProgress));
        assert!(state.get_active_marriage().is_none());
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Trick(TrickEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Trick(TrickEvent::ResetActiveMarriage)
        ));
        assert!(matches!(events[2], GameEvent::PlayerToMove(_)));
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

        let result = SchnapsenTrickRules::play_move(&mut state, player, TrickMove(hand[2]));
        assert!(result.is_err());
        assert_eq!(Some(&suit), state.get_active_marriage());
        assert_eq!(Some(player), state.get_current_player_idx());
    }

    #[test]
    fn test_active_trick_continue() {
        let player = 0;
        let options = GameStateOptions::new(player, 3)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);
        assert_eq!(1, state.get_trick_cards().len());

        let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let TrickPlayResult { outcome, events } =
            SchnapsenTrickRules::play_move(&mut state, player, TrickMove(card)).unwrap();
        assert!(matches!(outcome, TrickOutcome::InProgress));
        assert_eq!(2, state.get_trick_cards().len());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Trick(TrickEvent::CardPlayed { .. })
        ));
        assert!(matches!(events[1], GameEvent::PlayerToMove(_)));
    }

    #[test]
    fn test_active_trick_over() {
        let player = 0;
        let options = GameStateOptions::new(player, 2)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);
        assert_eq!(1, state.get_trick_cards().len());

        let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let TrickPlayResult { outcome, events } =
            SchnapsenTrickRules::play_move(&mut state, player, TrickMove(card)).unwrap();
        assert!(matches!(outcome, TrickOutcome::Over { .. }));
        assert!(state.get_trick_cards().is_empty());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Trick(TrickEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Trick(TrickEvent::Ended { .. })
        ));
    }
}

#[test]
fn test_is_game_over() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));
    assert!(!SchnapsenTrickRules::is_game_over(&state));

    GameState::set_current_player_idx(&mut state, None);
    assert!(SchnapsenTrickRules::is_game_over(&state));
}
