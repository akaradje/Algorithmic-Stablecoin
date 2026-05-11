# ASCENT Contracts

Foundry project for the on-chain port of ASCENT.

```
src/
  ASCENT.sol           ERC20 with restricted mint/burn
  Treasury.sol         Exogenous basket custody, floor-price oracle
  RedemptionVault.sol  Layer 4 asymmetric delay time-lock
```

## Build

```bash
forge install    # once, for submodules when they're added
forge build
```

## Test

```bash
forge test -vv
```

Tests are intentionally not included in this skeleton — they land in the
follow-up PR that adds PRBMath for fixed-point exp() and forks Sepolia for
invariant testing against the Rust engine's reference implementation.

## Roadmap

1. **Wire PRBMath** for real `exp()` in `RedemptionVault.computeDelay`.
2. **Chainlink integration** in `Treasury` for per-asset price feeds.
3. **Fuzz + invariant suite** comparing on-chain outputs against
   `ascent-engine` fixture runs.
4. **Deploy to Sepolia** and cross-check with the simulator.
