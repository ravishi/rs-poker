"""
Python bindings for rs-poker: Fast poker hand evaluation and equity calculation.

This module provides high-performance poker utilities implemented in Rust,
including card and hand representations, and Monte Carlo equity calculations
for Texas Hold'em.
"""

from enum import IntEnum
from typing import List, Tuple

class Suit(IntEnum):
    """
    Card suit enumeration.

    Represents one of the four suits in a standard deck of cards.
    """
    Spade = 0
    Club = 1
    Heart = 2
    Diamond = 3

    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...

class Value(IntEnum):
    """
    Card value enumeration.

    Represents the rank/value of a card from Two (2) to Ace.
    """
    Two = 0
    Three = 1
    Four = 2
    Five = 3
    Six = 4
    Seven = 5
    Eight = 6
    Nine = 7
    Ten = 8
    Jack = 9
    Queen = 10
    King = 11
    Ace = 12

    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...

class Card:
    """
    A playing card with a value and suit.

    Examples:
        >>> card = Card(Value.Ace, Suit.Spade)
        >>> card = Card.from_str("As")
    """

    def __init__(self, value: Value, suit: Suit) -> None:
        """
        Create a new card with the given value and suit.

        Args:
            value: The card's value (Two through Ace)
            suit: The card's suit (Spade, Club, Heart, Diamond)
        """
        ...

    @staticmethod
    def from_str(s: str) -> Card:
        """
        Create a card from a string representation.

        Args:
            s: String in format "Vs" where V is value (2-9,T,J,Q,K,A)
               and s is suit (s,c,h,d)
               Examples: "As" (Ace of Spades), "Kh" (King of Hearts),
                        "2c" (Two of Clubs)

        Returns:
            A new Card instance

        Raises:
            ValueError: If the string format is invalid
        """
        ...

    @property
    def value(self) -> Value:
        """Get the card's value."""
        ...

    @property
    def suit(self) -> Suit:
        """Get the card's suit."""
        ...

    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

class Hand:
    """
    A collection of cards representing a poker hand.

    Can contain 0-7 cards. Used for both hole cards and combined
    hole+board cards.

    Examples:
        >>> hand = Hand()
        >>> hand = Hand.from_str("AsKs")
        >>> hand = Hand.from_cards([Card.from_str("As"), Card.from_str("Ks")])
    """

    def __init__(self) -> None:
        """Create a new empty hand."""
        ...

    @staticmethod
    def from_str(s: str) -> Hand:
        """
        Create a hand from a string representation.

        Args:
            s: String of cards, each card is 2 characters (value + suit)
               Example: "AsKh" for Ace of Spades and King of Hearts

        Returns:
            A new Hand instance

        Raises:
            ValueError: If the string format is invalid
        """
        ...

    @staticmethod
    def from_cards(cards: List[Card]) -> Hand:
        """
        Create a hand from a list of Card objects.

        Args:
            cards: List of Card instances

        Returns:
            A new Hand instance containing the given cards
        """
        ...

    def insert(self, card: Card) -> bool:
        """
        Add a card to the hand.

        Args:
            card: The Card to insert

        Returns:
            True if the card was inserted, False if it was already present
        """
        ...

    def remove(self, card: Card) -> bool:
        """
        Remove a card from the hand.

        Args:
            card: The Card to remove

        Returns:
            True if the card was removed, False if it wasn't present
        """
        ...

    def contains(self, card: Card) -> bool:
        """
        Check if the hand contains a specific card.

        Args:
            card: The Card to check for

        Returns:
            True if the hand contains the card, False otherwise
        """
        ...

    def is_empty(self) -> bool:
        """
        Check if the hand is empty.

        Returns:
            True if the hand has no cards, False otherwise
        """
        ...

    def clear(self) -> None:
        """Remove all cards from the hand."""
        ...

    def cards(self) -> List[Card]:
        """
        Get all cards in the hand as a list.

        Returns:
            List of Card objects in the hand
        """
        ...

    def __len__(self) -> int:
        """Get the number of cards in the hand."""
        ...

    def __repr__(self) -> str: ...
    def __str__(self) -> str: ...

class MonteCarloGame:
    """
    Monte Carlo simulator for poker hand equity calculation.

    This class simulates poker games to estimate the equity (win probability)
    of each hand. It's particularly useful for Texas Hold'em equity calculations.

    Examples:
        >>> # Hero with AsKs vs 2 villains, flop is AhQdJs
        >>> sim = MonteCarloGame.from_strings(["AsKsAhQdJs", "AhQdJs", "AhQdJs"])
        >>> equity = sim.estimate_equity(10000)
        >>> print(f"Hero equity: {equity[0]*100:.1f}%")
    """

    def __init__(self, hands: List[Hand]) -> None:
        """
        Create a new Monte Carlo game from a list of Hand objects.

        Each hand can contain:
        - Just hole cards (2 cards)
        - Hole cards + community cards
        - Just community cards (for unknown opponent hole cards)
        - Empty hand (for completely unknown opponent cards)

        Args:
            hands: List of Hand instances for each player

        Raises:
            ValueError: If any hand has more than 7 cards
        """
        ...

    @staticmethod
    def from_strings(hand_strings: List[str]) -> MonteCarloGame:
        """
        Create a new Monte Carlo game from a list of hand strings.

        This is a convenience method that parses string representations of hands.

        Args:
            hand_strings: List of strings, each representing a hand
                          Example: ["AsKs", "AhQdJs", "2c2s"] for pre-flop
                                  ["AsKsAhQdJs", "AhQdJs", "AhQdJs"] for post-flop

        Returns:
            A new MonteCarloGame instance

        Raises:
            ValueError: If any hand string is invalid or results in >7 cards
        """
        ...

    def estimate_equity(self, iterations: int) -> List[float]:
        """
        Estimate the equity of each hand using Monte Carlo simulation.

        This runs the specified number of random simulations, dealing out
        unknown cards and determining winners. The equity represents each
        player's expected share of the pot (accounting for ties).

        Args:
            iterations: Number of simulations to run (more = more accurate, but slower)
                       Typical values: 1,000-100,000

        Returns:
            List of floats, one per hand, representing equity as a value
            between 0.0 and 1.0
            Example: [0.65, 0.20, 0.15] means player 0 has 65% equity,
                    player 1 has 20%, etc.
        """
        ...

    def simulate(self) -> Tuple[List[int], str]:
        """
        Run a single simulation.

        Deals out the remaining cards and determines the winner(s).
        Note: This modifies the internal state. Call reset() to restore
        original hands.

        Returns:
            Tuple of (winners, rank) where winners is a list of player
            indices who won/tied
        """
        ...

    def reset(self) -> None:
        """
        Reset the game state to the original hands.

        Call this after simulate() to restore hands to their initial state.
        """
        ...

    def __repr__(self) -> str: ...

__all__ = [
    "Suit",
    "Value",
    "Card",
    "Hand",
    "MonteCarloGame",
]
