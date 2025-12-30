# rs-poker Python Bindings

Fast poker hand evaluation and equity calculation for Python, powered by Rust.

## Features

- **High Performance**: Core algorithms implemented in Rust for maximum speed
- **Monte Carlo Simulation**: Calculate hand equity using Monte Carlo methods
- **Range Parsing**: Parse poker range notation (e.g., "AKs", "TT+", "JT-67s")
- **Range vs Range Equity**: Calculate equity for range vs range matchups
- **Hand Ranking**: Evaluate poker hand strengths with proper kicker comparison
- **Type Hints**: Full type annotation support for better IDE integration
- **Easy to Use**: Pythonic API with intuitive card/hand representations
- **Texas Hold'em**: Specialized support for Hold'em equity calculations

## Installation

### From PyPI (when published)

```bash
pip install rs-poker
```

### From Source

You'll need Rust installed. Then:

```bash
# Install maturin (the build tool)
pip install maturin

# Build and install in development mode
maturin develop --release

# Or build a wheel
maturin build --release
pip install target/wheels/rs_poker-*.whl
```

## Quick Start

### Basic Card and Hand Creation

```python
from rs_poker import Card, Hand, Value, Suit

# Create cards
ace_spades = Card(Value.Ace, Suit.Spade)
king_spades = Card.from_str("Ks")  # Easier!

# Create hands
hand = Hand.from_str("AsKs")  # Ace-King suited
print(f"Hand: {hand}, contains {len(hand)} cards")
```

### Calculate Pre-Flop Equity

```python
from rs_poker import MonteCarloGame

# AA vs KK vs QQ
sim = MonteCarloGame.from_strings(["AsAh", "KsKh", "QsQh"])
equity = sim.estimate_equity(50_000)

for i, eq in enumerate(equity):
    print(f"Player {i+1}: {eq*100:.2f}% equity")

# Output:
# Player 1: 68.12% equity  (AA)
# Player 2: 17.84% equity  (KK)
# Player 3: 14.04% equity  (QQ)
```

### Calculate Post-Flop Equity

```python
from rs_poker import MonteCarloGame

# Hero has AsKs, flop is Ah Qd Js
# Two villains with unknown hole cards
sim = MonteCarloGame.from_strings([
    "AsKsAhQdJs",  # Hero's hole cards + flop
    "AhQdJs",      # Villain 1 (just flop, unknown hole cards)
    "AhQdJs",      # Villain 2 (just flop, unknown hole cards)
])

equity = sim.estimate_equity(100_000)
print(f"Hero equity: {equity[0]*100:.2f}%")
print(f"Villain 1: {equity[1]*100:.2f}%")
print(f"Villain 2: {equity[2]*100:.2f}%")
```

### Heads-Up vs Random Hand

```python
# Calculate AsKs equity vs a completely random hand
sim = MonteCarloGame.from_strings([
    "AsKs",  # Hero
    "",      # Villain (empty = random hand)
])

equity = sim.estimate_equity(100_000)
print(f"AKs vs random: {equity[0]*100:.2f}% equity")
# Output: ~66-67% equity
```

### Parse Poker Ranges

```python
from rs_poker import RangeParser

# Parse a single range
hands = RangeParser.parse_one("AKs")  # 4 suited AK combinations
print(f"AKs has {len(hands)} combos")

# Parse with plus modifier (TT and above)
pairs = RangeParser.parse_one("TT+")  # TT, JJ, QQ, KK, AA = 30 combos
print(f"TT+ has {len(pairs)} combos")

# Parse suited connectors range
connectors = RangeParser.parse_one("JT-67s")  # JTs, T9s, 98s, 87s, 76s, 67s
print(f"Suited connectors: {len(connectors)} combos")

# Parse multiple ranges (comma-separated)
all_hands = RangeParser.parse_many("KK+, AKs, QJs")
print(f"Total combos: {len(all_hands)}")
```

### Range vs Range Equity

```python
from rs_poker import range_equity

# Calculate equity: AA vs KK
equity = range_equity(["AA", "KK"], iterations_per_matchup=1000, num_matchups=100)
print(f"AA vs KK: {equity[0]*100:.1f}% vs {equity[1]*100:.1f}%")
# Output: ~82% vs ~18%

# Calculate equity with a flop
equity = range_equity(
    ["AA", "AKs"],
    board="AhKdQc",
    iterations_per_matchup=500,
    num_matchups=50
)
print(f"AA vs AKs on AKQ flop: {equity[0]*100:.1f}% vs {equity[1]*100:.1f}%")

# Range vs random hand
equity = range_equity(["QQ+,AKs", ""], num_matchups=200)
print(f"Premium hands vs random: {equity[0]*100:.1f}%")
```

### Hand Ranking

```python
from rs_poker import Hand

# Create a 5-7 card hand and get its rank
hand = Hand.from_str("AsKsQsJsTs")  # Royal flush
rank = hand.rank()
print(f"Hand rank: {rank}")  # StraightFlush(...)
print(f"Rank type: {rank.rank_type()}")  # "StraightFlush"

# Compare hands
hand1 = Hand.from_str("AsAhAdAcKs")  # Four aces
hand2 = Hand.from_str("KsKhKdKcQs")  # Four kings
print(f"Four aces beats four kings: {hand1.rank() > hand2.rank()}")  # True
```

## API Reference

### Card

Represents a single playing card.

```python
# Create from Value and Suit enums
card = Card(Value.Ace, Suit.Spade)

# Create from string (easier)
card = Card.from_str("As")  # "As", "Kh", "2c", etc.

# Access properties
print(card.value)  # Value.Ace
print(card.suit)   # Suit.Spade
```

**Card String Format**: Two characters - value (2-9, T, J, Q, K, A) + suit (s, c, h, d)
- Examples: "As" (Ace of Spades), "Kh" (King of Hearts), "2c" (Two of Clubs)

### Hand

Represents a collection of cards (0-7 cards).

```python
# Create empty hand
hand = Hand()

# Create from string
hand = Hand.from_str("AsKs")

# Create from list of cards
hand = Hand.from_cards([Card.from_str("As"), Card.from_str("Ks")])

# Manipulate hand
hand.insert(Card.from_str("Ah"))  # Add a card
hand.remove(Card.from_str("Ks"))  # Remove a card
hand.contains(Card.from_str("As"))  # Check if card exists

# Properties
len(hand)        # Number of cards
hand.is_empty()  # Check if empty
hand.clear()     # Remove all cards
hand.cards()     # Get list of all cards
```

### MonteCarloGame

Monte Carlo equity simulator for Texas Hold'em.

```python
# Create from Hand objects
hands = [Hand.from_str("AsKs"), Hand.from_str("QdQc")]
sim = MonteCarloGame(hands)

# Create from strings (easier)
sim = MonteCarloGame.from_strings(["AsKs", "QdQc"])

# Estimate equity
equity = sim.estimate_equity(100_000)  # Run 100k simulations
# Returns: list of floats [0.0-1.0] representing each player's equity

# Advanced: Manual simulation
winners, rank = sim.simulate()  # Run one simulation
sim.reset()  # Reset to original state
```

**How to represent hands**:
- **Known hole cards only**: `"AsKs"` (2 cards)
- **Hole cards + flop**: `"AsKsAhQdJs"` (5 cards)
- **Hole cards + flop + turn**: `"AsKsAhQdJs2c"` (6 cards)
- **Complete hand (+ river)**: `"AsKsAhQdJs2c7h"` (7 cards)
- **Unknown hole cards**: Just board cards, e.g., `"AhQdJs"` (simulator will randomly assign hole cards)
- **Completely unknown**: `""` (empty string - completely random hand)

### FlatHand

A vector-based collection of cards, typically returned from range parsing.

```python
from rs_poker import FlatHand, RangeParser

# Usually created via RangeParser
hands = RangeParser.parse_one("AKs")
hand = hands[0]  # Get first FlatHand

# Access cards
print(len(hand))       # Number of cards (2 for starting hands)
card = hand[0]         # Get card at index
all_cards = hand.cards()  # Get list of all cards

# Convert to Hand for ranking
full_hand = hand.to_hand()

# Create directly
hand = FlatHand.from_str("AsKs")
```

### RangeParser

Parser for standard poker range notation.

```python
from rs_poker import RangeParser

# Parse single range
hands = RangeParser.parse_one("AKs")  # Returns list of FlatHand

# Parse multiple ranges (comma-separated)
hands = RangeParser.parse_many("KK+, AKs, QJo")
```

**Supported Range Formats**:
- **Specific hands**: `"AhKh"` - 1 combination
- **Suited**: `"AKs"` - 4 combinations (one per suit)
- **Off-suit**: `"AKo"` - 12 combinations
- **Any**: `"AK"` - 16 combinations (4 suited + 12 off-suit)
- **Pairs**: `"AA"` - 6 combinations
- **Plus (pairs)**: `"TT+"` - All pairs TT and above
- **Plus (connectors)**: `"T9o+"` - All off-suit connectors T9 and above
- **Plus (Ax)**: `"A9s+"` - All suited Ax hands A9 and above
- **Range (connectors)**: `"JT-67s"` - Suited connectors from JT down to 67
- **Range (gappers)**: `"AQ-J9"` - One-gappers from AQ down to J9

### StartingHand

Programmatic starting hand specification.

```python
from rs_poker import StartingHand, Value, Suitedness

# Create a starting hand type
sh = StartingHand.default(Value.Ace, Value.King, Suitedness.Suited)
hands = sh.possible_hands()  # Get all 4 AKs combinations

# Create with a range for second card
sh = StartingHand.single_range(Value.Ace, Value.Nine, Value.King, Suitedness.Suited)
hands = sh.possible_hands()  # A9s through AKs

# Get all 169 unique starting hand types
all_types = StartingHand.all()
```

### Rank

Hand ranking with comparison support.

```python
from rs_poker import Hand

hand = Hand.from_str("AsAhKsKhQs")  # Two pair
rank = hand.rank()

# Get rank type
print(rank.rank_type())  # "TwoPair"

# Compare ranks
rank1 = Hand.from_str("AsAhAdAcKs").rank()  # Four of a kind
rank2 = Hand.from_str("AsKsQsJsTs").rank()  # Straight flush
print(rank1 < rank2)  # True (straight flush beats quads)
```

### range_equity

Calculate equity for range vs range matchups.

```python
from rs_poker import range_equity

# Basic usage
equity = range_equity(["AA", "KK"])
# Returns: [~0.82, ~0.18]

# With board
equity = range_equity(
    ["QQ+", "AKs"],
    board="AhKdQc",
    iterations_per_matchup=1000,
    num_matchups=100
)

# Three-way
equity = range_equity(["AA", "KK", "QQ"])
```

**Parameters**:
- `ranges`: List of range strings (use `""` for random hand)
- `board`: Optional board cards string
- `iterations_per_matchup`: Monte Carlo iterations per hand combination (default: 1000)
- `num_matchups`: Number of hand combinations to sample (default: 100)

### Enums

```python
# Value enum (card ranks)
Value.Two, Value.Three, Value.Four, Value.Five, Value.Six,
Value.Seven, Value.Eight, Value.Nine, Value.Ten,
Value.Jack, Value.Queen, Value.King, Value.Ace

# Suit enum
Suit.Spade, Suit.Club, Suit.Heart, Suit.Diamond

# Suitedness enum (for StartingHand)
Suitedness.Suited   # Cards must be same suit
Suitedness.OffSuit  # Cards must be different suits
Suitedness.Any      # No suit constraint
```

## Performance

The core simulation engine is implemented in Rust and can evaluate:
- ~50 million hands per second (5-card hand ranking)
- ~40 million hands per second (7-card hand ranking)

Monte Carlo simulations are limited by randomization and iteration count:
- 10,000 iterations: ~instant
- 100,000 iterations: <1 second
- 1,000,000 iterations: ~5-10 seconds

## Type Hints

This package includes complete type hints for excellent IDE support:

```python
from rs_poker import MonteCarloGame

# Your IDE will provide autocomplete and type checking
sim: MonteCarloGame = MonteCarloGame.from_strings(["AsKs", "KdKc"])
equity: list[float] = sim.estimate_equity(10_000)
```

## Examples

See `example.py` for comprehensive usage examples including:
- Basic card and hand creation
- Pre-flop equity calculations
- Post-flop equity with known board
- Specific hand matchups
- Heads-up vs random hands
- Manual hand building

Run it:
```bash
python example.py
```

## Why rs-poker?

- **Fast**: Rust implementation is orders of magnitude faster than pure Python
- **Accurate**: Uses proper hand ranking with full kicker evaluation
- **Flexible**: Supports partial information (unknown hole cards, partial boards)
- **Battle-tested**: Based on the well-tested rs-poker Rust library
- **Type-safe**: Full type hints for Python 3.8+

## License

Apache-2.0 (same as the parent rs-poker project)

## Contributing

Contributions are welcome! Please see the main rs-poker repository:
https://github.com/elliottneilclark/rs-poker

## Links

- **Documentation**: https://docs.rs/rs_poker
- **Source Code**: https://github.com/elliottneilclark/rs-poker
- **Issue Tracker**: https://github.com/elliottneilclark/rs-poker/issues
