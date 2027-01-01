use std::collections::HashMap;

use good_lp::{
    Expression, IntoAffineExpression, ProblemVariables, ResolutionError, Solution, SolverModel,
    WithTimeLimit, default_solver, variable,
};

const DEFAULT_SOLVER_TIMEOUT_SEC: f64 = 0.05;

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

#[derive(Debug)]
pub struct Group {
    pub members: Vec<u64>,
    pub ratings: Vec<f64>,
    pub group_rating: f64,
    pub count: usize,
}

#[derive(Debug, Default)]
pub struct BalanceOptions {
    // teiserver legacy args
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

    // new args
    pub solver_timeout_sec: Option<f64>,
    pub high_os_bias: Option<HighOSBias>,
    pub low_chev_bias: Option<bool>,
}

#[derive(Debug)]
pub enum HighOSBias {
    /// Log compression for mu values above match mean + std_dev
    /// Range: [0..inf], 0 is equivalent to non-compressed mu
    Logarithmic(f64),
}

#[derive(Debug, Default)]
pub struct ParsedGame {
    pub player_ids: Vec<u64>,
    pub names: Vec<String>,
    /// teiserver supplies rating = mu - sigma, so the mu here is rating + sigma
    /// this is slightly inaccurate if teiserver clips the rating at 0
    pub mus: Vec<f64>,
    pub sigmas: Vec<f64>,
    pub chevs: Vec<u64>,
    pub groups: Vec<Vec<usize>>,
    pub team_count: usize,
}

impl ParsedGame {
    pub fn from_groups(groups: &[ExpandedGroup], team_count: usize) -> Self {
        let mut game = Self {
            team_count,
            ..Self::default()
        };

        for group in groups {
            let start = game.player_ids.len();
            for (index, &player_id) in group.members.iter().enumerate() {
                let rating = group.ratings.get(index).copied().unwrap_or_default();
                let sigma = group.uncertainties.get(index).copied().unwrap_or_default();
                game.player_ids.push(player_id);
                game.names
                    .push(group.names.get(index).cloned().unwrap_or_default());
                game.mus.push(rating + sigma);
                game.sigmas.push(sigma);
                game.chevs
                    .push(group.ranks.get(index).copied().unwrap_or_default());
            }
            game.groups.push((start..game.player_ids.len()).collect());
        }

        game
    }

    /// applies rating heuristics:
    /// - players with very few hours played get deflated
    /// - mus much higher than the rest are squashed towards the mean
    fn with_adjusted_mus(self, options: &BalanceOptions) -> Self {
        let (mut first_moment, mut second_moment) = self
            .mus
            .iter()
            .fold((0.0, 0.0), |acc, mu| (acc.0 + mu, acc.1 + mu * mu));
        first_moment /= self.mus.len() as f64;
        second_moment /= self.mus.len() as f64;
        let variance = second_moment - first_moment * first_moment;
        let std_dev = f64::sqrt(variance);

        let mus = self
            .mus
            .into_iter()
            .zip(self.chevs.iter())
            .zip(self.sigmas.iter())
            .map(|((mu, chev), sigma)| {
                // weigh down low chevs
                let mut mu = match &options.low_chev_bias {
                    Some(true) => match chev {
                        // https://www.beyondallreason.info/guide/rating-and-lobby-balance
                        // starting mu: 25
                        // starting sigma: 8.33
                        // so a new player will be treated as 8.33 mu
                        // for reference max chev with 8.33mu is about 8.33-2.5 = 5.83os
                        0 => f64::max(0.0, mu - 2.0 * sigma),
                        1 => f64::max(0.0, mu - 1.0 * sigma),
                        2 => f64::max(0.0, mu - 0.5 * sigma),
                        _ => mu,
                    },
                    _ => mu,
                };

                mu = match &options.high_os_bias {
                    // log compression for ratings above one standard deviation
                    // this gives slightly higher winrates for the top players in the lobby
                    // to discourage griefing in order to get better teams
                    Some(HighOSBias::Logarithmic(strength)) => {
                        if *strength <= 0.0 {
                            return mu;
                        }
                        let threshold = first_moment + std_dev;
                        let scale = std_dev / *strength;
                        if mu > threshold && std_dev > 0.0 {
                            threshold + scale * f64::ln_1p((mu - threshold) / scale)
                        } else {
                            mu
                        }
                    }
                    None => mu,
                };

                mu
            })
            .collect();

        Self { mus: mus, ..self }
    }
}

#[derive(Debug, Default)]
pub struct BalanceResult {
    pub team_groups: HashMap<usize, Vec<Group>>,
    pub team_players: HashMap<usize, Vec<u64>>,
    pub logs: Vec<String>,
}

impl BalanceResult {
    fn from_solution(solution: BalanceSolution<'_>, logs: Vec<String>) -> Self {
        let mut team_by_player = vec![0; solution.game.player_ids.len()];
        for (team, players) in solution.teams.iter().enumerate() {
            for &player in players {
                team_by_player[player] = team + 1;
            }
        }

        let mut team_groups: HashMap<_, Vec<Group>> = (1..=solution.teams.len())
            .map(|team| (team, Vec::new()))
            .collect();
        for players in &solution.game.groups {
            let Some(&first) = players.first() else {
                continue;
            };
            let ratings: Vec<_> = players
                .iter()
                .map(|&player| solution.game.mus[player] - solution.game.sigmas[player])
                .collect();
            let group_rating = ratings.iter().sum();
            team_groups
                .get_mut(&team_by_player[first])
                .expect("the solver assigns every player to a team")
                .push(Group {
                    members: players
                        .iter()
                        .map(|&player| solution.game.player_ids[player])
                        .collect(),
                    ratings,
                    group_rating,
                    count: players.len(),
                });
        }

        let team_players = team_groups
            .iter()
            .map(|(&team, groups)| {
                let players = groups
                    .iter()
                    .flat_map(|group| group.members.iter().copied())
                    .collect();
                (team, players)
            })
            .collect();

        Self {
            team_groups,
            team_players,
            logs,
        }
    }
}

struct BalanceSolution<'a> {
    game: &'a ParsedGame,
    teams: Vec<Vec<usize>>,
}

fn solve<'a, 'b>(
    game: &'a ParsedGame,
    max_team_size: usize,
    timeout: f64,
    logs: &'b mut Vec<String>,
) -> Result<BalanceSolution<'a>, ResolutionError> {
    let team_count = game.team_count;
    let player_count = game.player_ids.len();

    //  create decision variables:
    let mut vars = ProblemVariables::new();

    // decision_vars is a 2D array where the cell [team_idx][player_idx]
    // is set to 1 iff the player with index `player_idx` belongs to the team
    // with index `team_idx`
    let decision_vars = (0..team_count)
        .map(|_t| {
            (0..player_count)
                .map(|_p| vars.add(variable().binary()))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    // upper and lower bound for the sum of each teams mus
    let upper_bound_var = vars.add(variable());
    let lower_bound_var = vars.add(variable());

    //  objective: min(upper - lower)
    let objective: Expression = upper_bound_var - lower_bound_var;
    let mut model = vars.minimise(objective.clone()).using(default_solver);

    // constraints

    //  each team has a max number of players:
    for t in 0..team_count {
        model.add_constraint(
            // sum of player variables <= max players per team
            decision_vars[t]
                .iter()
                .sum::<Expression>()
                .leq(max_team_size as f64),
        );
    }

    //  each player is assigned to exactly 1 team:
    for p in 0..player_count {
        model.add_constraint(
            // sum all pt = 1
            decision_vars.iter().map(|t| t[p]).sum::<Expression>().eq(1),
        );
    }

    // ensure all players in the same group are assigned to the same team
    for g in &game.groups {
        if g.len() > 1 {
            let first = g[0];
            for t in 0..team_count {
                for p in &g[1..] {
                    // all players in the group are equal to the first
                    // player in group
                    model.add_constraint(
                        decision_vars[t][*p]
                            .into_expression()
                            .eq(decision_vars[t][first]),
                    );
                }
            }
        }
    }

    //  upper & lower bound variables
    for t in 0..team_count {
        // sum of team mus <= upper bound, and >= lower bound
        let s = decision_vars[t]
            .iter()
            .zip(game.mus.iter())
            .map(|(p, mu)| *p * *mu)
            .sum::<Expression>();
        model.add_constraint(s.clone().geq(lower_bound_var));
        model.add_constraint(s.leq(upper_bound_var));
    }

    let solution = model.with_time_limit(timeout).solve()?;

    let mut solution_teams = vec![vec![]; team_count];
    for t in 0..team_count {
        for p in 0..player_count {
            if solution.value(decision_vars[t][p]) > 0.5 {
                solution_teams[t].push(p);
            }
        }
    }

    let status = solution.status();
    let inner = solution.into_inner();
    let stats = inner.stats();
    logs.push(format!("Solve time: {:.2} ms", stats.elapsed.as_secs_f64() * 1_000.0));
    logs.push(format!("Status: {status:?}"));

    Ok(BalanceSolution {
        game,
        teams: solution_teams,
    })
}

fn round_robin(game: &ParsedGame) -> BalanceSolution<'_> {
    let mut teams = vec![Vec::new(); game.team_count];
    for player in 0..game.player_ids.len() {
        teams[player % game.team_count].push(player);
    }
    BalanceSolution { game, teams }
}

pub fn perform(
    groups: &[ExpandedGroup],
    team_count: usize,
    options: &BalanceOptions,
) -> BalanceResult {
    if team_count == 0 {
        return BalanceResult::default();
    }

    let timeout = options
        .solver_timeout_sec
        .unwrap_or(DEFAULT_SOLVER_TIMEOUT_SEC);

    let mut logs: Vec<String> = vec![
        "Algorithm: MIP-solver".into(),
        "---------------------".into(),
        format!("Time limit: {}", timeout),
        format!("Low chev bias: {:?}", options.low_chev_bias),
        format!("High OS bias: {:?}", options.high_os_bias),
        "---------------------".into(),
    ];

    let mut game = ParsedGame::from_groups(groups, team_count).with_adjusted_mus(options);

    logs.extend([
        format!("Teams: {}", game.team_count),
        format!("Groups: {}", game.groups.len()),
        "---------------------".into(),
    ]);

    let player_count = game.player_ids.len();
    if team_count == 1 || player_count == 0 {
        return BalanceResult::from_solution(round_robin(&game), logs);
    }

    let max_team_size = player_count.div_ceil(team_count);
    // if there are less players than teams, we don't need the solver at all
    let needs_solver = player_count > team_count;
    if needs_solver
        // all groups should fit into the max team size
        && game.groups.iter().all(|group| group.len() <= max_team_size)
        && let Ok(solution) = solve(&game, max_team_size, timeout, &mut logs)
    {
        logs.push("Solver succeeded with groups intact.".into());
        return BalanceResult::from_solution(solution, logs);
    }

    // break apart groups
    game.groups = (0..player_count).map(|player| vec![player]).collect();
    if needs_solver && let Ok(solution) = solve(&game, max_team_size, timeout, &mut logs) {
        logs.push("Solver succeeded, but groups were disbanded.".into());
        return BalanceResult::from_solution(solution, logs);
    }

    logs.push(
        if needs_solver {
            "Solver failed to find a satisfying solution.".into()
        } else {
            "Solver was not necessary.".into()
        }
    );

    BalanceResult::from_solution(round_robin(&game), logs)
}

#[cfg(test)]
mod tests {}
