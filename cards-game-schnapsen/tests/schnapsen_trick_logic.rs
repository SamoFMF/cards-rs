use cards_game::card::common::Suit;
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
use cards_game_schnapsen::trick::SchnapsenTrickLogic;

use crate::common::{GameStateOptions, setup_game_state};

mod common;

mod get_legal_moves {
    use crate::common::{SetTrump, add_current_player_cards};
    use cards_game_schnapsen::state::SchnapsenClosedStock;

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
        let legal_moves = SchnapsenTrickLogic::get_legal_moves(player, &state);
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

        let legal_moves = SchnapsenTrickLogic::get_legal_moves(player, &state);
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

        let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
        assert_eq!(5, moves.len());
        for card in state.get_current_player().unwrap().get_hand() {
            assert!(moves.contains(card));
        }
    }

    /// When there are existing cards in the trick, but the stock is not closed, player on turn can
    /// play any card in their hand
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

        let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
        assert_eq!(5, moves.len());
        for card in state.get_current_player().unwrap().get_hand() {
            assert!(moves.contains(card));
        }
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
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Queen),
                SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten),
                SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace),
            ];
            add_current_player_cards(&mut state, hand.clone());

            let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&hand[3]));
            assert!(moves.contains(&hand[4]));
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

            let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&hand[2]));
            assert!(moves.contains(&hand[4]));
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

            let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
            assert_eq!(2, moves.len());
            assert!(moves.contains(&hand[1]));
            assert!(moves.contains(&hand[4]));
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

            let moves = SchnapsenTrickLogic::get_legal_moves(current_player, &state);
            assert_eq!(5, moves.len());
            for card in state.get_current_player().unwrap().get_hand() {
                assert!(moves.contains(card));
            }
        }
    }
}
