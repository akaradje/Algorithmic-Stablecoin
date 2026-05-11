"""LLM-driven agent archetype generator.

In production this module asks a large language model to describe a
heterogeneous population of market participants as JSON, then maps each
persona to `(β, γ)` sensitivities for the panic equation.

For the skeleton we return a deterministic fixture so the pipeline is
reproducible offline and does not require network access. The public
contract (``generate_population``) will not change when the real LLM call
is wired up.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

Archetype = Literal["fomo_retail", "informed_whale", "protocol_farmer"]


@dataclass(frozen=True)
class AgentSpec:
    """Single agent's parameters, destined for the Rust population vector."""

    archetype: Archetype
    beta: float
    gamma: float
    balance: float


# Default mixture consistent with configs/baseline.toml.
_DEFAULT_MIX: dict[Archetype, float] = {
    "fomo_retail": 0.70,
    "informed_whale": 0.20,
    "protocol_farmer": 0.10,
}

# Central tendencies per archetype. Real LLM output will spread these with
# persona-level variance; the skeleton keeps it tight for determinism.
_ARCHETYPE_PARAMS: dict[Archetype, tuple[float, float]] = {
    "fomo_retail": (2.0, 3.0),
    "informed_whale": (1.0, 0.5),
    "protocol_farmer": (0.8, 1.5),
}


def generate_population(
    n: int,
    mix: dict[Archetype, float] | None = None,
    initial_balance: float = 1_000.0,
) -> list[AgentSpec]:
    """Produce a list of ``AgentSpec`` values sized ``n``.

    The skeleton uses a deterministic round-robin across archetypes weighted
    by the mixture fractions. Follow-up PR: swap in an LLM call that yields
    true behavioral heterogeneity plus JSON schema validation.
    """

    if n <= 0:
        return []
    mix = mix or _DEFAULT_MIX
    total = sum(mix.values())
    if abs(total - 1.0) > 1e-6:
        raise ValueError(f"archetype mix must sum to 1.0, got {total}")

    counts: dict[Archetype, int] = {k: int(round(v * n)) for k, v in mix.items()}
    # Fix rounding drift so counts.sum() == n exactly.
    drift = n - sum(counts.values())
    if drift != 0:
        # Push/pull from the largest archetype.
        key = max(counts, key=lambda k: counts[k])
        counts[key] += drift

    out: list[AgentSpec] = []
    for archetype, count in counts.items():
        beta, gamma = _ARCHETYPE_PARAMS[archetype]
        out.extend(
            AgentSpec(archetype=archetype, beta=beta, gamma=gamma, balance=initial_balance)
            for _ in range(count)
        )
    return out


if __name__ == "__main__":  # pragma: no cover
    pop = generate_population(10_000)
    print(f"generated {len(pop)} agents")
    print("first three:", pop[:3])
