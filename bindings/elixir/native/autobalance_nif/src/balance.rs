use std::collections::HashMap;
use std::time::{Duration, Instant};

use autobalance::{BalanceOptions, ExpandedGroup, HighOSBias};
use rustler::types::atom::nil;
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
    solver_timeout_sec,
    high_os_bias,
    logarithmic,
    low_chev_bias,
}

struct GroupInput(ExpandedGroup);

impl<'a> Decoder<'a> for GroupInput {
    fn decode(term: Term<'a>) -> NifResult<Self> {
        let members = term.map_get(members())?.decode()?;
        Ok(Self(ExpandedGroup {
            members,
            ratings: decode_group_field(term, ratings())?,
            names: decode_group_field(term, names())?,
            ranks: decode_group_field(term, ranks())?,
            group_rating: decode_group_field(term, group_rating())?,
            count: decode_group_field(term, count())?,
            uncertainties: decode_group_field(term, uncertainties())?,
        }))
    }
}

fn decode_group_field<'a, T: Decoder<'a> + Default>(map: Term<'a>, key: Atom) -> NifResult<T> {
    match map.map_get(key) {
        Ok(value) => value.decode(),
        Err(Error::BadArg) => Ok(T::default()),
        Err(error) => Err(error),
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

fn decode_high_os_bias(term: Option<&Term<'_>>) -> NifResult<Option<HighOSBias>> {
    let Some(term) = term else {
        return Ok(None);
    };

    match term.decode::<Atom>() {
        Ok(mode) if mode == nil() => return Ok(None),
        Ok(mode) if mode == logarithmic() => return Ok(Some(HighOSBias::Logarithmic(1.0))),
        _ => {}
    }

    match term.decode::<(Atom, f64)>() {
        Ok((mode, strength))
            if mode == logarithmic() && strength.is_finite() && strength >= 0.0 =>
        {
            Ok(Some(HighOSBias::Logarithmic(strength)))
        }
        _ => Err(Error::Term(Box::new("unsupported value for high_os_bias"))),
    }
}

#[rustler::nif(schedule = "DirtyCpu")]
fn perform(
    groups: Vec<GroupInput>,
    team_count: usize,
    options: Vec<(Atom, Term<'_>)>,
) -> NifResult<BalanceOutput> {
    let groups: Vec<_> = groups.into_iter().map(|group| group.0).collect();
    // The first occurrence of a key wins in an Elixir keyword list.
    let options = options.into_iter().rev().collect();
    let solver_timeout_sec = decode_option::<f64>(&options, solver_timeout_sec())?;
    if let Some(seconds) = solver_timeout_sec {
        let deadline = Duration::try_from_secs_f64(seconds)
            .ok()
            .and_then(|duration| Instant::now().checked_add(duration));
        if deadline.is_none() {
            return Err(Error::Term(Box::new(
                "unsupported value for solver_timeout_sec",
            )));
        }
    }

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
        solver_timeout_sec,
        high_os_bias: decode_high_os_bias(options.get(&high_os_bias()))?,
        low_chev_bias: decode_option(&options, low_chev_bias())?,
    };

    let result = autobalance::perform(&groups, team_count, &options);
    Ok(BalanceOutput::from(result))
}
