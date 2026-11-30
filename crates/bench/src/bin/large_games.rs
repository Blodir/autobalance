use std::time::Instant;

use autobalance::{BalanceOptions, ExpandedGroup, perform};
use bench::favorite_win_probability;

fn main() {
    let mut rng = fastrand::Rng::with_seed(42);
    let options = BalanceOptions::default();

    println!(
        "{:>7} {:>11} {:>12} {:>13} {:>12}",
        "Players", "Team sizes", "Mu gap", "Favorite win", "Balance (ms)"
    );

    for player_count in [50, 100, 200, 400, 800] {
        let groups: Vec<_> = (0..player_count)
            .map(|player| {
                let rating = f64::from(rng.u32(500..=4500)) / 100.0;
                let uncertainty = f64::from(rng.u32(100..=830)) / 100.0;
                ExpandedGroup {
                    members: vec![player as u64],
                    ratings: vec![rating],
                    names: Vec::new(),
                    ranks: Vec::new(),
                    group_rating: rating,
                    count: 1,
                    uncertainties: vec![uncertainty],
                }
            })
            .collect();

        let start = Instant::now();
        let result = perform(&groups, 2, &options);
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

        assert_eq!(result.team_players.len(), 2);
        let [first, second] = [1, 2].map(|team| &result.team_players[&team]);
        assert_eq!(first.len(), player_count / 2);
        assert_eq!(second.len(), player_count / 2);
        let mut assigned: Vec<_> = first.iter().chain(second).copied().collect();
        assigned.sort_unstable();
        assert!(assigned.into_iter().eq(0..player_count as u64));

        let sum_mu = |team: &[u64]| {
            team.iter()
                .map(|&id| {
                    let player = &groups[id as usize];
                    player.ratings[0] + player.uncertainties[0]
                })
                .sum::<f64>()
        };
        let mu_gap = (sum_mu(first) - sum_mu(second)).abs();
        let sigma_squared_sum = groups
            .iter()
            .map(|player| player.uncertainties[0].powi(2))
            .sum();
        let favorite_win = favorite_win_probability(mu_gap, player_count, sigma_squared_sum);
        let team_sizes = format!("{}/{}", first.len(), second.len());

        println!(
            "{player_count:>7} {team_sizes:>11} {mu_gap:>12.2} {:>12.2}% {elapsed_ms:>12.2}",
            favorite_win * 100.0,
        );
    }
}
