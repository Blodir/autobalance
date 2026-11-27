mod replays;

use std::error::Error;
use std::path::Path;

use autobalance::{BalanceOptions, ExpandedGroup, perform};

fn main() -> Result<(), Box<dyn Error>> {
    let cache = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/matches.json");
    let matches = replays::load_matches(&cache)?;
    if matches.is_empty() {
        return Err(format!("{} contains no matches", cache.display()).into());
    }

    let options = BalanceOptions::default();
    let mut evaluated = 0;
    let mut observed_gap_sum = 0.0;
    let mut solved_gap_sum = 0.0;
    println!(
        "{:<32} {:>7} {:>12} {:>12} {:>10}",
        "Replay", "Players", "Observed gap", "Solved gap", "Change"
    );

    for replay in &matches {
        let team_count = replay.teams.len();
        if team_count < 2 {
            return Err(format!("Replay {} has fewer than two teams", replay.id).into());
        }

        let mut players: Vec<_> = replay.teams.iter().flat_map(|team| &team.players).collect();
        if players.iter().any(|player| player.rating <= 0.0) {
            continue;
        }

        let observed_gap = rating_gap(
            replay
                .teams
                .iter()
                .map(|team| team.players.iter().map(|player| player.rating).sum()),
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
        let result = perform(&groups, team_count, &options)
            .map_err(|error| format!("Autobalance failed for replay {}: {error:?}", replay.id))?;
        let solved_gap = rating_gap(
            result
                .team_groups
                .values()
                .map(|groups| groups.iter().map(|group| group.group_rating).sum()),
        );

        evaluated += 1;
        observed_gap_sum += observed_gap;
        solved_gap_sum += solved_gap;
        println!(
            "{:<32} {:>7} {:>12.2} {:>12.2} {:>+10.2}",
            replay.id,
            groups.len(),
            observed_gap,
            solved_gap,
            solved_gap - observed_gap,
        );
    }

    println!(
        "\nSkipped {} matches with a player rating of zero or below.",
        matches.len() - evaluated,
    );
    if evaluated == 0 {
        return Err("No matches had positive ratings for every player".into());
    }

    let count = evaluated as f64;
    println!(
        "Mean rating gap across {evaluated} matches was {:.2} observed and {:.2} with Autobalance.",
        observed_gap_sum / count,
        solved_gap_sum / count,
    );
    println!("Change is the solved gap minus the observed gap. Lower is better.");
    Ok(())
}

fn rating_gap(totals: impl Iterator<Item = f64>) -> f64 {
    let (lowest, highest) = totals.fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(lowest, highest), rating| (lowest.min(rating), highest.max(rating)),
    );
    highest - lowest
}
