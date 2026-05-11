"""Pipeline coordinator.

End-to-end flow:

    config  →  archetypes  →  narrative  →  engine (FFI)  →  critic  →  report

The engine FFI call is stubbed in the skeleton: we build all inputs and
print what *would* be sent, plus a fake summary that the critic formats.

Real FFI wiring lands in a follow-up PR once we add `pyo3` to the Rust
crate's `Cargo.toml` (gated behind the `python` feature).
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from .archetypes import generate_population
from .critic import SimSummary, critique
from .narrative import default_timeline


def _print_stage(title: str) -> None:
    print(f"\n=== {title} ===")


def _load_config(path: Path) -> dict:
    """Minimal TOML reader — only reads the keys the skeleton needs.

    Follow-up PR: swap to `tomllib` (3.11+) with full schema validation.
    """

    if not path.exists():
        print(f"warning: config not found at {path}, using skeleton defaults", file=sys.stderr)
        return {}
    import tomllib

    with path.open("rb") as f:
        return tomllib.load(f)


def run_pipeline(config_path: Path) -> int:
    _print_stage("1. LOAD CONFIG")
    cfg = _load_config(config_path)
    population_n = cfg.get("simulation", {}).get("population", 10_000)
    steps = cfg.get("simulation", {}).get("steps", 7_200)
    shock_at = cfg.get("shock", {}).get("at_step")
    print(f"population = {population_n}")
    print(f"steps      = {steps}")
    print(f"shock_at   = {shock_at}")

    _print_stage("2. GENERATE ARCHETYPES (LLM → stub)")
    pop = generate_population(population_n)
    print(f"generated {len(pop)} agents")
    counts: dict[str, int] = {}
    for a in pop:
        counts[a.archetype] = counts.get(a.archetype, 0) + 1
    for k, v in sorted(counts.items()):
        print(f"  {k:20s} {v:>6d}")

    _print_stage("3. GENERATE NARRATIVE TIMELINE (LLM → stub)")
    timeline = default_timeline(shock_at_step=shock_at)
    for ev in timeline:
        print(f"  step={ev.step:>6d}  +{ev.duration_steps}  x{ev.gamma_multiplier:.2f}  {ev.label}")

    _print_stage("4. CALL RUST ENGINE (FFI pending)")
    print("[skeleton] would invoke `ascent_engine::run_single(&cfg)` here")
    # Fake summary — lets the rest of the pipeline exercise its code path.
    summary = SimSummary(
        steps_simulated=steps,
        final_market_price=0.91,
        final_floor_price=1.08,
        min_market_price=0.74,
        max_delay_observed=2_400.0,
        total_sells=3_145,
        survived=True,
    )

    _print_stage("5. CRITIC")
    print(critique(summary))
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="ascent", description="Run ASCENT pipeline")
    parser.add_argument(
        "--config",
        type=Path,
        default=Path(__file__).resolve().parents[3] / "configs" / "baseline.toml",
        help="Path to TOML config",
    )
    args = parser.parse_args(argv)
    return run_pipeline(args.config)


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())
