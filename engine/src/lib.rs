//! ASCENT simulation engine.
//!
//! This crate is the static-math hot loop. Everything here is deterministic
//! given a seed, free of I/O, and free of LLM calls. That boundary is the
//! reason the simulator can produce reproducible research artifacts.
//!
//! Module layout mirrors the conceptual layers of the protocol:
//!
//! - [`agent`]      — the panic equation and agent population
//! - [`market`]     — constant-product AMM with two-price tracking
//! - [`treasury`]   — exogenous basket → floor price calculation
//! - [`redemption`] — Layer 4: asymmetric exponential delay
//! - [`sim`]        — the Monte Carlo runner that stitches it all together
//! - [`rng`]        — deterministic PRNG (skeleton has no external deps)

pub mod agent;
pub mod market;
pub mod redemption;
pub mod rng;
pub mod sim;
pub mod treasury;

pub use agent::{Agent, Archetype, PanicParams};
pub use market::Market;
pub use redemption::RedemptionPolicy;
pub use rng::Rng;
pub use sim::{run_single, SimConfig, SimResult};
pub use treasury::{BasketWeights, Treasury};
