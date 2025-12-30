#!/usr/bin/env python3
"""
Example usage of rs-poker Python bindings.

This script demonstrates how to use the rs-poker library for:
- Creating cards and hands
- Running Monte Carlo equity simulations
- Various pre-flop and post-flop scenarios
"""

from rs_poker import Card, Hand, MonteCarloGame, Suit, Value


def example_basic_cards():
    """Demonstrate basic card and hand creation."""
    print("=" * 60)
    print("Example 1: Basic Card and Hand Creation")
    print("=" * 60)

    # Create cards using Value and Suit enums
    ace_spades = Card(Value.Ace, Suit.Spade)
    king_spades = Card(Value.King, Suit.Spade)
    print(f"Created cards: {ace_spades}, {king_spades}")

    # Create cards from strings (easier!)
    card1 = Card.from_str("As")
    card2 = Card.from_str("Ks")
    print(f"Cards from strings: {card1}, {card2}")

    # Create a hand from strings
    hand = Hand.from_str("AsKs")
    print(f"Hand: {hand} (contains {len(hand)} cards)")

    # Create hand from card objects
    hand2 = Hand.from_cards([card1, card2])
    print(f"Hand from cards: {hand2}")

    print()


def example_preflop_equity():
    """Calculate pre-flop equity between pocket pairs."""
    print("=" * 60)
    print("Example 2: Pre-Flop Equity - AA vs KK vs QQ")
    print("=" * 60)

    # Three players with pocket pairs
    hands = [
        "AsAh",  # Player 1: Pocket Aces
        "KsKh",  # Player 2: Pocket Kings
        "QsQh",  # Player 3: Pocket Queens
    ]

    sim = MonteCarloGame.from_strings(hands)
    equity = sim.estimate_equity(50_000)

    for i, (hand_str, eq) in enumerate(zip(hands, equity)):
        print(f"Player {i+1} ({hand_str}): {eq*100:.2f}% equity")

    print()


def example_postflop_equity():
    """Calculate post-flop equity with community cards."""
    print("=" * 60)
    print("Example 3: Post-Flop Equity - Hero vs 2 Villains")
    print("=" * 60)

    # Hero has AsKs
    hero_cards = "AsKs"

    # Flop comes: Ah Qd Js (giving hero top pair, top kicker + gutshot)
    flop = "AhQdJs"

    # Hero's complete hand (hole cards + flop)
    hero_hand = hero_cards + flop

    # Villains have unknown hole cards, but we know the flop
    villain1_hand = flop
    villain2_hand = flop

    print(f"Hero: {hero_cards}")
    print(f"Flop: {flop}")
    print(f"Villains: Unknown hole cards")
    print()

    sim = MonteCarloGame.from_strings([hero_hand, villain1_hand, villain2_hand])
    equity = sim.estimate_equity(100_000)

    print(f"Hero equity:     {equity[0]*100:.2f}%")
    print(f"Villain 1 equity: {equity[1]*100:.2f}%")
    print(f"Villain 2 equity: {equity[2]*100:.2f}%")

    print()


def example_specific_matchup():
    """Calculate equity for a specific hand matchup."""
    print("=" * 60)
    print("Example 4: Specific Matchup - AK vs QQ on a K-high flop")
    print("=" * 60)

    # Hero has AK, villain has QQ
    # Flop is Kh 7d 2c (hero flopped top pair)
    hero = "AcKsKh7d2c"  # AK with the flop
    villain = "QdQcKh7d2c"  # QQ with the flop

    print("Hero: Ac Ks")
    print("Villain: Qd Qc")
    print("Flop: Kh 7d 2c")
    print()

    sim = MonteCarloGame.from_strings([hero, villain])
    equity = sim.estimate_equity(50_000)

    print(f"Hero (AK) equity:    {equity[0]*100:.2f}%")
    print(f"Villain (QQ) equity: {equity[1]*100:.2f}%")

    print()


def example_heads_up_random():
    """Calculate equity heads-up with one known hand vs random."""
    print("=" * 60)
    print("Example 5: Heads-Up - AsKs vs Random Hand")
    print("=" * 60)

    # Hero has AsKs, villain has completely random cards
    hero = "AsKs"
    villain = ""  # Empty hand = completely random

    print("Hero: As Ks")
    print("Villain: Random hand")
    print()

    sim = MonteCarloGame.from_strings([hero, villain])
    equity = sim.estimate_equity(100_000)

    print(f"Hero equity:    {equity[0]*100:.2f}%")
    print(f"Villain equity: {equity[1]*100:.2f}%")

    print()


def example_manual_hand_building():
    """Demonstrate manual hand manipulation."""
    print("=" * 60)
    print("Example 6: Manual Hand Building and Manipulation")
    print("=" * 60)

    # Start with empty hand
    hero = Hand()
    print(f"Empty hand: {hero} ({len(hero)} cards)")

    # Add hole cards
    hero.insert(Card.from_str("Ac"))
    hero.insert(Card.from_str("Kc"))
    print(f"After adding hole cards: {hero} ({len(hero)} cards)")

    # Add flop
    hero.insert(Card.from_str("Ad"))
    hero.insert(Card.from_str("Qh"))
    hero.insert(Card.from_str("Js"))
    print(f"After adding flop: {hero} ({len(hero)} cards)")

    # Check if hand contains a specific card
    ace_clubs = Card.from_str("Ac")
    print(f"Contains Ac? {hero.contains(ace_clubs)}")

    # Build opponent hands similarly
    villain1 = Hand.from_str("AdQhJs")  # Just board cards (unknown hole cards)
    villain2 = Hand.from_str("AdQhJs")

    # Run simulation
    sim = MonteCarloGame([hero, villain1, villain2])
    equity = sim.estimate_equity(50_000)

    print(f"\nEquity results:")
    print(f"Hero: {equity[0]*100:.2f}%")
    print(f"Villain 1: {equity[1]*100:.2f}%")
    print(f"Villain 2: {equity[2]*100:.2f}%")

    print()


def main():
    """Run all examples."""
    print("\n")
    print("╔" + "=" * 58 + "╗")
    print("║" + " " * 10 + "RS-POKER PYTHON EXAMPLES" + " " * 24 + "║")
    print("╚" + "=" * 58 + "╝")
    print()

    example_basic_cards()
    example_preflop_equity()
    example_postflop_equity()
    example_specific_matchup()
    example_heads_up_random()
    example_manual_hand_building()

    print("=" * 60)
    print("All examples completed!")
    print("=" * 60)


if __name__ == "__main__":
    main()
