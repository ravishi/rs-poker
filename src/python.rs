use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;
use pyo3::types::PyList;

use crate::core::{
    Card as RsCard, FlatHand as RsFlatHand, Hand as RsHand, Rank as RsRank,
    Rankable, Suit as RsSuit, Value as RsValue,
};
use crate::holdem::{
    MonteCarloGame as RsMonteCarloGame, RangeParser as RsRangeParser,
    StartingHand as RsStartingHand, Suitedness as RsSuitedness,
};

/// Card suit enumeration.
///
/// Represents one of the four suits in a standard deck of cards.
#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Spade = 0,
    Club = 1,
    Heart = 2,
    Diamond = 3,
}

#[pymethods]
impl Suit {
    fn __repr__(&self) -> String {
        match self {
            Suit::Spade => "Suit.Spade",
            Suit::Club => "Suit.Club",
            Suit::Heart => "Suit.Heart",
            Suit::Diamond => "Suit.Diamond",
        }
        .to_string()
    }

    fn __str__(&self) -> String {
        match self {
            Suit::Spade => "s",
            Suit::Club => "c",
            Suit::Heart => "h",
            Suit::Diamond => "d",
        }
        .to_string()
    }
}

impl From<Suit> for RsSuit {
    fn from(suit: Suit) -> Self {
        match suit {
            Suit::Spade => RsSuit::Spade,
            Suit::Club => RsSuit::Club,
            Suit::Heart => RsSuit::Heart,
            Suit::Diamond => RsSuit::Diamond,
        }
    }
}

impl From<RsSuit> for Suit {
    fn from(suit: RsSuit) -> Self {
        match suit {
            RsSuit::Spade => Suit::Spade,
            RsSuit::Club => Suit::Club,
            RsSuit::Heart => Suit::Heart,
            RsSuit::Diamond => Suit::Diamond,
        }
    }
}

/// Card value enumeration.
///
/// Represents the rank/value of a card from Two (2) to Ace.
#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Two = 0,
    Three = 1,
    Four = 2,
    Five = 3,
    Six = 4,
    Seven = 5,
    Eight = 6,
    Nine = 7,
    Ten = 8,
    Jack = 9,
    Queen = 10,
    King = 11,
    Ace = 12,
}

#[pymethods]
impl Value {
    fn __repr__(&self) -> String {
        format!("Value.{}", match self {
            Value::Two => "Two",
            Value::Three => "Three",
            Value::Four => "Four",
            Value::Five => "Five",
            Value::Six => "Six",
            Value::Seven => "Seven",
            Value::Eight => "Eight",
            Value::Nine => "Nine",
            Value::Ten => "Ten",
            Value::Jack => "Jack",
            Value::Queen => "Queen",
            Value::King => "King",
            Value::Ace => "Ace",
        })
    }

    fn __str__(&self) -> String {
        match self {
            Value::Two => "2",
            Value::Three => "3",
            Value::Four => "4",
            Value::Five => "5",
            Value::Six => "6",
            Value::Seven => "7",
            Value::Eight => "8",
            Value::Nine => "9",
            Value::Ten => "T",
            Value::Jack => "J",
            Value::Queen => "Q",
            Value::King => "K",
            Value::Ace => "A",
        }
        .to_string()
    }
}

impl From<Value> for RsValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Two => RsValue::Two,
            Value::Three => RsValue::Three,
            Value::Four => RsValue::Four,
            Value::Five => RsValue::Five,
            Value::Six => RsValue::Six,
            Value::Seven => RsValue::Seven,
            Value::Eight => RsValue::Eight,
            Value::Nine => RsValue::Nine,
            Value::Ten => RsValue::Ten,
            Value::Jack => RsValue::Jack,
            Value::Queen => RsValue::Queen,
            Value::King => RsValue::King,
            Value::Ace => RsValue::Ace,
        }
    }
}

impl From<RsValue> for Value {
    fn from(value: RsValue) -> Self {
        match value {
            RsValue::Two => Value::Two,
            RsValue::Three => Value::Three,
            RsValue::Four => Value::Four,
            RsValue::Five => Value::Five,
            RsValue::Six => Value::Six,
            RsValue::Seven => Value::Seven,
            RsValue::Eight => Value::Eight,
            RsValue::Nine => Value::Nine,
            RsValue::Ten => Value::Ten,
            RsValue::Jack => Value::Jack,
            RsValue::Queen => Value::Queen,
            RsValue::King => Value::King,
            RsValue::Ace => Value::Ace,
        }
    }
}

/// A playing card with a value and suit.
///
/// Examples:
///     >>> card = Card(Value.Ace, Suit.Spade)
///     >>> card = Card.from_str("As")
#[pyclass]
#[derive(Clone)]
pub struct Card {
    inner: RsCard,
}

#[pymethods]
impl Card {
    /// Create a new card with the given value and suit.
    ///
    /// Args:
    ///     value: The card's value (Two through Ace)
    ///     suit: The card's suit (Spade, Club, Heart, Diamond)
    ///
    /// Returns:
    ///     A new Card instance
    #[new]
    fn new(value: Value, suit: Suit) -> Self {
        Self {
            inner: RsCard::new(value.into(), suit.into()),
        }
    }

    /// Create a card from a string representation.
    ///
    /// Args:
    ///     s: String in format "Vs" where V is value (2-9,T,J,Q,K,A) and s is suit (s,c,h,d)
    ///        Examples: "As" (Ace of Spades), "Kh" (King of Hearts), "2c" (Two of Clubs)
    ///
    /// Returns:
    ///     A new Card instance
    ///
    /// Raises:
    ///     ValueError: If the string format is invalid
    #[staticmethod]
    fn from_str(s: &str) -> PyResult<Self> {
        let mut chars = s.chars();
        let value_char = chars.next().ok_or_else(|| {
            PyErr::new::<PyValueError, _>("Card string must have at least 2 characters")
        })?;
        let suit_char = chars.next().ok_or_else(|| {
            PyErr::new::<PyValueError, _>("Card string must have at least 2 characters")
        })?;

        let value = RsValue::from_char(value_char)
            .ok_or_else(|| PyErr::new::<PyValueError, _>(format!("Invalid value: {}", value_char)))?;
        let suit = RsSuit::from_char(suit_char)
            .ok_or_else(|| PyErr::new::<PyValueError, _>(format!("Invalid suit: {}", suit_char)))?;

        Ok(Self {
            inner: RsCard::new(value, suit),
        })
    }

    /// Get the card's value.
    ///
    /// Returns:
    ///     The Value of this card
    #[getter]
    fn value(&self) -> Value {
        self.inner.value.into()
    }

    /// Get the card's suit.
    ///
    /// Returns:
    ///     The Suit of this card
    #[getter]
    fn suit(&self) -> Suit {
        self.inner.suit.into()
    }

    fn __repr__(&self) -> String {
        format!("Card.from_str('{}')", self.__str__())
    }

    fn __str__(&self) -> String {
        format!("{}", self.inner)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.inner.hash(&mut hasher);
        hasher.finish()
    }
}

/// A collection of cards representing a poker hand.
///
/// Can contain 0-7 cards. Used for both hole cards and combined hole+board cards.
///
/// Examples:
///     >>> hand = Hand()
///     >>> hand = Hand.from_str("AsKs")
///     >>> hand = Hand.from_cards([Card.from_str("As"), Card.from_str("Ks")])
#[pyclass]
#[derive(Clone)]
pub struct Hand {
    inner: RsHand,
}

#[pymethods]
impl Hand {
    /// Create a new empty hand.
    ///
    /// Returns:
    ///     A new empty Hand instance
    #[new]
    fn new() -> Self {
        Self {
            inner: RsHand::new(),
        }
    }

    /// Create a hand from a string representation.
    ///
    /// Args:
    ///     s: String of cards, each card is 2 characters (value + suit)
    ///        Example: "AsKh" for Ace of Spades and King of Hearts
    ///
    /// Returns:
    ///     A new Hand instance
    ///
    /// Raises:
    ///     ValueError: If the string format is invalid
    #[staticmethod]
    fn from_str(s: &str) -> PyResult<Self> {
        RsHand::new_from_str(s)
            .map(|h| Self { inner: h })
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }

    /// Create a hand from a list of Card objects.
    ///
    /// Args:
    ///     cards: List of Card instances
    ///
    /// Returns:
    ///     A new Hand instance containing the given cards
    #[staticmethod]
    fn from_cards(cards: Vec<Card>) -> Self {
        let rs_cards: Vec<RsCard> = cards.iter().map(|c| c.inner).collect();
        Self {
            inner: RsHand::new_with_cards(rs_cards),
        }
    }

    /// Add a card to the hand.
    ///
    /// Args:
    ///     card: The Card to insert
    ///
    /// Returns:
    ///     True if the card was inserted, False if it was already present
    fn insert(&mut self, card: &Card) -> bool {
        self.inner.insert(card.inner)
    }

    /// Remove a card from the hand.
    ///
    /// Args:
    ///     card: The Card to remove
    ///
    /// Returns:
    ///     True if the card was removed, False if it wasn't present
    fn remove(&mut self, card: &Card) -> bool {
        self.inner.remove(&card.inner)
    }

    /// Check if the hand contains a specific card.
    ///
    /// Args:
    ///     card: The Card to check for
    ///
    /// Returns:
    ///     True if the hand contains the card, False otherwise
    fn contains(&self, card: &Card) -> bool {
        self.inner.contains(&card.inner)
    }

    /// Get the number of cards in the hand.
    ///
    /// Returns:
    ///     The number of cards
    fn __len__(&self) -> usize {
        self.inner.count()
    }

    /// Check if the hand is empty.
    ///
    /// Returns:
    ///     True if the hand has no cards, False otherwise
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Remove all cards from the hand.
    fn clear(&mut self) {
        self.inner.clear();
    }

    /// Get all cards in the hand as a list.
    ///
    /// Returns:
    ///     List of Card objects in the hand
    fn cards(&self, py: Python) -> PyResult<Py<PyList>> {
        let cards: Vec<Card> = self
            .inner
            .iter()
            .map(|c| Card { inner: c })
            .collect();
        Ok(PyList::new(py, cards)?.into())
    }

    /// Evaluate the poker rank of this hand.
    ///
    /// The hand should contain 5-7 cards for accurate ranking.
    /// For 5 cards, the exact hand is ranked.
    /// For 6-7 cards, the best 5-card hand is found.
    ///
    /// Returns:
    ///     The Rank of the best 5-card hand
    fn rank(&self) -> Rank {
        Rank {
            inner: self.inner.rank(),
        }
    }

    fn __repr__(&self) -> String {
        format!("Hand.from_str('{}')", self.__str__())
    }

    fn __str__(&self) -> String {
        self.inner
            .iter()
            .map(|c| format!("{}", c))
            .collect::<Vec<_>>()
            .join("")
    }
}

/// A flat (vector-based) collection of cards.
///
/// This is typically used as the result of range parsing. Unlike Hand which uses
/// a bitset internally, FlatHand preserves card order and is optimized for
/// iteration rather than membership testing.
///
/// Examples:
///     >>> hands = RangeParser.parse_one("AKs")
///     >>> for hand in hands:
///     ...     print(hand)  # Each hand is a FlatHand
#[pyclass]
#[derive(Clone)]
pub struct FlatHand {
    inner: RsFlatHand,
}

#[pymethods]
impl FlatHand {
    /// Create a flat hand from a string representation.
    ///
    /// Args:
    ///     s: String of cards, each card is 2 characters (value + suit)
    ///        Example: "AsKh" for Ace of Spades and King of Hearts
    ///
    /// Returns:
    ///     A new FlatHand instance
    ///
    /// Raises:
    ///     ValueError: If the string format is invalid
    #[staticmethod]
    fn from_str(s: &str) -> PyResult<Self> {
        RsFlatHand::new_from_str(s)
            .map(|h| Self { inner: h })
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }

    /// Create a flat hand from a list of Card objects.
    ///
    /// Args:
    ///     cards: List of Card instances
    ///
    /// Returns:
    ///     A new FlatHand instance containing the given cards
    #[staticmethod]
    fn from_cards(cards: Vec<Card>) -> Self {
        let rs_cards: Vec<RsCard> = cards.iter().map(|c| c.inner).collect();
        Self {
            inner: RsFlatHand::new_with_cards(rs_cards),
        }
    }

    /// Get the number of cards in the hand.
    ///
    /// Returns:
    ///     The number of cards
    fn __len__(&self) -> usize {
        self.inner.len()
    }

    /// Check if the hand is empty.
    ///
    /// Returns:
    ///     True if the hand has no cards, False otherwise
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Get all cards in the hand as a list.
    ///
    /// Returns:
    ///     List of Card objects in the hand
    fn cards(&self, py: Python) -> PyResult<Py<PyList>> {
        let cards: Vec<Card> = self
            .inner
            .iter()
            .map(|c| Card { inner: *c })
            .collect();
        Ok(PyList::new(py, cards)?.into())
    }

    /// Get a card at the specified index.
    ///
    /// Args:
    ///     index: The index of the card (0-based)
    ///
    /// Returns:
    ///     The Card at the given index
    ///
    /// Raises:
    ///     IndexError: If the index is out of bounds
    fn __getitem__(&self, index: usize) -> PyResult<Card> {
        if index >= self.inner.len() {
            return Err(PyErr::new::<pyo3::exceptions::PyIndexError, _>(
                "index out of range",
            ));
        }
        Ok(Card {
            inner: self.inner[index],
        })
    }

    /// Convert to a Hand (bitset-based representation).
    ///
    /// Returns:
    ///     A Hand containing the same cards
    fn to_hand(&self) -> Hand {
        let rs_cards: Vec<RsCard> = self.inner.iter().copied().collect();
        Hand {
            inner: RsHand::new_with_cards(rs_cards),
        }
    }

    fn __repr__(&self) -> String {
        format!("FlatHand.from_str('{}')", self.__str__())
    }

    fn __str__(&self) -> String {
        self.inner
            .iter()
            .map(|c| format!("{}", c))
            .collect::<Vec<_>>()
            .join("")
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.inner.hash(&mut hasher);
        hasher.finish()
    }
}

/// Suitedness enumeration for starting hands.
///
/// Represents whether cards in a starting hand should be suited, off-suit, or any.
#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Suitedness {
    /// All cards have the same suit
    Suited = 0,
    /// All cards have different suits
    OffSuit = 1,
    /// No constraint on suits
    Any = 2,
}

#[pymethods]
impl Suitedness {
    fn __repr__(&self) -> String {
        match self {
            Suitedness::Suited => "Suitedness.Suited",
            Suitedness::OffSuit => "Suitedness.OffSuit",
            Suitedness::Any => "Suitedness.Any",
        }
        .to_string()
    }

    fn __str__(&self) -> String {
        match self {
            Suitedness::Suited => "suited",
            Suitedness::OffSuit => "offsuit",
            Suitedness::Any => "any",
        }
        .to_string()
    }
}

impl From<Suitedness> for RsSuitedness {
    fn from(s: Suitedness) -> Self {
        match s {
            Suitedness::Suited => RsSuitedness::Suited,
            Suitedness::OffSuit => RsSuitedness::OffSuit,
            Suitedness::Any => RsSuitedness::Any,
        }
    }
}

impl From<RsSuitedness> for Suitedness {
    fn from(s: RsSuitedness) -> Self {
        match s {
            RsSuitedness::Suited => Suitedness::Suited,
            RsSuitedness::OffSuit => Suitedness::OffSuit,
            RsSuitedness::Any => Suitedness::Any,
        }
    }
}

/// A Texas Hold'em starting hand specification.
///
/// Represents a starting hand type (e.g., pocket pairs, suited connectors)
/// that can generate all possible concrete hands matching the specification.
///
/// Examples:
///     >>> # Get all pocket aces combinations
///     >>> sh = StartingHand.default(Value.Ace, Value.Ace, Suitedness.OffSuit)
///     >>> hands = sh.possible_hands()
///     >>> len(hands)  # 6 combinations
///     6
#[pyclass]
pub struct StartingHand {
    inner: RsStartingHand,
}

#[pymethods]
impl StartingHand {
    /// Create a default starting hand with two values and a suitedness constraint.
    ///
    /// Args:
    ///     value_one: First card value
    ///     value_two: Second card value
    ///     suited: Suitedness constraint
    ///
    /// Returns:
    ///     A new StartingHand instance
    #[staticmethod]
    fn default(value_one: Value, value_two: Value, suited: Suitedness) -> Self {
        Self {
            inner: RsStartingHand::default(value_one.into(), value_two.into(), suited.into()),
        }
    }

    /// Create a starting hand with a range for the second card.
    ///
    /// Args:
    ///     value_one: First card value (fixed)
    ///     start: Start of range for second card
    ///     end: End of range for second card
    ///     suited: Suitedness constraint
    ///
    /// Returns:
    ///     A new StartingHand instance
    #[staticmethod]
    fn single_range(value_one: Value, start: Value, end: Value, suited: Suitedness) -> Self {
        Self {
            inner: RsStartingHand::single_range(
                value_one.into(),
                start.into(),
                end.into(),
                suited.into(),
            ),
        }
    }

    /// Get all 169 unique starting hand types.
    ///
    /// Returns:
    ///     List of all possible starting hand types (pairs + suited + offsuit)
    #[staticmethod]
    fn all() -> Vec<StartingHand> {
        RsStartingHand::all()
            .into_iter()
            .map(|sh| StartingHand { inner: sh })
            .collect()
    }

    /// Generate all possible concrete hands for this starting hand type.
    ///
    /// Returns:
    ///     List of FlatHand instances representing all combinations
    fn possible_hands(&self) -> Vec<FlatHand> {
        self.inner
            .possible_hands()
            .into_iter()
            .map(|h| FlatHand { inner: h })
            .collect()
    }

    fn __repr__(&self) -> String {
        "StartingHand(...)".to_string()
    }
}

/// Parser for poker hand range strings.
///
/// Parses range notation commonly used in poker discussions (e.g., "AKs", "TT+", "JT-67s")
/// into collections of concrete starting hands.
///
/// Examples:
///     >>> # Parse suited ace-king
///     >>> hands = RangeParser.parse_one("AKs")
///     >>> len(hands)  # 4 suited combinations
///     4
///
///     >>> # Parse all premium pairs
///     >>> hands = RangeParser.parse_one("TT+")
///     >>> len(hands)  # TT, JJ, QQ, KK, AA = 30 combinations
///     30
///
///     >>> # Parse multiple ranges
///     >>> hands = RangeParser.parse_many("KK+,A2s+")
///     >>> len(hands)  # All combos matching either range
///     60
#[pyclass]
pub struct RangeParser;

#[pymethods]
impl RangeParser {
    #[new]
    fn new() -> Self {
        Self
    }

    /// Parse a single range string into all matching hands.
    ///
    /// Supported formats:
    /// - Specific hands: "AhKh" (Ace of Hearts, King of Hearts)
    /// - Suited: "AKs" (4 combinations)
    /// - Off-suit: "AKo" (12 combinations)
    /// - Any: "AK" (16 combinations)
    /// - Pairs: "AA", "KK" (6 combinations each)
    /// - Plus modifier: "TT+" (pairs TT and above), "T9o+" (connectors), "A9s+" (Ax suited)
    /// - Range modifier: "JT-67s" (suited connectors from JT to 67)
    ///
    /// Args:
    ///     range_str: The range string to parse
    ///
    /// Returns:
    ///     List of FlatHand instances matching the range
    ///
    /// Raises:
    ///     ValueError: If the range string is invalid
    #[staticmethod]
    fn parse_one(range_str: &str) -> PyResult<Vec<FlatHand>> {
        RsRangeParser::parse_one(range_str)
            .map(|hands| hands.into_iter().map(|h| FlatHand { inner: h }).collect())
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }

    /// Parse multiple comma-separated range strings.
    ///
    /// Automatically deduplicates hands that appear in multiple ranges.
    ///
    /// Args:
    ///     range_str: Comma-separated range strings (e.g., "KK+,A2s+,QJo")
    ///
    /// Returns:
    ///     List of unique FlatHand instances matching any of the ranges
    ///
    /// Raises:
    ///     ValueError: If any range string is invalid
    #[staticmethod]
    fn parse_many(range_str: &str) -> PyResult<Vec<FlatHand>> {
        RsRangeParser::parse_many(range_str)
            .map(|hands| hands.into_iter().map(|h| FlatHand { inner: h }).collect())
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }
}

/// Hand ranking enumeration.
///
/// Represents the ranking of a poker hand from HighCard (lowest) to StraightFlush (highest).
/// Each variant contains a strength value for comparing hands of the same type.
#[pyclass]
#[derive(Clone)]
pub struct Rank {
    inner: RsRank,
}

#[pymethods]
impl Rank {
    /// Get the rank type as a string.
    ///
    /// Returns:
    ///     One of: "HighCard", "OnePair", "TwoPair", "ThreeOfAKind", "Straight",
    ///             "Flush", "FullHouse", "FourOfAKind", "StraightFlush"
    fn rank_type(&self) -> String {
        match self.inner {
            RsRank::HighCard(_) => "HighCard",
            RsRank::OnePair(_) => "OnePair",
            RsRank::TwoPair(_) => "TwoPair",
            RsRank::ThreeOfAKind(_) => "ThreeOfAKind",
            RsRank::Straight(_) => "Straight",
            RsRank::Flush(_) => "Flush",
            RsRank::FullHouse(_) => "FullHouse",
            RsRank::FourOfAKind(_) => "FourOfAKind",
            RsRank::StraightFlush(_) => "StraightFlush",
        }
        .to_string()
    }

    /// Compare this rank to another.
    ///
    /// Returns:
    ///     -1 if this rank is worse, 0 if equal, 1 if this rank is better
    fn compare(&self, other: &Rank) -> i32 {
        match self.inner.cmp(&other.inner) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    fn __repr__(&self) -> String {
        format!("Rank({})", self.__str__())
    }

    fn __str__(&self) -> String {
        format!("{:?}", self.inner)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __lt__(&self, other: &Self) -> bool {
        self.inner < other.inner
    }

    fn __le__(&self, other: &Self) -> bool {
        self.inner <= other.inner
    }

    fn __gt__(&self, other: &Self) -> bool {
        self.inner > other.inner
    }

    fn __ge__(&self, other: &Self) -> bool {
        self.inner >= other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        // Hash the debug representation since Rank doesn't implement Hash
        format!("{:?}", self.inner).hash(&mut hasher);
        hasher.finish()
    }
}

/// Monte Carlo simulator for poker hand equity calculation.
///
/// This class simulates poker games to estimate the equity (win probability) of each hand.
/// It's particularly useful for Texas Hold'em equity calculations.
///
/// Examples:
///     >>> # Hero with AsKs vs 2 villains, flop is AhQdJs
///     >>> sim = MonteCarloGame.from_strings(["AsKsAhQdJs", "AhQdJs", "AhQdJs"])
///     >>> equity = sim.estimate_equity(10000)
///     >>> print(f"Hero equity: {equity[0]*100:.1f}%")
#[pyclass]
pub struct MonteCarloGame {
    inner: RsMonteCarloGame,
}

#[pymethods]
impl MonteCarloGame {
    /// Create a new Monte Carlo game from a list of Hand objects.
    ///
    /// Each hand can contain:
    /// - Just hole cards (2 cards)
    /// - Hole cards + community cards
    /// - Just community cards (for unknown opponent hole cards)
    /// - Empty hand (for completely unknown opponent cards)
    ///
    /// Args:
    ///     hands: List of Hand instances for each player
    ///
    /// Returns:
    ///     A new MonteCarloGame instance
    ///
    /// Raises:
    ///     ValueError: If any hand has more than 7 cards
    #[new]
    fn new(hands: Vec<Hand>) -> PyResult<Self> {
        let rs_hands: Vec<RsHand> = hands.iter().map(|h| h.inner.clone()).collect();
        RsMonteCarloGame::new(rs_hands)
            .map(|game| Self { inner: game })
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }

    /// Create a new Monte Carlo game from a list of hand strings.
    ///
    /// This is a convenience method that parses string representations of hands.
    ///
    /// Args:
    ///     hand_strings: List of strings, each representing a hand
    ///                   Example: ["AsKs", "AhQdJs", "2c2s"] for pre-flop
    ///                           ["AsKsAhQdJs", "AhQdJs", "AhQdJs"] for post-flop
    ///
    /// Returns:
    ///     A new MonteCarloGame instance
    ///
    /// Raises:
    ///     ValueError: If any hand string is invalid or results in >7 cards
    #[staticmethod]
    fn from_strings(hand_strings: Vec<String>) -> PyResult<Self> {
        let rs_hands: Result<Vec<RsHand>, _> = hand_strings
            .iter()
            .map(|s| {
                RsHand::new_from_str(s)
                    .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
            })
            .collect();

        RsMonteCarloGame::new(rs_hands?)
            .map(|game| Self { inner: game })
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))
    }

    /// Estimate the equity of each hand using Monte Carlo simulation.
    ///
    /// This runs the specified number of random simulations, dealing out unknown cards
    /// and determining winners. The equity represents each player's expected share of
    /// the pot (accounting for ties).
    ///
    /// Args:
    ///     iterations: Number of simulations to run (more = more accurate, but slower)
    ///                 Typical values: 1,000-100,000
    ///
    /// Returns:
    ///     List of floats, one per hand, representing equity as a value between 0.0 and 1.0
    ///     Example: [0.65, 0.20, 0.15] means player 0 has 65% equity, player 1 has 20%, etc.
    fn estimate_equity(&mut self, iterations: usize) -> Vec<f32> {
        self.inner.estimate_equity(iterations)
    }

    /// Run a single simulation.
    ///
    /// Deals out the remaining cards and determines the winner(s).
    /// Note: This modifies the internal state. Call reset() to restore original hands.
    ///
    /// Returns:
    ///     Tuple of (winners, rank) where winners is a list of player indices who won/tied
    fn simulate(&mut self) -> PyResult<(Vec<usize>, String)> {
        let (player_bitset, rank) = self.inner.simulate();
        let winners: Vec<usize> = player_bitset.ones().collect();
        Ok((winners, format!("{:?}", rank)))
    }

    /// Reset the game state to the original hands.
    ///
    /// Call this after simulate() to restore hands to their initial state.
    fn reset(&mut self) {
        self.inner.reset();
    }

    fn __repr__(&self) -> String {
        "MonteCarloGame(...)".to_string()
    }
}

/// Check if a combination of hands has any card overlap
fn has_card_overlap(hands: &[&RsFlatHand], board: Option<&RsHand>) -> bool {
    let mut used = crate::core::CardBitSet::new();

    // Check board cards first
    if let Some(bh) = board {
        for card in bh.iter() {
            used.insert(card);
        }
    }

    // Check each hand for overlap
    for hand in hands {
        for card in hand.iter() {
            if used.contains(*card) {
                return true;
            }
            used.insert(*card);
        }
    }
    false
}

/// Generate all valid matchup combinations using cartesian product
fn generate_valid_matchups<'a>(
    ranges: &'a [Vec<RsFlatHand>],
    board: Option<&RsHand>,
) -> Vec<Vec<&'a RsFlatHand>> {
    if ranges.is_empty() {
        return vec![vec![]];
    }

    // Start with combinations from the first range
    let mut combinations: Vec<Vec<&'a RsFlatHand>> =
        ranges[0].iter().map(|h| vec![h]).collect();

    // Extend with each subsequent range
    for range in &ranges[1..] {
        let mut new_combinations = Vec::with_capacity(combinations.len() * range.len());
        for combo in &combinations {
            for hand in range {
                let mut new_combo = combo.clone();
                new_combo.push(hand);
                // Only keep if no overlap
                if !has_card_overlap(&new_combo, board) {
                    new_combinations.push(new_combo);
                }
            }
        }
        combinations = new_combinations;
    }

    // Filter out any remaining overlaps (handles the single-range case)
    combinations
        .into_iter()
        .filter(|combo| !has_card_overlap(combo, board))
        .collect()
}

/// Calculate equity for range vs range matchups using Monte Carlo simulation.
///
/// This function computes equity by enumerating valid hand combinations from each
/// range (no card overlap) and running Monte Carlo simulations.
///
/// Args:
///     ranges: List of range strings (e.g., ["AA,KK", "AKs,QQ+"])
///     board: Optional board cards as a string (e.g., "AhKdQc")
///     iterations_per_matchup: Number of Monte Carlo iterations per hand combination
///     num_matchups: Maximum number of hand combinations to sample (0 = use all)
///
/// Returns:
///     List of average equities for each range
///
/// Example:
///     >>> # AA vs KK preflop
///     >>> equity = range_equity(["AA", "KK"], iterations_per_matchup=1000)
///     >>> print(f"AA equity: {equity[0]*100:.1f}%")
#[pyfunction]
#[pyo3(signature = (ranges, board=None, iterations_per_matchup=1000, num_matchups=0))]
fn range_equity(
    ranges: Vec<String>,
    board: Option<String>,
    iterations_per_matchup: usize,
    num_matchups: usize,
) -> PyResult<Vec<f64>> {
    use rand::prelude::IndexedRandom;
    use rand::rng;

    // Parse all ranges into hand vectors
    let mut parsed_ranges: Vec<Vec<RsFlatHand>> = Vec::with_capacity(ranges.len());
    for range_str in &ranges {
        if range_str.is_empty() {
            return Err(PyErr::new::<PyValueError, _>(
                "Empty ranges are not supported - please specify a range",
            ));
        }
        let hands = RsRangeParser::parse_many(range_str)
            .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))?;
        if hands.is_empty() {
            return Err(PyErr::new::<PyValueError, _>(format!(
                "Range '{}' matched no hands",
                range_str
            )));
        }
        parsed_ranges.push(hands);
    }

    // Parse board if provided
    let board_hand = if let Some(ref board_str) = board {
        if board_str.is_empty() {
            None
        } else {
            Some(
                RsHand::new_from_str(board_str)
                    .map_err(|e| PyErr::new::<PyValueError, _>(format!("{:?}", e)))?,
            )
        }
    } else {
        None
    };

    // Generate all valid matchups (combinations without card overlap)
    let valid_combos = generate_valid_matchups(&parsed_ranges, board_hand.as_ref());

    if valid_combos.is_empty() {
        return Err(PyErr::new::<PyValueError, _>(
            "No valid matchups found - ranges may have too much card overlap",
        ));
    }

    // Determine which matchups to run
    let matchups_to_run: Vec<&Vec<&RsFlatHand>> = if num_matchups == 0 || num_matchups >= valid_combos.len() {
        // Use all valid matchups
        valid_combos.iter().collect()
    } else {
        // Sample from valid matchups
        let mut rng = rng();
        let mut indices: Vec<usize> = (0..valid_combos.len()).collect();
        let mut sampled = Vec::with_capacity(num_matchups);
        for _ in 0..num_matchups {
            if let Some(&idx) = indices.choose(&mut rng) {
                sampled.push(&valid_combos[idx]);
                // Remove to avoid duplicates (sampling without replacement)
                indices.retain(|&i| i != idx);
            }
        }
        sampled
    };

    let mut total_equity: Vec<f64> = vec![0.0; ranges.len()];
    let mut successful_matchups = 0usize;

    for combo in matchups_to_run {
        // Convert FlatHands to Hands and add board
        let hands: Vec<RsHand> = combo
            .iter()
            .map(|flat_hand| {
                let mut hand = RsHand::new_with_cards(flat_hand.iter().copied().collect());
                if let Some(ref bh) = board_hand {
                    hand.extend(bh.iter());
                }
                hand
            })
            .collect();

        // Run Monte Carlo simulation
        match RsMonteCarloGame::new(hands) {
            Ok(mut game) => {
                let equity = game.estimate_equity(iterations_per_matchup);
                for (i, &eq) in equity.iter().enumerate() {
                    total_equity[i] += eq as f64;
                }
                successful_matchups += 1;
            }
            Err(_) => continue,
        }
    }

    if successful_matchups == 0 {
        return Err(PyErr::new::<PyValueError, _>(
            "All matchups failed during simulation",
        ));
    }

    // Normalize by number of matchups
    for eq in total_equity.iter_mut() {
        *eq /= successful_matchups as f64;
    }

    Ok(total_equity)
}

/// Python module for rs-poker.
///
/// This module provides fast poker hand evaluation and equity calculation,
/// including range parsing and range-based Monte Carlo simulations.
#[pymodule]
pub fn rs_poker(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Core types
    m.add_class::<Suit>()?;
    m.add_class::<Value>()?;
    m.add_class::<Card>()?;
    m.add_class::<Hand>()?;
    m.add_class::<FlatHand>()?;
    m.add_class::<Rank>()?;

    // Range parsing
    m.add_class::<Suitedness>()?;
    m.add_class::<StartingHand>()?;
    m.add_class::<RangeParser>()?;

    // Monte Carlo simulation
    m.add_class::<MonteCarloGame>()?;
    m.add_function(wrap_pyfunction!(range_equity, m)?)?;

    Ok(())
}
