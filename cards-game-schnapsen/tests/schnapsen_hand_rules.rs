use crate::common::{GameStateOptions, setup_game_state};
use cards_game::rules::GameRules;
use cards_game::state::common::{DeckState, TrumpState};
use cards_game::state::game::GameState;
use cards_game_schnapsen::common::event::GameEvent;
use cards_game_schnapsen::hand::context::HandContext;
use cards_game_schnapsen::hand::event::HandEvent;
use cards_game_schnapsen::hand::rules::SchnapsenHandRules;

mod common;

#[test]
fn test_start() {
    let mut state = setup_game_state(GameStateOptions::new(0, 2));

    let dealer = 0;
    let rng_seed = 0;
    let ctx = HandContext { dealer, rng_seed };

    let events = SchnapsenHandRules::start(&mut state, ctx).events;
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

    // Events
    assert_eq!(4, events.len());
    assert!(matches!(
        events[0],
        GameEvent::Hand(HandEvent::Started { .. })
    ));
    assert!(matches!(events[1], GameEvent::DeckShuffled { .. }));
    assert!(matches!(
        events[2],
        GameEvent::Hand(HandEvent::TrumpCardSet(_))
    ));
    assert!(matches!(events[3], GameEvent::CardsDealt { .. }));
}

mod get_player_score {
    use cards_game::card::common::Suit;
    use cards_game::state::common::{CapturedCardsState, DeclaredMarriageState};
    use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};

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

mod get_legal_moves {
    use super::*;
    use crate::common::{SetTrump, add_current_player_cards};
    use cards_game::card::common::Suit;
    use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
    use cards_game_schnapsen::common::r#move::SchnapsenMove;
    use cards_game_schnapsen::state::SchnapsenClosedStock;

    #[test]
    fn test_active_marriage() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2)
            .with_trump(SetTrump::Suit(Suit::Clubs))
            .with_active_marriage(Suit::Hearts);
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Jack),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let moves = SchnapsenHandRules::get_legal_moves(&state, current_player);
        assert_eq!(2, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(hand[0])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[2])));
    }

    #[test]
    fn test_empty_trick() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2).with_trump(SetTrump::Card(
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen),
        ));
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let moves = SchnapsenHandRules::get_legal_moves(&state, current_player);
        assert_eq!(6, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(hand[0])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[1])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[2])));
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Hearts)));
        assert!(moves.contains(&SchnapsenMove::TrumpSwap));
        assert!(moves.contains(&SchnapsenMove::CloseStock));
    }

    #[test]
    fn test_empty_trick_closed_stock() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2)
            .with_trump(SetTrump::Card(SchnapsenCard::new(
                Suit::Clubs,
                SchnapsenValue::Queen,
            )))
            .with_closed_stock(SchnapsenClosedStock {
                player: current_player,
                opponent_points: 0,
            });
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let moves = SchnapsenHandRules::get_legal_moves(&state, current_player);
        assert_eq!(4, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(hand[0])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[1])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[2])));
        assert!(moves.contains(&SchnapsenMove::Marriage(Suit::Hearts)));
    }

    #[test]
    fn test_active_trick() {
        let current_player = 0;
        let options = GameStateOptions::new(current_player, 2)
            .with_trump(SetTrump::Card(SchnapsenCard::new(
                Suit::Clubs,
                SchnapsenValue::Queen,
            )))
            .with_trick(vec![SchnapsenCard::new(
                Suit::Diamonds,
                SchnapsenValue::Queen,
            )]);
        let mut state = setup_game_state(options);

        let hand = vec![
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::King),
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
        ];
        add_current_player_cards(&mut state, hand.clone());

        let moves = SchnapsenHandRules::get_legal_moves(&state, current_player);
        assert_eq!(3, moves.len());
        assert!(moves.contains(&SchnapsenMove::Card(hand[0])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[1])));
        assert!(moves.contains(&SchnapsenMove::Card(hand[2])));
    }
}

mod play_move {
    use super::*;
    use crate::common::{SetTrump, add_current_player_cards};
    use cards_game::card::common::Suit;
    use cards_game::state::common::{ActiveMarriageState, DeclaredMarriageState, TrickState};
    use cards_game::state::player::PlayerState;
    use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
    use cards_game_schnapsen::common::event::GameEvent;
    use cards_game_schnapsen::common::r#move::SchnapsenMove;
    use cards_game_schnapsen::hand::event::HandEvent;
    use cards_game_schnapsen::hand::result::{HandOutcome, HandPlayResult};
    use cards_game_schnapsen::state::SchnapsenClosedStock;

    #[test]
    fn test_empty_trick_play_card() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let card = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen);
        add_current_player_cards(&mut state, vec![card]);

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(hand[0]))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert!(state.get_active_marriage().is_none());
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::ResetActiveMarriage)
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(hand[1]))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert!(state.get_active_marriage().is_none());
        assert_eq!(Some(player + 1), state.get_current_player_idx());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::ResetActiveMarriage)
        ));
        assert!(matches!(events[2], GameEvent::PlayerToMove(_)));
    }

    #[test]
    #[should_panic]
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

        SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(hand[2])).unwrap();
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(2, state.get_trick_cards().len());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(outcome, HandOutcome::Over { .. }));
        assert!(state.get_trick_cards().is_empty());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::TrickEnded { .. })
        ));
        assert!(matches!(
            events[2],
            GameEvent::Hand(HandEvent::Ended { .. })
        ));
    }

    #[test]
    fn test_empty_trick_close_stock() {
        let player = 0;
        let mut state = setup_game_state(GameStateOptions::new(player, 2));

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::CloseStock).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player), state.get_current_player_idx());

        // Events
        assert_eq!(1, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::ClosedStock { .. })
        ));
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::TrumpSwap).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player), state.get_current_player_idx());

        // Events
        assert_eq!(1, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::SwappedTrump { .. })
        ));
    }

    #[test]
    fn test_empty_trick_marriage_no_points() {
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player), state.get_current_player_idx());

        // Events
        assert_eq!(1, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::MarriageDeclared { .. })
        ));
    }

    #[test]
    fn test_empty_trick_marriage_no_win() {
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

        state.get_mut_current_player().unwrap().add_points(5);
        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Spades);

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player), state.get_current_player_idx());

        // Events
        assert_eq!(2, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::MarriageDeclared { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::MarriagePointsAwarded { .. })
        ));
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

        state.get_mut_current_player().unwrap().add_points(60);
        state
            .get_mut_current_player()
            .unwrap()
            .add_marriage(Suit::Spades);

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::Over { .. }));
        assert_eq!(None, state.get_current_player_idx());

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::MarriageDeclared { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::MarriagePointsAwarded { .. })
        ));
        assert!(matches!(
            events[2],
            GameEvent::Hand(HandEvent::Ended { .. })
        ));
    }

    #[test]
    fn trick_over_no_win_empty_deck() {
        let options = GameStateOptions::new(0, 2).with_deck(vec![]);
        assert_trick_over_no_win_no_draw(options);
    }

    #[test]
    fn trick_over_no_win_closed_stock() {
        let player = 0;
        let options = GameStateOptions::new(player, 2).with_closed_stock(SchnapsenClosedStock {
            player,
            opponent_points: 0,
        });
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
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

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::TrickEnded { .. })
        ));
        assert!(matches!(events[2], GameEvent::PlayerToMove(_)));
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));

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

        // Events
        assert_eq!(4, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::TrickEnded { .. })
        ));
        assert!(matches!(events[2], GameEvent::CardsDealt { .. }));
        assert!(matches!(events[3], GameEvent::PlayerToMove(_)));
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
        players[1].add_points(65);

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        match outcome {
            HandOutcome::Over {
                winner: hand_winner,
                ..
            } => assert_eq!(winner, hand_winner),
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

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::TrickEnded { .. })
        ));
        assert!(matches!(
            events[2],
            GameEvent::Hand(HandEvent::Ended { .. })
        ));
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card)).unwrap();
        match outcome {
            HandOutcome::Over {
                winner: hand_winner,
                ..
            } => assert_eq!(winner, hand_winner),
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

        // Events
        assert_eq!(3, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::CardPlayed { .. })
        ));
        assert!(matches!(
            events[1],
            GameEvent::Hand(HandEvent::TrickEnded { .. })
        ));
        assert!(matches!(
            events[2],
            GameEvent::Hand(HandEvent::Ended { .. })
        ));
    }

    #[test]
    fn test_empty_trick_swap_talon() {
        let player = 0;
        let trump_card = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ten);
        let options = GameStateOptions::new(player, 2).with_trump(SetTrump::Card(trump_card));
        let mut state = setup_game_state(options);

        let card = SchnapsenCard::new(trump_card.suit, SchnapsenValue::Jack);
        add_current_player_cards(&mut state, vec![card]);

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::TrumpSwap).unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(Some(player), state.get_current_player_idx());
        assert!(
            state
                .get_current_player()
                .unwrap()
                .get_hand()
                .contains(&trump_card)
        );
        assert_eq!(Some(&card), state.get_trump_card());

        // Events
        assert_eq!(1, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::SwappedTrump { .. })
        ));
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

        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Marriage(suit))
                .unwrap();
        assert!(matches!(outcome, HandOutcome::InProgress));
        assert_eq!(
            Some(&suit),
            ActiveMarriageState::get_active_marriage(&state)
        );
        assert_eq!(Some(player), GameState::get_current_player_idx(&state));

        // Events
        assert_eq!(1, events.len());
        assert!(matches!(
            events[0],
            GameEvent::Hand(HandEvent::MarriageDeclared { .. })
        ));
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
                .with_closed_stock(SchnapsenClosedStock {
                    player: winner,
                    opponent_points: 0,
                });

            let mut state = setup_game_state(options);

            let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
            let players = state.get_mut_players();
            players[0].add_cards_to_hand(vec![card]);

            let HandPlayResult { outcome, events } =
                SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card))
                    .unwrap();
            match outcome {
                HandOutcome::Over {
                    winner: hand_winner,
                    ..
                } => assert_eq!(player, hand_winner),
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

            // Events
            assert_eq!(3, events.len());
            assert!(matches!(
                events[0],
                GameEvent::Hand(HandEvent::CardPlayed { .. })
            ));
            assert!(matches!(
                events[1],
                GameEvent::Hand(HandEvent::TrickEnded { .. })
            ));
            assert!(matches!(
                events[2],
                GameEvent::Hand(HandEvent::Ended { .. })
            ));
        }

        #[test]
        fn closed_by_trick_loser() {
            let player = 0;
            let winner = 1;

            let options = GameStateOptions::new(player, 2)
                .with_trump(SetTrump::Suit(Suit::Diamonds))
                .with_trick(vec![SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace)])
                .with_closed_stock(SchnapsenClosedStock {
                    player,
                    opponent_points: 0,
                });

            let mut state = setup_game_state(options);

            let card = SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ten);
            let players = state.get_mut_players();
            players[0].add_cards_to_hand(vec![card]);

            let HandPlayResult { outcome, events } =
                SchnapsenHandRules::play_move(&mut state, player, SchnapsenMove::Card(card))
                    .unwrap();
            match outcome {
                HandOutcome::Over {
                    winner: hand_winner,
                    ..
                } => assert_eq!(winner, hand_winner),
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

            // Events
            assert_eq!(3, events.len());
            assert!(matches!(
                events[0],
                GameEvent::Hand(HandEvent::CardPlayed { .. })
            ));
            assert!(matches!(
                events[1],
                GameEvent::Hand(HandEvent::TrickEnded { .. })
            ));
            assert!(matches!(
                events[2],
                GameEvent::Hand(HandEvent::Ended { .. })
            ));
        }
    }
}
