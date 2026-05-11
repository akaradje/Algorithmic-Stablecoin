// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

/// @title RedemptionVault — Layer 4 asymmetric delay
/// @notice Implements the panic-defense equation
///
///             τ(t) = τ₀ · exp(α · V_p + β_r · S_herd)
///
///         enforced as a time-lock between `requestRedemption` and
///         `claimRedemption`. Parameters are expressed in fixed-point
///         decimals (1e18 scale) to keep math Solidity-friendly.
/// @dev    Skeleton only. A production version needs: Chainlink feeds for
///         V_p, a decaying moving-average accumulator for S_herd, a
///         fixed-point exp library, and fuzz tests for monotonicity and
///         cap saturation. Signatures below fix the public surface so the
///         Rust simulator and the on-chain contract can be co-verified.
interface IASCENT {
    function burn(address from, uint256 value) external;
}

contract RedemptionVault {
    struct Request {
        uint256 asctAmount;
        uint64 requestedAt;
        uint64 unlockAt;
        bool claimed;
    }

    IASCENT public immutable asct;
    address public immutable treasury;

    /// @notice `τ₀` in seconds (1e18-scaled).
    uint256 public tau0;
    /// @notice α — sensitivity to downside price velocity.
    uint256 public alpha;
    /// @notice β_r — sensitivity to herd momentum.
    uint256 public betaR;
    /// @notice Hard cap on the delay (seconds).
    uint256 public maxDelay;
    /// @notice Redemption fee in basis points.
    uint16 public feeBps;

    mapping(address => Request[]) public requestsOf;

    event RedemptionRequested(
        address indexed user,
        uint256 amount,
        uint64 unlockAt,
        uint256 appliedDelaySeconds
    );
    event RedemptionClaimed(address indexed user, uint256 requestId, uint256 payoutUSD);

    error NotUnlockedYet();
    error AlreadyClaimed();
    error UnknownRequest();

    constructor(
        IASCENT _asct,
        address _treasury,
        uint256 _tau0,
        uint256 _alpha,
        uint256 _betaR,
        uint256 _maxDelay,
        uint16 _feeBps
    ) {
        asct = _asct;
        treasury = _treasury;
        tau0 = _tau0;
        alpha = _alpha;
        betaR = _betaR;
        maxDelay = _maxDelay;
        feeBps = _feeBps;
    }

    /// @notice Pure function — same equation as Rust `redemption.rs`.
    /// @dev Uses a placeholder exponential (linear fallback) until the real
    ///      fixed-point exp library is wired up.
    function computeDelay(uint256 vP, uint256 sHerd) public view returns (uint256) {
        uint256 argument = (alpha * vP + betaR * sHerd) / 1e18;
        // Skeleton: linear approximation ≈ 1 + arg. Replace with PRBMath exp.
        uint256 multiplier = 1e18 + argument;
        uint256 raw = (tau0 * multiplier) / 1e18;
        return raw > maxDelay ? maxDelay : raw;
    }

    /// @notice Stage a redemption; the actual payout happens later.
    /// @dev The `vP` and `sHerd` values are passed in here for the skeleton.
    ///      Production will read them from internal oracle adapters.
    function requestRedemption(uint256 asctAmount, uint256 vP, uint256 sHerd)
        external
        returns (uint256 requestId)
    {
        asct.burn(msg.sender, asctAmount);
        uint256 delaySec = computeDelay(vP, sHerd);
        Request memory r = Request({
            asctAmount: asctAmount,
            requestedAt: uint64(block.timestamp),
            unlockAt: uint64(block.timestamp + delaySec),
            claimed: false
        });
        requestsOf[msg.sender].push(r);
        requestId = requestsOf[msg.sender].length - 1;
        emit RedemptionRequested(msg.sender, asctAmount, r.unlockAt, delaySec);
    }

    /// @notice Claim a previously staged redemption after the delay elapses.
    /// @dev The actual treasury transfer is stubbed — the production version
    ///      pulls a pro-rata slice of basket assets from the Treasury.
    function claimRedemption(uint256 requestId) external returns (uint256 payoutUSD) {
        Request[] storage list = requestsOf[msg.sender];
        if (requestId >= list.length) revert UnknownRequest();
        Request storage r = list[requestId];
        if (r.claimed) revert AlreadyClaimed();
        if (block.timestamp < r.unlockAt) revert NotUnlockedYet();
        r.claimed = true;

        // Placeholder: real accounting pulls floor price from Treasury
        // and transfers basket shares. Emit for now to fix the interface.
        payoutUSD = 0;
        emit RedemptionClaimed(msg.sender, requestId, payoutUSD);
    }
}
