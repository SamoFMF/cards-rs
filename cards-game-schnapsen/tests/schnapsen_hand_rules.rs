use cards_game::rules::GameRules;
use cards_game::state::common::{DeckState, TrumpState};
use cards_game::state::game::GameState;
use cards_game_schnapsen::rules::hand::SchnapsenHandRules;

use crate::common::{GameStateOptions, setup_game_state};

mod common;

#[test]
fn test_start() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));

    let dealer = 0;
    SchnapsenHandRules::start(&mut state, dealer);
    assert_eq!(9, state.get_deck().len()); // 20 - player hands - trump card
    assert!(
        state
            .get_players()
            .iter()
            .map(|player| player.hand.len())
            .all(|x| x == 5)
    );
    assert!(state.get_trump_card().is_some());
    assert_eq!(
        state.get_trump_card().map(|card| &card.suit),
        Some(state.get_trump_suit())
    );
    assert_eq!(Some(dealer + 1), state.get_current_player_idx());
}

mod get_player_score {
    use cards_game::card::common::Suit;
    use cards_game::state::common::{CapturedCardsState, DeclaredMarriageState};
    use cards_game_schnapsen::card::{SchnapsenCard, SchnapsenValue};

    use crate::common::SetTrump;

    use super::*;

    #[test]
    fn no_captured_cards() {
        let state = setup_game_state(GameStateOptions::new(0, 2));
        assert_eq!(
            0,
            SchnapsenHandRules::get_player_score(&state, state.get_current_player_idx().unwrap())
        );
    }

    #[test]
    fn captured_cards() {
        let mut state = setup_game_state(GameStateOptions::new(0, 2));
        let player = state.get_mut_current_player().unwrap();
        let captured_cards = vec![
            SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace), // 11
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack), // 2
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ten), // 10
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen), // 3
            SchnapsenCard::new(Suit::Spades, SchnapsenValue::King), // 4
        ];
        player.get_mut_captured_cards().extend(captured_cards);

        assert_eq!(
            30,
            SchnapsenHandRules::get_player_score(&state, state.get_current_player_idx().unwrap())
        );
    }

    #[test]
    fn no_captured_cards_marriage() {
        let mut state = setup_game_state(GameStateOptions::new(0, 2));
        let player = state.get_mut_current_player().unwrap();
        player.add_marriage(Suit::Clubs);
        player.add_marriage(Suit::Hearts);
        player.add_marriage(Suit::Diamonds);
        player.add_marriage(Suit::Spades);

        assert_eq!(
            0,
            SchnapsenHandRules::get_player_score(&state, state.get_current_player_idx().unwrap())
        );
    }

    #[test]
    fn captured_cards_marriage() {
        let player = 0;
        let options = GameStateOptions::new(player, 2).with_trump(SetTrump::Suit(Suit::Hearts));
        let mut state = setup_game_state(options);
        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Clubs);
        assert_eq!(0, SchnapsenHandRules::get_player_score(&state, player));

        state
            .get_mut_current_player()
            .unwrap()
            .add_captured_cards(vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ten)]);
        assert_eq!(30, SchnapsenHandRules::get_player_score(&state, player));

        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Hearts);
        assert_eq!(70, SchnapsenHandRules::get_player_score(&state, player));

        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Diamonds);
        assert_eq!(90, SchnapsenHandRules::get_player_score(&state, player));

        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Spades);
        assert_eq!(110, SchnapsenHandRules::get_player_score(&state, player));
    }
}

mod play_move {
    use cards_game::card::common::Suit;
    use cards_game::state::common::{CapturedCardsState, DeclaredMarriageState};
    use cards_game::state::player::PlayerState;
    use cards_game_schnapsen::card::{SchnapsenCard, SchnapsenValue};
    use cards_game_schnapsen::r#move::SchnapsenMove;
    use cards_game_schnapsen::result::HandPlayResult;
    use cards_game_schnapsen::state::SchnapsenClosedStock;

    use crate::common::{SetTrump, add_current_player_cards};

    use super::*;

    #[test]
    fn test_empty_trick_play_card() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let card = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(result, HandPlayResult::Continue));
        assert_eq!(Some(player + 1), state.get_current_player_idx());
    }

    #[test]
    fn test_empty_trick_close_stock() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::CloseStock).unwrap();
        assert!(matches!(result, HandPlayResult::Continue));
        assert_eq!(Some(player), state.get_current_player_idx());
    }

    #[test]
    fn test_empty_trick_swap_trump() {
        let player = 0;
        let options = GameStateOptions::new(player, 2).with_trump(SetTrump::Card(
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ten),
        ));
        let mut state = setup_game_state(options);

        add_current_player_cards(
            &mut state,
            vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack)],
        );

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::TrumpSwap).unwrap();
        assert!(matches!(result, HandPlayResult::Continue));
        assert_eq!(Some(player), state.get_current_player_idx());
    }

    #[test]
    fn test_empty_trick_marriage_no_win() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let suit = Suit::Clubs;
        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(suit, SchnapsenValue::Queen),
                SchnapsenCard::new(suit, SchnapsenValue::King),
            ],
        );

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(result, HandPlayResult::Continue));
        assert_eq!(Some(player), state.get_current_player_idx());
    }

    #[test]
    fn test_empty_trick_marriage_win() {
        let player = 0;
        let options = GameStateOptions::new(player, 2).with_trump(SetTrump::Card(
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ten),
        ));
        let mut state = setup_game_state(options);

        let suit = Suit::Clubs;
        add_current_player_cards(
            &mut state,
            vec![
                SchnapsenCard::new(suit, SchnapsenValue::Queen),
                SchnapsenCard::new(suit, SchnapsenValue::King),
            ],
        );
        state
            .get_mut_current_player()
            .unwrap()
            .add_captured_cards(vec![
                SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
                SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace),
            ]);
        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Spades);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        match result {
            HandPlayResult::Over(winner) => assert_eq!(player, winner),
            _ => assert!(false),
        }
        assert_eq!(None, state.get_current_player_idx());
    }

    #[test]
    fn trick_over_no_win_empty_deck() {
        let options = GameStateOptions::new(0, 2).with_deck(vec![]);
        assert_trick_over_no_win_no_draw(options);
    }

    #[test]
    fn trick_over_no_win_closed_stock() {
        let player = 0;
        let options =
            GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock { player });
        assert_trick_over_no_win_no_draw(options);
    }

    fn assert_trick_over_no_win_no_draw(options: GameStateOptions) {
        let player = options.starting_player;
        let num_players = options.num_players;
        let options =
            options.with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
        let players = state.get_mut_players();
        players[0].add_cards_to_hand(vec![
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
            card,
        ]);
        players[1].add_cards_to_hand(vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ace)]);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(result, HandPlayResult::Continue));
        assert_eq!(
            Some((player + 1) % num_players),
            state.get_current_player_idx()
        );
        assert!(
            state
                .get_players()
                .iter()
                .map(|player| player.get_hand().len())
                .all(|count| count == 1)
        );
    }

    #[test]
    fn trick_over_no_win_draw() {
        let expected_draw = (
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Jack),
        );
        let options = GameStateOptions::new(0, 2).with_deck(vec![expected_draw.0, expected_draw.1]);
        assert_trick_over_no_win(options, expected_draw);
    }

    #[test]
    fn trick_over_no_win_draw_last_cards() {
        let expected_draw = (
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Jack),
        );
        let options = GameStateOptions::new(0, 2)
            .with_deck(vec![expected_draw.1])
            .with_trump(SetTrump::Card(expected_draw.0));
        assert_trick_over_no_win(options, expected_draw);
    }

    fn assert_trick_over_no_win(
        options: GameStateOptions,
        expected_draw: (SchnapsenCard, SchnapsenCard),
    ) {
        let options =
            options.with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);
        let player = options.starting_player;
        let winner = (player + options.num_players - 1) % options.num_players;

        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
        let players = state.get_mut_players();
        players[0].add_cards_to_hand(vec![
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
            card,
        ]);
        players[1].add_cards_to_hand(vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ace)]);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(result, HandPlayResult::Continue));

        assert_eq!(Some(winner), state.get_current_player_idx());
        assert!(
            state
                .get_players()
                .iter()
                .map(|player| player.get_hand().len())
                .all(|count| count == 2)
        );
        assert!(
            state.get_players()[player]
                .get_hand()
                .contains(&expected_draw.0)
        );
        assert!(
            state.get_players()[winner]
                .get_hand()
                .contains(&expected_draw.1)
        );
    }

    #[test]
    fn trick_over_win_points() {
        let player = 0;
        let winner = 1;

        let options = GameStateOptions::new(player, 2)
            .with_trump(SetTrump::Suit(Suit::Diamonds))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);

        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
        let players = state.get_mut_players();
        players[0].add_cards_to_hand(vec![
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace),
            card,
        ]);
        players[1].add_cards_to_hand(vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Ace)]);
        players[1].add_marriage(Suit::Diamonds);
        players[1].add_marriage(Suit::Clubs);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        match result {
            HandPlayResult::Over(hand_winner) => assert_eq!(winner, hand_winner),
            _ => assert!(false),
        }
        assert_eq!(None, state.get_current_player_idx());
        assert!(
            state
                .get_players()
                .iter()
                .map(|player| player.get_hand().len())
                .all(|count| count == 1)
        );
    }

    #[test]
    fn trick_over_win_last_trick() {
        let player = 0;
        let winner = 1;

        let options = GameStateOptions::new(player, 2)
            .with_trump(SetTrump::Suit(Suit::Diamonds))
            .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)]);

        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
        let players = state.get_mut_players();
        players[0].add_cards_to_hand(vec![card]);

        let result =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        match result {
            HandPlayResult::Over(hand_winner) => assert_eq!(winner, hand_winner),
            _ => assert!(false),
        }
        assert_eq!(None, state.get_current_player_idx());
        assert!(
            state
                .get_players()
                .iter()
                .map(|player| player.get_hand().len())
                .all(|count| count == 0)
        );
    }

    mod trick_over_win_last_trick_closed_stock {
        use super::*;

        #[test]
        fn closed_by_trick_winner() {
            let player = 0;
            let winner = 1;

            let options = GameStateOptions::new(player, 2)
                .with_trump(SetTrump::Suit(Suit::Diamonds))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)])
                .with_closed_stock(SchnapsenClosedStock { player: winner });

            let mut state = setup_game_state(options);

            let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
            let players = state.get_mut_players();
            players[0].add_cards_to_hand(vec![card]);

            let result =
                SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card))
                    .unwrap();
            match result {
                HandPlayResult::Over(hand_winner) => assert_eq!(player, hand_winner),
                _ => assert!(false),
            }
            assert_eq!(None, state.get_current_player_idx());
            assert!(
                state
                    .get_players()
                    .iter()
                    .map(|player| player.get_hand().len())
                    .all(|count| count == 0)
            );
        }

        #[test]
        fn closed_by_trick_loser() {
            let player = 0;
            let winner = 1;

            let options = GameStateOptions::new(player, 2)
                .with_trump(SetTrump::Suit(Suit::Diamonds))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)])
                .with_closed_stock(SchnapsenClosedStock { player });

            let mut state = setup_game_state(options);

            let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
            let players = state.get_mut_players();
            players[0].add_cards_to_hand(vec![card]);

            let result =
                SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card))
                    .unwrap();
            match result {
                HandPlayResult::Over(hand_winner) => assert_eq!(winner, hand_winner),
                _ => assert!(false),
            }
            assert_eq!(None, state.get_current_player_idx());
            assert!(
                state
                    .get_players()
                    .iter()
                    .map(|player| player.get_hand().len())
                    .all(|count| count == 0)
            );
        }
    }
}
