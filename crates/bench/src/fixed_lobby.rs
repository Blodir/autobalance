use std::time::Instant;

use autobalance::{BalanceOptions, ExpandedGroup, perform};

use crate::favorite_win_probability;

// Use the parser's default for missing uncertainty.
const UNCERTAINTY: f64 = 0.0;

/// Runs a fixed 8v8 lobby of solo players in listed team order.
pub fn run_fixed_lobby(players: &[(&str, f64, u64); 16]) {
    let groups: Vec<_> = players
        .iter()
        .enumerate()
        .map(|(index, &(name, rating, chevs))| ExpandedGroup {
            members: vec![index as u64],
            ratings: vec![rating],
            names: vec![name.to_owned()],
            ranks: vec![chevs],
            group_rating: rating,
            count: 1,
            uncertainties: vec![UNCERTAINTY],
        })
        .collect();

    let options = BalanceOptions::default();
    let start = Instant::now();
    let result = perform(&groups, 2, &options);
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    let team_size = players.len() / 2;
    assert_eq!(result.team_players.len(), 2);
    let [first, second] = [1, 2].map(|team| &result.team_players[&team]);
    assert_eq!(first.len(), team_size);
    assert_eq!(second.len(), team_size);
    let mut assigned: Vec<_> = first.iter().chain(second).copied().collect();
    assigned.sort_unstable();
    assert!(assigned.into_iter().eq(0..players.len() as u64));

    println!("Assumed player uncertainty = {UNCERTAINTY:.2}");
    let balanced_ratings = [1, 2].map(|team| {
        println!("\nTeam {team}");
        println!(
            "{:<23} {:>8} {:>5} {:>10}",
            "Player", "Rating", "Chevs", "Adjusted"
        );

        let mut rating_total = 0.0;
        let mut adjusted_total = 0.0;
        for group in &result.team_groups[&team] {
            let (name, rating, chevs) = players[group.members[0] as usize];
            let adjusted = group.ratings[0];
            println!("{name:<23} {rating:>8.2} {chevs:>5} {adjusted:>10.2}");
            rating_total += rating;
            adjusted_total += adjusted;
        }
        println!(
            "{:<23} {rating_total:>8.2} {:>5} {adjusted_total:>10.2}",
            "Total", ""
        );
        rating_total
    });

    let (listed_first, listed_second) = players.split_at(team_size);
    let listed_ratings = [listed_first, listed_second]
        .map(|team| team.iter().map(|&(_, rating, _)| rating).sum::<f64>());
    let sigma_squared_sum = players.len() as f64 * UNCERTAINTY.powi(2);

    println!();
    for (label, [first_rating, second_rating]) in [
        ("Listed split (first 8 vs. last 8)", listed_ratings),
        ("Autobalance", balanced_ratings),
    ] {
        let gap = (first_rating - second_rating).abs();
        let favorite_win = favorite_win_probability(gap, players.len(), sigma_squared_sum);
        println!(
            "{label}: {first_rating:.2} vs. {second_rating:.2}, gap {gap:.2}, favorite {:.2}%",
            favorite_win * 100.0
        );
    }
    println!("Balance time: {elapsed_ms:.2} ms");
}
