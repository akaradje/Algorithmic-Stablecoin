// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

/// @title Treasury — exogenous basket custody
/// @notice Holds ETH / stETH / USDC / WBTC on behalf of the protocol and
///         exposes the floor-price read used by the RedemptionVault.
/// @dev    Skeleton only: the real implementation will integrate Chainlink
///         price feeds, per-asset ERC20 inventory accounting, and
///         governance-gated rebalancing. The storage layout below is the
///         minimum the Rust simulator exercises in its unit tests.
contract Treasury {
    /// @notice Total USD value of the basket, priced by the oracle.
    /// @dev Updated by the oracle adapter (follow-up PR).
    uint256 public totalValueUSD;

    /// @notice Circulating supply of ASCENT tracked for floor-price math.
    uint256 public circulatingSupply;

    /// @notice Basket weights in basis points (sum == 10_000).
    uint16 public ethBps;
    uint16 public stethBps;
    uint16 public usdcBps;
    uint16 public wbtcBps;

    address public immutable governance;

    error NotGovernance();
    error WeightsDoNotSumTo10000();

    modifier onlyGovernance() {
        if (msg.sender != governance) revert NotGovernance();
        _;
    }

    constructor(
        address _governance,
        uint16 _ethBps,
        uint16 _stethBps,
        uint16 _usdcBps,
        uint16 _wbtcBps
    ) {
        if (_ethBps + _stethBps + _usdcBps + _wbtcBps != 10_000) {
            revert WeightsDoNotSumTo10000();
        }
        governance = _governance;
        ethBps = _ethBps;
        stethBps = _stethBps;
        usdcBps = _usdcBps;
        wbtcBps = _wbtcBps;
    }

    /// @notice Floor price in 1e18-scaled units (USD per ASCENT).
    /// @dev Matches the invariant proved in `treasury.rs`: after a
    ///      proportional redemption, `floorPrice()` is unchanged.
    function floorPrice() external view returns (uint256) {
        if (circulatingSupply == 0) return 0;
        return (totalValueUSD * 1e18) / circulatingSupply;
    }

    /// @notice Called by RedemptionVault after a successful burn.
    function recordRedemption(uint256 asctBurned, uint256 usdOut)
        external
        onlyGovernance
    {
        totalValueUSD -= usdOut;
        circulatingSupply -= asctBurned;
    }

    /// @notice Called by revenue router with `treasuryFraction` already applied.
    function recordRevenueInflow(uint256 usdIn) external onlyGovernance {
        totalValueUSD += usdIn;
    }
}
