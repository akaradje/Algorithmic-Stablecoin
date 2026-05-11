"""Post-simulation critic.

Reads a simulation summary and produces a natural-language explanation of
the failure or success mode. In production this is a prompt to
DeepSeek / Claude / GPT that receives the structured artifact; in the
skeleton it is a deterministic rule-based summariser so the pipeline has
no network dependency.

The rule-based version is kept around even after the LLM is wired up: it
acts as a "cheap first pass" and as a sanity check on LLM output.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class SimSummary:
    """Mirror of the Rust `SimResult` struct."""

    steps_simulated: int
    final_market_price: float
    final_floor_price: float
    min_market_price: float
    max_delay_observed: float
    total_sells: int
    survived: bool


def critique(summary: SimSummary) -> str:
    """Return a human-readable failure/success report."""

    lines: list[str] = []
    verdict = "SURVIVED" if summary.survived else "DIED"
    lines.append(f"# Simulation Verdict: {verdict}")
    lines.append("")
    lines.append(f"- steps simulated:     {summary.steps_simulated}")
    lines.append(f"- final market price:  {summary.final_market_price:.6f}")
    lines.append(f"- final floor price:   {summary.final_floor_price:.6f}")
    lines.append(f"- min market price:    {summary.min_market_price:.6f}")
    lines.append(f"- total sells:         {summary.total_sells}")
    lines.append(f"- max delay observed:  {summary.max_delay_observed:.1f} s")
    lines.append("")

    if summary.final_floor_price > 0:
        ratio = summary.final_market_price / summary.final_floor_price
        lines.append(f"- market/floor ratio:  {ratio:.3f}")
        if ratio < 0.5:
            lines.append("- status: market decoupled from floor (> 50% discount)")
        elif ratio < 0.9:
            lines.append("- status: significant discount to floor")
        else:
            lines.append("- status: trading near or above floor")

    if summary.max_delay_observed > 3600:
        lines.append("- Layer 4 engaged heavily (redemption delay > 1h)")
    elif summary.max_delay_observed > 0:
        lines.append("- Layer 4 engaged mildly")

    return "\n".join(lines)


if __name__ == "__main__":  # pragma: no cover
    sample = SimSummary(
        steps_simulated=7_200,
        final_market_price=0.78,
        final_floor_price=1.10,
        min_market_price=0.62,
        max_delay_observed=1_234.0,
        total_sells=4_321,
        survived=True,
    )
    print(critique(sample))
