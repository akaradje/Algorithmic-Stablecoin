"""Exogenous narrative timeline generator.

In real markets, bank runs are ignited by off-chain narrative events — a
tweet, a Coindesk article, a whale address movement — that briefly
amplify the herd coefficient `γ` for a window of time.

This module produces a precomputed timeline so the Rust hot loop can
look up `narrative_multiplier(t)` in O(1) without calling out.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class NarrativeEvent:
    """A single sentiment shock."""

    step: int
    duration_steps: int
    gamma_multiplier: float
    label: str


def default_timeline(shock_at_step: int | None = None) -> list[NarrativeEvent]:
    """Skeleton fixture: two events bracketing an exogenous shock.

    Follow-up PR: replace with an LLM call that ingests a market scenario
    description and returns a realistic cascade of amplifying narratives.
    """

    if shock_at_step is None:
        return []
    return [
        NarrativeEvent(
            step=shock_at_step + 5,
            duration_steps=60,
            gamma_multiplier=1.4,
            label="crypto_media_amplification",
        ),
        NarrativeEvent(
            step=shock_at_step + 50,
            duration_steps=120,
            gamma_multiplier=1.8,
            label="whale_wallet_movement",
        ),
    ]


def gamma_multiplier_at(timeline: list[NarrativeEvent], step: int) -> float:
    """Multiplicative factor on γ at simulation step ``step``."""

    mult = 1.0
    for ev in timeline:
        if ev.step <= step < ev.step + ev.duration_steps:
            mult *= ev.gamma_multiplier
    return mult


if __name__ == "__main__":  # pragma: no cover
    tl = default_timeline(shock_at_step=3_600)
    for s in [3_600, 3_610, 3_700, 3_800]:
        print(f"step={s}  mult={gamma_multiplier_at(tl, s):.2f}")
