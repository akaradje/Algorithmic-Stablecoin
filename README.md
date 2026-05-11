# ASCENT — Asymmetric Reflexive Token

> A non-stablecoin designed for reflexive upside growth with mathematical
> resistance to LUNA-style death spirals.

## Thesis

Stablecoins face an impossible trinity of decentralization, capital efficiency,
and price stability. By abandoning the rigid `$1` peg while preserving
exogenous-backed floor guarantees, ASCENT achieves:

- **Reflexive upside growth** via revenue-driven buyback-and-burn
- **Hard downside floor** via exogenous collateral treasury
- **Panic resistance** via asymmetric exponential redemption delay

## Core Innovation — Layer 4: Asymmetric Redemption Delay

```
                        ⎛               ⎞
τ_redemption(t) = τ₀·exp⎜ α·V_p + β·S_h ⎟
                        ⎝               ⎠
```

This is the **mathematical dual** of the agent panic equation:

```
                      ⎛                ⎞
P_sell(agent) = 1-exp ⎜-(β·V_p + γ·S_h)⎟
                      ⎝                ⎠
```

Panic behavior (which destroys pegs) is used as the **input signal** that
throttles redemption (which defends the peg). Fear is the vaccine.

## Architecture

| Component | Language | Role |
|---|---|---|
| `engine/` | Rust | Static-math Monte Carlo simulator (hot loop) |
| `orchestrator/` | Python | LLM glue (archetype generation, narrative injection, critic) |
| `contracts/` | Solidity (Foundry) | On-chain port for Sepolia testnet |
| `configs/` | TOML | All parameters in one place |

## Quickstart

```bash
# Rust engine
cd engine && cargo test

# Python orchestrator
cd orchestrator && pip install -e .
python -m ascent.orchestrator

# Solidity contracts
cd contracts && forge build
```

## Status

Currently in **skeleton phase** — all public APIs are defined, core equations
are implemented and unit-tested, but LLM integration and FFI binding are
stubbed. See task list in the originating PR.

## References

- RAI / Reflexer — PID control baseline
  <https://medium.com/reflexer-labs/summoning-the-money-god-2a3f3564a5f2>
- IMF "From Par to Pressure" (Jan 2026) — redemption gates theory
- Klages-Mundt & Minca, "(In)Stability for the Blockchain" (2018)

## License

MIT
