//! Layer 4 — asymmetric exponential redemption delay.
//!
//! This is the novelty of ASCENT. The same signals that drive panic selling
//! in the agent equation feed the *defense* equation here, with opposite
//! sign in the economic meaning:
//!
//! ```text
//! τ(t) = τ₀ · exp( α · V_p + β_r · S_herd )
//! ```
//!
//! Under calm conditions `V_p ≈ 0`, `S_herd ≈ 0`, so `τ ≈ τ₀` (typically zero
//! seconds — instant redemption). Under panic the delay grows exponentially,
//! turning every panicking holder's urgency into a delay for themselves *and*
//! for the next wave — breaking the herd feedback loop.
//!
//! The delay applies **only to floor redemption**. Open-market sales on the
//! AMM remain unrestricted, so the mechanism cannot be used to trap users;
//! it simply makes floor-draining arbitrage slower than market arbitrage.

#[derive(Clone, Debug)]
pub struct RedemptionPolicy {
    /// Baseline delay in seconds (usually 0 — instant under calm conditions).
    pub tau_0: f64,
    /// Sensitivity to price velocity.
    pub alpha: f64,
    /// Sensitivity to herd momentum.
    pub beta_r: f64,
    /// Hard cap to prevent infinite freeze.
    pub max_delay: f64,
    /// Fee taken on redemption, in basis points (fraction of 10_000).
    pub fee_bps: u32,
}

impl RedemptionPolicy {
    /// Current redemption delay in seconds.
    pub fn delay(&self, v_p: f64, s_herd: f64) -> f64 {
        debug_assert!(v_p >= 0.0 && (0.0..=1.0).contains(&s_herd));
        let raw = self.tau_0 * (self.alpha * v_p + self.beta_r * s_herd).exp();
        raw.min(self.max_delay)
    }

    /// Net payout after fee. `gross` is the floor-priced payout.
    pub fn apply_fee(&self, gross: f64) -> (f64, f64) {
        let fee = gross * (self.fee_bps as f64) / 10_000.0;
        (gross - fee, fee)
    }
}

/// A single pending redemption request awaiting its delay to elapse.
#[derive(Clone, Debug)]
pub struct PendingRedemption {
    pub agent_id: u32,
    pub amount_ascent: f64,
    pub unlock_step: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    fn sample_policy() -> RedemptionPolicy {
        RedemptionPolicy {
            tau_0: 1.0,
            alpha: 50.0,
            beta_r: 30.0,
            max_delay: 86_400.0,
            fee_bps: 50,
        }
    }

    #[test]
    fn delay_equals_tau0_under_calm() {
        let p = sample_policy();
        assert!(approx_eq(p.delay(0.0, 0.0), 1.0, 1e-12));
    }

    #[test]
    fn delay_grows_exponentially_under_panic() {
        let p = sample_policy();
        let calm = p.delay(0.0, 0.0);
        let mild = p.delay(0.01, 0.05);
        let heavy = p.delay(0.05, 0.30);
        assert!(calm < mild);
        assert!(mild < heavy);
        // Exponential growth — heavy should be >> mild.
        assert!(heavy / mild > 5.0);
    }

    #[test]
    fn delay_is_capped_by_max() {
        let p = sample_policy();
        let extreme = p.delay(1.0, 1.0);
        assert!(approx_eq(extreme, p.max_delay, 1e-9));
    }

    #[test]
    fn fee_split_is_consistent() {
        let p = sample_policy();
        let (net, fee) = p.apply_fee(10_000.0);
        assert!(approx_eq(net + fee, 10_000.0, 1e-9));
        assert!(approx_eq(fee, 50.0, 1e-9));
    }
}
