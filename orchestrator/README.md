# ASCENT Orchestrator

Cold-path Python coordinator for the ASCENT simulator. The hot loop lives in
Rust (`../engine/`); this package handles everything that does *not* belong
on the critical path:

- **Archetype generation** — turn LLM-produced personas into `(β, γ)`
  parameter distributions for the simulated population.
- **Narrative injection** — timeline of exogenous shocks and sentiment
  multipliers that modulate the panic equation.
- **Critic** — post-run failure analysis; reads simulation artifacts and
  explains *why* a given parameter set survived or died.
- **Pipeline** — the glue that reads config, calls the engine via FFI (once
  wired), and dispatches the above.

All LLM calls are stubbed in the skeleton — they return deterministic
fixtures so the end-to-end pipeline runs offline.

## Usage

```bash
pip install -e .
python -m ascent.orchestrator --config ../configs/baseline.toml
```
