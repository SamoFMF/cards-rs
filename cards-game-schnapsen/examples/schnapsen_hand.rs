use std::io;
use std::io::Write;

use cards_game::card::common::Suit;
use cards_game::rules::GameRules;
use cards_game::state::common::{DeckState, TrumpState};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
use cards_game_schnapsen::common::r#move::SchnapsenMove;
use cards_game_schnapsen::hand::context::HandContext;
use cards_game_schnapsen::hand::result::HandOutcome;
use cards_game_schnapsen::hand::rules::SchnapsenHandRules;
use cards_game_schnapsen::hand::state::SchnapsenHandState;

fn parse_suit(suit: &str) -> Option<Suit> {
    match suit {
        "h" => Some(Suit::Hearts),
        "d" => Some(Suit::Diamonds),
        "s" => Some(Suit::Spades),
        "c" => Some(Suit::Clubs),
        _ => None,
    }
}

fn parse_rank(rank: &str) -> Option<SchnapsenValue> {
    match rank {
        "a" => Some(SchnapsenValue::Ace),
        "t" => Some(SchnapsenValue::Ten),
        "k" => Some(SchnapsenValue::King),
        "q" => Some(SchnapsenValue::Queen),
        "j" => Some(SchnapsenValue::Jack),
        _ => None,
    }
}

fn parse_move_input(input: &str) -> Option<SchnapsenMove<SchnapsenCard>> {
    match input {
        "cs" => Some(SchnapsenMove::CloseStock),
        "ts" => Some(SchnapsenMove::TrumpSwap),
        _ => {
            if input.len() != 2 {
                None
            } else if input.starts_with("m") {
                parse_suit(&input[1..]).map(|suit| SchnapsenMove::Marriage(suit))
            } else {
                let suit = parse_suit(&input[..1]);
                let rank = parse_rank(&input[1..]);
                suit.zip(rank)
                    .map(|(suit, rank)| SchnapsenCard::new(suit, rank))
                    .map(|card| SchnapsenMove::Card(card))
            }
        }
    }
}

fn get_user_input(prompt: &str) -> String {
    println!("{prompt}");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    println!("--- Starting Schnapsen Single Hand Example ---");

    let mut game_state = SchnapsenHandState::<SchnapsenCard>::new(0, 2);
    let ctx = HandContext {
        dealer: 1,
        rng_seed: 0,
    };
    SchnapsenHandRules::start(&mut game_state, ctx);

    println!("\nHand has started");
    println!("Initial trump card: {:?}", game_state.get_trump_card());

    loop {
        let current_player_idx = game_state.get_current_player_idx().unwrap();
        let current_player = game_state.get_current_player().unwrap();
        let player_hand = current_player.get_hand();

        println!("\nPlayer {current_player_idx}'s turn:");
        println!("Your hand:\n{player_hand:?}");

        let deck_size = game_state.get_deck().len();
        println!("Deck size: {deck_size}");

        let legal_moves = SchnapsenHandRules::get_legal_moves(&mut game_state, current_player_idx);
        println!("Legal moves:\n{legal_moves:?}");

        let played_move: SchnapsenMove<SchnapsenCard>;
        loop {
            let input = get_user_input("Enter your move: ");
            let Some(r#move) = parse_move_input(&input) else {
                println!("Failed to parse move. Please try again.");
                continue;
            };

            if legal_moves.contains(&r#move) {
                played_move = r#move;
                break;
            } else {
                println!("Invalid move. Please try again.");
            }
        }

        println!("Player {current_player_idx} attempts to play: {played_move:?}");
        let move_result =
            SchnapsenHandRules::play_move(&mut game_state, current_player_idx, played_move)
                .unwrap();

        println!("Move result: {move_result:?}");
        match move_result.outcome {
            HandOutcome::InProgress => {}
            HandOutcome::Over { winner, points } => {
                println!("Hand over.\n\tWinner: {winner}\n\tPoints: {points}");
                break;
            }
        }
    }
}
