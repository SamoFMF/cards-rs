use crate::card::Card;

pub trait PlayerState {
    type Card: Card;

    fn get_hand(&self) -> &[Self::Card];

    fn get_mut_hand(&mut self) -> &mut Vec<Self::Card>;

    fn add_card_to_hand(&mut self, card: Self::Card) {
        self.get_mut_hand().push(card);
    }

    fn add_cards_to_hand(&mut self, cards: Vec<Self::Card>) {
        self.get_mut_hand().extend(cards.into_iter());
    }

    fn remove_card(&mut self, card: &Self::Card) -> Option<Self::Card> {
        self.get_hand()
            .iter()
            .position(|c| c == card)
            .map(|index| self.get_mut_hand().swap_remove(index))
    }
}
