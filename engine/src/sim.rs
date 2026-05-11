//! Monte Carlo runner. Stitches agents + market + treasury + redemption
//! into a single deterministic simulation.

use crate::agent::{Agent, Archetype, PanicParams};
use crate::market::Market;
use crate::redemption::RedemptionPolicy;
use crate::rng::Rng;
use crate::treasury::{BasketWeights, Treasury};

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub seed: u64,
    pub population: u32,
    pub steps: u64,
    pub initial_price: f64,
    pub reserves_base: f64,
    pub reserves_ascent: f64,
    pub treasury_value_usd: f64,
    pub treasury_supply: f64,
    pub weights: BasketWeights,
    pub redemption: RedemptionPolicy,
    pub price_window: usize,
    pub shock_at_step: Option<u64>,
    pub shock_magnitude: f64,
}

/// Summary statistics of one simulation run.
#[derive(Clone, Debug, Default)]
pub struct SimResult {
    pub steps_simulated: u64,
    pub final_market_price: f64,
    pub final_floor_price: f64,
    pub min_market_price: f64,
    pub max_delay_observed: f64,
    pub total_sells: u64,
    pub survived: bool,
}

/// Build a population from the archetype mix.
/// This is a placeholder distribution — later the LLM archetype generator
/// in `orchestrator/` will replace it with behaviorally richer personas.
pub fn make_population(n: u32, rng: &mut Rng) -> Vec<Agent> {
    let mut agents = Vec::with_capacity(n as usize);
    for id in 0..n {
        let u = rng.next_f64_unit();
        let (archetype, beta, gamma) = if u < 0.70 {
            (Archetype::FomoRetail, 2.0, 3.0)
        } else if u < 0.90 {
            (Archetype::InformedWhale, 1.0, 0.5)
        } else {
            (Archetype::ProtocolFarmer, 0.8, 1.5)
        };
        agents.push(Agent {
            id,
            archetype,
            params: PanicParams { beta, gamma },
            balance: 1_000.0, // uniform starting balance for the skeleton
            exited: false,
        });
    }
    agents
}

/// Run a single deterministic simulation.
pub fn run_single(cfg: &SimConfig) -> SimResult {
    let mut rng = Rng::seed_from_u64(cfg.seed);
    let mut market = Market::new(cfg.reserves_base, cfg.reserves_ascent, cfg.price_window);
    let _treasury = Treasury::new(
        cfg.treasury_value_usd,
        cfg.treasury_supply,
        cfg.weights.clone(),
    );
    let mut agents = make_population(cfg.population, &mut rng);

    let mut sells_prev_step: u64 = 0;
    let mut result = SimResult {
        final_market_price: market.spot_price(),
        final_floor_price: cfg.treasury_value_usd / cfg.treasury_supply,
        min_market_price: market.spot_price(),
        ..Default::default()
    };

    for t in 0..cfg.steps {
        // Exogenous shock: drain base reserves to simulate sudden price gap.
        if Some(t) == cfg.shock_at_step {
            let shock = market.reserves_base * cfg.shock_magnitude;
            market.reserves_base = (market.reserves_base - shock).max(1.0);
        }

        market.tick();
        let v_p = market.price_velocity();
        let s_herd = sells_prev_step as f64 / cfg.population.max(1) as f64;

        // Telemetry for Layer 4 (pending queue machinery is future work).
        let delay = cfg.redemption.delay(v_p, s_herd);
        if delay > result.max_delay_observed {
            result.max_delay_observed = delay;
        }

        // Agent decisions — single-threaded to preserve determinism.
        let mut sells_this_step: u64 = 0;
        for agent in agents.iter_mut() {
            if agent.decide_sell(v_p, s_herd, &mut rng) {
                let _ = market.market_sell_ascent(agent.balance);
                agent.exited = true;
                sells_this_step += 1;
            }
        }
        sells_prev_step = sells_this_step;
        result.total_sells += sells_this_step;

        let price = market.spot_price();
        if price < result.min_market_price {
            result.min_market_price = price;
        }
    }

    result.steps_simulated = cfg.steps;
    result.final_market_price = market.spot_price();
    // Crude survival heuristic for the skeleton.
    result.survived = result.final_market_price >= 0.5 * result.final_floor_price;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_cfg() -> SimConfig {
        SimConfig {
            seed: 42,
            population: 500,
            steps: 100,
            initial_price: 1.0,
            reserves_base: 1_000_000.0,
            reserves_ascent: 1_000_000.0,
            treasury_value_usd: 1_500_000.0,
            treasury_supply: 1_000_000.0,
            weights: BasketWeights { eth: 0.4, steth: 0.2, usdc: 0.3, wbtc: 0.1 },
            redemption: RedemptionPolicy {
                tau_0: 0.0, alpha: 50.0, beta_r: 30.0,
                max_delay: 86_400.0, fee_bps: 50,
            },
            price_window: 8,
            shock_at_step: None,
            shock_magnitude: 0.0,
        }
    }

    #[test]
    fn sim_is_deterministic_given_a_seed() {
        let a = run_single(&default_cfg());
        let b = run_single(&default_cfg());
        assert_eq!(a.total_sells, b.total_sells);
        assert_eq!(a.final_market_price.to_bits(), b.final_market_price.to_bits());
    }

    #[test]
    fn shock_does_not_decrease_sell_count() {
        let baseline = run_single(&default_cfg());
        let mut shocked_cfg = default_cfg();
        shocked_cfg.shock_at_step = Some(20);
        shocked_cfg.shock_magnitude = 0.30;
        let shocked = run_single(&shocked_cfg);
        assert!(
            shocked.total_sells >= baseline.total_sells,
            "shock should not decrease panic selling: baseline={} shocked={}",
            baseline.total_sells,
            shocked.total_sells
        );
    }
}
