//! Agents and the panic equation.
//!
//! The core behavioral equation is
//!
//! ```text
//! P_sell = 1 - exp( -(β · V_p + γ · S_herd) )
//! ```
//!
//! where
//! - `V_p`     = price velocity (log-return vs. reference, downside only)
//! - `S_herd`  = fraction of the population that sold in the previous step
//! - `β, γ`   = per-agent sensitivities
//!
//! The equation is a complementary CDF of an exponential hazard. It is
//! memoryless, bounded in `[0, 1)`, and differentiable in its parameters —
//! which is what makes calibration against real depeg events tractable.

use crate::rng::Rng;

/// Three empirical archetypes used to seed a heterogeneous population.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Archetype {
    /// High β, very high γ — panics fast, follows the herd hard.
    FomoRetail,
    /// Moderate β, low γ — reacts to price but ignores the crowd.
    InformedWhale,
    /// Low β, moderate γ — yield-seeker, herd-sensitive only near TVL drop.
    ProtocolFarmer,
}

/// Per-agent parameters of the panic equation.
#[derive(Copy, Clone, Debug)]
pub struct PanicParams {
    pub beta: f64,
    pub gamma: f64,
}

impl PanicParams {
    /// Probability of a market-sell this step.
    ///
    /// `v_p` must be non-negative (downside log-return); upside price moves
    /// should be clipped to zero by the caller because fear is asymmetric
    /// (Kahneman & Tversky).
    #[inline]
    pub fn p_sell(&self, v_p: f64, s_herd: f64) -> f64 {
        debug_assert!(v_p >= 0.0, "v_p must be non-negative (asymmetric)");
        debug_assert!((0.0..=1.0).contains(&s_herd), "s_herd out of [0,1]");
        let exponent = -(self.beta * v_p + self.gamma * s_herd);
        1.0 - exponent.exp()
    }
}

/// A single simulated market participant.
#[derive(Clone, Debug)]
pub struct Agent {
    pub id: u32,
    pub archetype: Archetype,
    pub params: PanicParams,
    pub balance: f64,
    pub exited: bool,
}

impl Agent {
    /// Roll the dice for this step and return `true` if the agent sells.
    pub fn decide_sell(&self, v_p: f64, s_herd: f64, rng: &mut Rng) -> bool {
        if self.exited || self.balance <= 0.0 {
            return false;
        }
        let p = self.params.p_sell(v_p, s_herd);
        rng.next_f64_unit() < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn panic_eq_zero_inputs_returns_zero_probability() {
        let p = PanicParams { beta: 1.0, gamma: 1.0 };
        assert!(approx_eq(p.p_sell(0.0, 0.0), 0.0, 1e-12));
    }

    #[test]
    fn panic_eq_saturates_toward_one_under_extreme_inputs() {
        let p = PanicParams { beta: 10.0, gamma: 10.0 };
        // Extreme shock: 50% drop + 90% of crowd already sold.
        let prob = p.p_sell(0.5, 0.9);
        assert!(prob > 0.99, "expected near-1 under extreme stress, got {prob}");
        assert!(prob < 1.0, "probability must stay strictly below 1");
    }

    #[test]
    fn panic_eq_is_monotone_in_both_inputs() {
        let p = PanicParams { beta: 1.0, gamma: 1.0 };
        assert!(p.p_sell(0.10, 0.0) < p.p_sell(0.20, 0.0));
        assert!(p.p_sell(0.10, 0.1) < p.p_sell(0.10, 0.3));
    }
}
