use std::collections::HashMap;

/// An input group with player details in the same order as `members`.
#[derive(Debug)]
pub struct ExpandedGroup {
    pub members: Vec<u64>,
    pub ratings: Vec<f64>,
    pub names: Vec<String>,
    pub ranks: Vec<u64>,
    pub group_rating: f64,
    pub count: usize,
    pub uncertainties: Vec<f64>,
}

/// A group assigned to a team.
#[derive(Debug)]
pub struct Group {
    pub members: Vec<u64>,
    pub ratings: Vec<f64>,
    pub group_rating: f64,
    pub count: usize,
}

/// Options supplied by the caller. `None` leaves the choice to the algorithm.
#[derive(Debug, Default)]
pub struct BalanceOptions {
    pub algorithm: Option<String>,
    pub allow_groups: Option<bool>,
    pub max_deviation: Option<f64>,
    pub rating_lower_boundary: Option<f64>,
    pub rating_upper_boundary: Option<f64>,
    pub mean_diff_max: Option<f64>,
    pub stddev_diff_max: Option<f64>,
    pub fuzz_multiplier: Option<f64>,
    pub shuffle_first_pick: Option<bool>,
    pub debug_mode: Option<bool>,
}

/// The algorithm's assignments and logs, before balance statistics are calculated.
#[derive(Debug)]
pub struct BalanceResult {
    pub team_groups: HashMap<usize, Vec<Group>>,
    pub team_players: HashMap<usize, Vec<u64>>,
    pub logs: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BalanceError {
    InvalidTeamCount,
}

/// Assigns whole groups to teams in input order, cycling from team 1 to `team_count`.
pub fn perform(
    groups: &[ExpandedGroup],
    team_count: usize,
    _options: &BalanceOptions,
) -> Result<BalanceResult, BalanceError> {
    if team_count == 0 {
        return Err(BalanceError::InvalidTeamCount);
    }

    let mut team_groups: HashMap<_, Vec<Group>> =
        (1..=team_count).map(|id| (id, Vec::new())).collect();

    for (index, group) in groups.iter().enumerate() {
        let team_id = index % team_count + 1;
        team_groups.entry(team_id).or_default().push(Group {
            members: group.members.clone(),
            ratings: group.ratings.clone(),
            group_rating: group.group_rating,
            count: group.count,
        });
    }

    let team_players = team_groups
        .iter()
        .map(|(&team_id, groups)| {
            let players = groups
                .iter()
                .flat_map(|group| group.members.iter().copied())
                .collect();
            (team_id, players)
        })
        .collect();

    Ok(BalanceResult {
        team_groups,
        team_players,
        logs: Vec::new(),
    })
}
