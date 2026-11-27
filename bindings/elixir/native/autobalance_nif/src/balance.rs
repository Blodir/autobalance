use std::collections::HashMap;

use autobalance::{BalanceError, BalanceOptions, ExpandedGroup};
use rustler::{Atom, Decoder, Error, NifMap, NifResult, Term};

rustler::atoms! {
    members,
    ratings,
    names,
    ranks,
    group_rating,
    count,
    uncertainties,
    algorithm,
    allow_groups,
    max_deviation,
    rating_lower_boundary,
    rating_upper_boundary,
    mean_diff_max,
    stddev_diff_max,
    fuzz_multiplier,
    shuffle_first_pick,
    debug_mode = "debug_mode?",
    invalid_team_count,
}

struct GroupInput(ExpandedGroup);

impl<'a> Decoder<'a> for GroupInput {
    fn decode(term: Term<'a>) -> NifResult<Self> {
        Ok(Self(ExpandedGroup {
            members: term.map_get(members())?.decode()?,
            ratings: term.map_get(ratings())?.decode()?,
            names: term.map_get(names())?.decode()?,
            ranks: term.map_get(ranks())?.decode()?,
            group_rating: term.map_get(group_rating())?.decode()?,
            count: term.map_get(count())?.decode()?,
            uncertainties: term.map_get(uncertainties())?.decode()?,
        }))
    }
}

#[derive(NifMap)]
struct GroupOutput {
    members: Vec<u64>,
    ratings: Vec<f64>,
    group_rating: f64,
    count: usize,
}

impl From<autobalance::Group> for GroupOutput {
    fn from(group: autobalance::Group) -> Self {
        Self {
            members: group.members,
            ratings: group.ratings,
            group_rating: group.group_rating,
            count: group.count,
        }
    }
}

#[derive(NifMap)]
struct BalanceOutput {
    team_groups: HashMap<usize, Vec<GroupOutput>>,
    team_players: HashMap<usize, Vec<u64>>,
    logs: Vec<String>,
}

impl From<autobalance::BalanceResult> for BalanceOutput {
    fn from(result: autobalance::BalanceResult) -> Self {
        Self {
            team_groups: result
                .team_groups
                .into_iter()
                .map(|(id, groups)| (id, groups.into_iter().map(GroupOutput::from).collect()))
                .collect(),
            team_players: result.team_players,
            logs: result.logs,
        }
    }
}

fn decode_option<'a, T: Decoder<'a>>(
    options: &HashMap<Atom, Term<'a>>,
    key: Atom,
) -> NifResult<Option<T>> {
    match options.get(&key) {
        Some(value) => value.decode(),
        None => Ok(None),
    }
}

#[rustler::nif]
fn perform(
    groups: Vec<GroupInput>,
    team_count: usize,
    options: Vec<(Atom, Term<'_>)>,
) -> NifResult<BalanceOutput> {
    let groups: Vec<_> = groups.into_iter().map(|group| group.0).collect();
    // The first occurrence of a key wins in an Elixir keyword list.
    let options = options.into_iter().rev().collect();
    let options = BalanceOptions {
        algorithm: decode_option(&options, algorithm())?,
        allow_groups: decode_option(&options, allow_groups())?,
        max_deviation: decode_option(&options, max_deviation())?,
        rating_lower_boundary: decode_option(&options, rating_lower_boundary())?,
        rating_upper_boundary: decode_option(&options, rating_upper_boundary())?,
        mean_diff_max: decode_option(&options, mean_diff_max())?,
        stddev_diff_max: decode_option(&options, stddev_diff_max())?,
        fuzz_multiplier: decode_option(&options, fuzz_multiplier())?,
        shuffle_first_pick: decode_option(&options, shuffle_first_pick())?,
        debug_mode: decode_option(&options, debug_mode())?,
    };

    autobalance::perform(&groups, team_count, &options)
        .map(BalanceOutput::from)
        .map_err(|error| match error {
            BalanceError::InvalidTeamCount => Error::Term(Box::new(invalid_team_count())),
        })
}
