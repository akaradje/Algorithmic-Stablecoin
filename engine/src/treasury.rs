//! Exogenous-basket treasury and floor-price computation.
//!
//! The floor price is the protocol's hard guarantee: every ASCENT token can
//! be redeemed for `treasury_value / supply` units of the base asset.
//! Because the treasury holds *exogenous* assets (ETH, stETH, USDC, WBTC),
//! it is non-reflexive — drops in ASCENT market price do not drain it.
//!
//! This is the axiomatic departure from UST/LUNA.

#[derive(Clone, Debug)]
pub struct BasketWeights {
    pub eth: f64,
    pub steth: f64,
    pub usdc: f64,
    pub wbtc: f64,
}

impl BasketWeights {
    pub fn validate(&self) -> Result<(), String> {
        let sum = self.eth + self.steth + self.usdc + self.wbtc;
        if (sum - 1.0).abs() > 1e-6 {
            return Err(format!("basket weights must sum to 1.0, got {sum}"));
        }
        for (name, w) in [
            ("eth", self.eth),
            ("steth", self.steth),
            ("usdc", self.usdc),
            ("wbtc", self.wbtc),
        ] {
            if !(0.0..=1.0).contains(&w) {
                return Err(format!("{name} weight out of [0,1]: {w}"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Treasury {
    /// Total USD value of the basket at the current step.
    pub value_usd: f64,
    /// Circulating supply of ASCENT.
    pub supply: f64,
    pub weights: BasketWeights,
}

impl Treasury {
    pub fn new(value_usd: f64, supply: f64, weights: BasketWeights) -> Self {
        debug_assert!(supply > 0.0, "supply must be positive");
        Self { value_usd, supply, weights }
    }

    /// Floor price = treasury value per circulating token.
    #[inline]
    pub fn floor_price(&self) -> f64 {
        if self.supply <= 0.0 {
            return 0.0;
        }
        self.value_usd / self.supply
    }

    /// Redeem `amount` ASCENT → base-asset units at floor price.
    /// Burns the redeemed supply and draws down treasury proportionally.
    ///
    /// Note: the elegant property here is that after redemption the floor
    /// price is *invariant* (both numerator and denominator shrink in
    /// lockstep), so redemption cannot depress floor for remaining holders.
    pub fn redeem(&mut self, amount: f64) -> f64 {
        if amount <= 0.0 || amount >= self.supply {
            return 0.0;
        }
        let floor = self.floor_price();
        let payout = amount * floor;
        self.value_usd -= payout;
        self.supply -= amount;
        payout
    }

    /// Revenue inflow → fraction to treasury (raises floor), rest for burns.
    /// Returns the amount allocated to buyback-and-burn.
    pub fn receive_revenue(&mut self, amount_usd: f64, treasury_fraction: f64) -> f64 {
        debug_assert!((0.0..=1.0).contains(&treasury_fraction));
        let to_treasury = amount_usd * treasury_fraction;
        self.value_usd += to_treasury;
        amount_usd - to_treasury
    }

    /// Buyback-and-burn path: burn `amount` supply (market-buy happens in
    /// the `market` module). Raises the floor because supply shrinks while
    /// treasury is untouched.
    pub fn burn(&mut self, amount: f64) {
        if amount > 0.0 && amount < self.supply {
            self.supply -= amount;
        }
    }

    /// Collateral ratio vs. a hypothetical peg price.
    pub fn collateral_ratio(&self, peg_price: f64) -> f64 {
        if self.supply <= 0.0 || peg_price <= 0.0 {
            return f64::INFINITY;
        }
        self.value_usd / (self.supply * peg_price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_basket() -> BasketWeights {
        BasketWeights { eth: 0.4, steth: 0.2, usdc: 0.3, wbtc: 0.1 }
    }

    fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * a.abs().max(b.abs()).max(1.0)
    }

    #[test]
    fn basket_weights_must_sum_to_one() {
        assert!(sample_basket().validate().is_ok());
        let bad = BasketWeights { eth: 0.5, steth: 0.2, usdc: 0.3, wbtc: 0.5 };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn redemption_preserves_floor_price() {
        let mut t = Treasury::new(10_000_000.0, 10_000_000.0, sample_basket());
        let floor_before = t.floor_price();
        let _ = t.redeem(1_000_000.0);
        let floor_after = t.floor_price();
        assert!(approx_eq(floor_before, floor_after, 1e-9));
    }

    #[test]
    fn burning_raises_floor_price() {
        let mut t = Treasury::new(10_000_000.0, 10_000_000.0, sample_basket());
        let before = t.floor_price();
        t.burn(1_000_000.0);
        assert!(t.floor_price() > before);
    }

    #[test]
    fn revenue_split_adds_up() {
        let mut t = Treasury::new(1_000_000.0, 1_000_000.0, sample_basket());
        let val_before = t.value_usd;
        let buyback = t.receive_revenue(10_000.0, 0.5);
        assert!(approx_eq(t.value_usd, val_before + 5_000.0, 1e-9));
        assert!(approx_eq(buyback, 5_000.0, 1e-9));
    }
}
