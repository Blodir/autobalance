mod replays;

use std::collections::HashMap;
use std::error::Error;
use std::f64::consts::SQRT_2;
use std::path::Path;

use autobalance::{BalanceOptions, ExpandedGroup, perform};

// Teiserver's pinned OpenSkill fork sets beta to half the initial sigma (25 / 3).
// https://github.com/beyond-all-reason/openskill.ex/blob/702fc16bfdf4f97f5bc192e9b38ea61244f519b5/lib/openskill/environment.ex#L2-L5
const TEISERVER_BETA: f64 = 25.0 / 6.0;

fn main() -> Result<(), Box<dyn Error>> {
    let cache = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/matches.json");
    let matches = replays::load_matches(&cache)?;
    if matches.is_empty() {
        return Err(format!("{} contains no matches", cache.display()).into());
    }

    let options = BalanceOptions::default();
    let mut evaluated = 0;
    let mut skipped_team_count = 0;
    let mut skipped_rating = 0;
    let mut observed_distance_sum = 0.0;
    let mut solved_distance_sum = 0.0;
    println!(
        "{:<32} {:>7} {:>12} {:>12} {:>12}",
        "Replay", "Players", "Observed win", "Solved win", "Change (pp)"
    );

    for replay in &matches {
        let [first_team, second_team] = replay.teams.as_slice() else {
            skipped_team_count += 1;
            continue;
        };

        let mut players: Vec<_> = replay.teams.iter().flat_map(|team| &team.players).collect();
        if players.iter().any(|player| player.rating <= 0.0) {
            skipped_rating += 1;
            continue;
        }

        let player_mus: HashMap<_, _> = players
            .iter()
            .map(|player| (player.id, player.rating + player.uncertainty))
            .collect();
        if player_mus.len() != players.len() {
            return Err(format!("Replay {} has duplicate player IDs", replay.id).into());
        }

        let [observed_first, observed_second] = [first_team, second_team].map(|team| {
            team.players
                .iter()
                .map(|player| player_mus[&player.id])
                .sum::<f64>()
        });
        let sigma_squared_sum = players
            .iter()
            .map(|player| player.uncertainty.powi(2))
            .sum();
        let observed_win = favorite_win_probability(
            observed_first - observed_second,
            players.len(),
            sigma_squared_sum,
        );
        // Use an input order independent of the observed teams.
        players.sort_unstable_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        let groups: Vec<_> = players
            .into_iter()
            .map(|player| ExpandedGroup {
                members: vec![player.id],
                ratings: vec![player.rating],
                names: vec![player.name.clone()],
                ranks: vec![player.rank],
                group_rating: player.rating,
                count: 1,
                uncertainties: vec![player.uncertainty],
            })
            .collect();
        let result = perform(&groups, 2, &options);
        let [solved_first, solved_second] = [1, 2].map(|team| {
            result.team_players[&team]
                .iter()
                .map(|id| player_mus[id])
                .sum::<f64>()
        });
        let solved_win = favorite_win_probability(
            solved_first - solved_second,
            groups.len(),
            sigma_squared_sum,
        );

        evaluated += 1;
        observed_distance_sum += observed_win - 0.5;
        solved_distance_sum += solved_win - 0.5;
        println!(
            "{:<32} {:>7} {:>11.2}% {:>11.2}% {:>+12.2}",
            replay.id,
            groups.len(),
            observed_win * 100.0,
            solved_win * 100.0,
            (solved_win - observed_win) * 100.0,
        );
    }

    println!(
        "\nSkipped {skipped_rating} matches with a player rating of zero or below and {skipped_team_count} without exactly two teams."
    );
    if evaluated == 0 {
        return Err("No two-team matches had positive ratings for every player".into());
    }

    let count = evaluated as f64;
    println!(
        "Mean distance from 50% across {evaluated} matches was {:.2} pp observed and {:.2} pp with Autobalance.",
        observed_distance_sum / count * 100.0,
        solved_distance_sum / count * 100.0,
    );
    println!(
        "Win probabilities are for each split's favorite. Negative change means a closer match."
    );
    Ok(())
}

fn favorite_win_probability(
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
