//! Constant-product AMM with two-price tracking.
//!
//! The market price is set by the AMM curve `x · y = k`. The *floor price*
//! is computed independently from treasury value (see `treasury` module)
//! and exposed via [`Market::floor_reference`] so strategies can test the
//! gap between market and floor.

#[derive(Clone, Debug)]
pub struct Market {
    /// Units of the base asset (e.g. USDC) held by the pool.
    pub reserves_base: f64,
    /// Units of ASCENT held by the pool.
    pub reserves_ascent: f64,
    /// Price history for velocity calculation (small ring buffer).
    recent_prices: Vec<f64>,
    /// Max history length.
    window: usize,
}

impl Market {
    pub fn new(reserves_base: f64, reserves_ascent: f64, window: usize) -> Self {
        let initial = reserves_base / reserves_ascent;
        let w = window.max(2);
        Self {
            reserves_base,
            reserves_ascent,
            recent_prices: vec![initial; w],
            window: w,
        }
    }

    /// Spot price of ASCENT in base-asset units.
    #[inline]
    pub fn spot_price(&self) -> f64 {
        self.reserves_base / self.reserves_ascent
    }

    /// Execute a market-sell of ASCENT against the pool. Returns base received.
    pub fn market_sell_ascent(&mut self, amount_ascent: f64) -> f64 {
        if amount_ascent <= 0.0 {
            return 0.0;
        }
        let k = self.reserves_base * self.reserves_ascent;
        let new_ascent = self.reserves_ascent + amount_ascent;
        let new_base = k / new_ascent;
        let base_out = self.reserves_base - new_base;
        self.reserves_base = new_base;
        self.reserves_ascent = new_ascent;
        base_out.max(0.0)
    }

    /// Execute a market-buy of ASCENT against the pool. Returns ASCENT received.
    pub fn market_buy_ascent(&mut self, amount_base: f64) -> f64 {
        if amount_base <= 0.0 {
            return 0.0;
        }
        let k = self.reserves_base * self.reserves_ascent;
        let new_base = self.reserves_base + amount_base;
        let new_ascent = k / new_base;
        let ascent_out = self.reserves_ascent - new_ascent;
        self.reserves_base = new_base;
        self.reserves_ascent = new_ascent;
        ascent_out.max(0.0)
    }

    /// Record the current spot price; must be called once per simulation step.
    pub fn tick(&mut self) {
        self.recent_prices.push(self.spot_price());
        if self.recent_prices.len() > self.window {
            self.recent_prices.remove(0);
        }
    }

    /// Downside log-return (price velocity) over the window.
    ///
    /// Returns 0.0 when the price is rising — fear is asymmetric.
    pub fn price_velocity(&self) -> f64 {
        if self.recent_prices.len() < 2 {
            return 0.0;
        }
        let now = *self.recent_prices.last().unwrap();
        let prev = *self.recent_prices.first().unwrap();
        if now >= prev || now <= 0.0 || prev <= 0.0 {
            return 0.0;
        }
        (prev.ln() - now.ln()).max(0.0)
    }

    /// Placeholder for the floor reference that higher-level components pass in.
    /// Stored for telemetry, never used inside the AMM math itself.
    pub fn floor_reference(&self) -> Option<f64> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * a.abs().max(b.abs()).max(1.0)
    }

    #[test]
    fn constant_product_invariant_holds_within_tolerance() {
        let mut m = Market::new(1_000_000.0, 1_000_000.0, 8);
        let k_before = m.reserves_base * m.reserves_ascent;
        let _ = m.market_sell_ascent(10_000.0);
        let k_after = m.reserves_base * m.reserves_ascent;
        assert!(approx_eq(k_before, k_after, 1e-9));
    }

    #[test]
    fn selling_pushes_price_down() {
        let mut m = Market::new(1_000_000.0, 1_000_000.0, 8);
        let before = m.spot_price();
        let _ = m.market_sell_ascent(100_000.0);
        assert!(m.spot_price() < before);
    }

    #[test]
    fn price_velocity_is_zero_when_rising() {
        let mut m = Market::new(1_000_000.0, 1_000_000.0, 4);
        m.tick();
        // Simulate a buy → price rises
        let _ = m.market_buy_ascent(50_000.0);
        m.tick();
        assert!(approx_eq(m.price_velocity(), 0.0, 1e-12));
    }

    #[test]
    fn price_velocity_is_positive_when_falling() {
        let mut m = Market::new(1_000_000.0, 1_000_000.0, 4);
        m.tick();
        let _ = m.market_sell_ascent(100_000.0);
        m.tick();
        assert!(m.price_velocity() > 0.0);
    }
}
