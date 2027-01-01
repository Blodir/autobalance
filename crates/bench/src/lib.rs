mod fixed_lobby;

use std::f64::consts::SQRT_2;

pub use fixed_lobby::run_fixed_lobby;

// Teiserver's pinned OpenSkill fork sets beta to half the initial sigma (25 / 3).
// https://github.com/beyond-all-reason/openskill.ex/blob/702fc16bfdf4f97f5bc192e9b38ea61244f519b5/lib/openskill/environment.ex#L2-L5
const TEISERVER_BETA: f64 = 25.0 / 6.0;

/// Predicts the favorite's win probability in a two-team game.
pub fn favorite_win_probability(
    mu_difference: f64,
    player_count: usize,
    sigma_squared_sum: f64,
) -> f64 {
    let variance = player_count as f64 * TEISERVER_BETA.powi(2) + sigma_squared_sum;
    let z = mu_difference.abs() / variance.sqrt();
    0.5 * (1.0 + libm::erf(z / SQRT_2))
}

#[cfg(test)]
mod tests {
    use super::favorite_win_probability;

    #[test]
    fn computes_trueskill_win_probability_independent_of_team_labels() {
        assert_eq!(favorite_win_probability(0.0, 2, 25.0), 0.5);
        for mu_difference in [-10.0, 10.0] {
            let probability = favorite_win_probability(mu_difference, 2, 25.0);
            assert!((probability - 0.9021661287281793).abs() < 1e-12);
        }
    }
}
