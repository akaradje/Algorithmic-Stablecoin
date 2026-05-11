// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

/// @title ASCENT — Asymmetric Reflexive Token
/// @notice Minimal ERC20 skeleton. Full implementation (permit, votes,
///         allowance semantics) lands in a follow-up PR. The important
///         structural decision is exposed here: mint/burn are restricted
///         to the RedemptionVault and Treasury, not to an EOA owner.
/// @dev Mirrors the invariants unit-tested in the Rust engine's
///      `treasury.rs`: redemption burns supply, revenue burns raise floor.
contract ASCENT {
    string public constant name = "Asymmetric Reflexive Token";
    string public constant symbol = "ASCENT";
    uint8 public constant decimals = 18;

    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    /// @notice The only addresses allowed to mint or burn.
    address public immutable redemptionVault;
    address public immutable treasury;

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    error NotAuthorized();
    error InsufficientBalance();
    error InsufficientAllowance();

    modifier onlyMinter() {
        if (msg.sender != redemptionVault && msg.sender != treasury) {
            revert NotAuthorized();
        }
        _;
    }

    constructor(address _redemptionVault, address _treasury) {
        redemptionVault = _redemptionVault;
        treasury = _treasury;
    }

    function transfer(address to, uint256 value) external returns (bool) {
        _transfer(msg.sender, to, value);
        return true;
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < value) revert InsufficientAllowance();
        if (allowed != type(uint256).max) allowance[from][msg.sender] = allowed - value;
        _transfer(from, to, value);
        return true;
    }

    function approve(address spender, uint256 value) external returns (bool) {
        allowance[msg.sender][spender] = value;
        emit Approval(msg.sender, spender, value);
        return true;
    }

    /// @notice Mint new ASCENT — only callable by Treasury (revenue path)
    ///         or RedemptionVault (in the rare compensation path).
    function mint(address to, uint256 value) external onlyMinter {
        totalSupply += value;
        unchecked {
            balanceOf[to] += value;
        }
        emit Transfer(address(0), to, value);
    }

    /// @notice Burn ASCENT — called when floor redemption succeeds or when
    ///         the protocol buys back supply to raise the floor.
    function burn(address from, uint256 value) external onlyMinter {
        uint256 bal = balanceOf[from];
        if (bal < value) revert InsufficientBalance();
        unchecked {
            balanceOf[from] = bal - value;
            totalSupply -= value;
        }
        emit Transfer(from, address(0), value);
    }

    function _transfer(address from, address to, uint256 value) private {
        uint256 bal = balanceOf[from];
        if (bal < value) revert InsufficientBalance();
        unchecked {
            balanceOf[from] = bal - value;
            balanceOf[to] += value;
        }
        emit Transfer(from, to, value);
    }
}
