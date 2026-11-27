use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

const REPLAYS_URL: &str = "https://api.bar-rts.com/replays";
const REPLAY_FILTER: &str = "page=1&limit=100&preset=team&hasBots=false&endedNormally=true";

#[derive(Deserialize, Serialize)]
pub struct Match {
    pub id: String,
    pub teams: Vec<Team>,
}

#[derive(Deserialize, Serialize)]
pub struct Team {
    pub id: u64,
    pub players: Vec<Player>,
}

#[derive(Deserialize, Serialize)]
pub struct Player {
    pub id: u64,
    pub name: String,
    pub rank: u64,
    pub rating: f64,
    pub uncertainty: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_mean: Option<f64>,
}

#[derive(Deserialize)]
struct ReplayList {
    data: Vec<ReplaySummary>,
}

#[derive(Deserialize)]
struct ReplaySummary {
    id: String,
}

#[derive(Deserialize)]
struct Replay {
    #[serde(rename = "AllyTeams")]
    teams: Vec<ReplayTeam>,
}

#[derive(Deserialize)]
struct ReplayTeam {
    #[serde(rename = "allyTeamId")]
    id: u64,
    #[serde(rename = "Players")]
    players: Vec<ReplayPlayer>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReplayPlayer {
    player_id: u64,
    name: String,
    rank: Option<u64>,
    skill: Option<String>,
    skill_uncertainty: Option<f64>,
}

impl ReplayPlayer {
    fn into_player(self) -> Option<Player> {
        let skill = self.skill.as_deref()?.trim();
        let rating = skill
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
            .unwrap_or(skill)
            .trim()
            .parse::<f64>()
            .ok()?;
        let uncertainty = self.skill_uncertainty?;
        if !rating.is_finite() || !uncertainty.is_finite() || uncertainty < 0.0 {
            return None;
        }

        // BAR floors its match rating at zero, so zero cannot be inverted.
        let estimated_mean =
            (rating > 0.0).then(|| ((rating + uncertainty) * 100.0).round() / 100.0);
        Some(Player {
            id: self.player_id,
            name: self.name,
            rank: self.rank.unwrap_or_default(),
            rating,
            uncertainty,
            estimated_mean,
        })
    }
}

impl Replay {
    fn into_match(self, id: String) -> Option<Match> {
        if self.teams.len() < 2 || self.teams.iter().any(|team| team.players.is_empty()) {
            return None;
        }

        let teams = self
            .teams
            .into_iter()
            .map(|team| {
                let players = team
                    .players
                    .into_iter()
                    .map(ReplayPlayer::into_player)
                    .collect::<Option<Vec<_>>>()?;
                Some(Team {
                    id: team.id,
                    players,
                })
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Match { id, teams })
    }
}

pub fn load_matches(path: &Path) -> Result<Vec<Match>, Box<dyn Error>> {
    match fs::read(path) {
        Ok(contents) => return parse_cache(&contents, path),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not read {}: {error}", path.display()).into()),
    }

    let directory = path.parent().expect("cache path should have a parent");
    fs::create_dir_all(directory)?;
    let matches = download_matches()?;
    let mut temporary = NamedTempFile::new_in(directory)?;
    {
        let mut output = BufWriter::new(temporary.as_file_mut());
        serde_json::to_writer_pretty(&mut output, &matches)?;
        writeln!(output)?;
        output.flush()?;
    }

    match temporary.persist_noclobber(path) {
        Ok(_) => {
            eprintln!("Saved {} replays to {}", matches.len(), path.display());
            Ok(matches)
        }
        Err(error) if error.error.kind() == ErrorKind::AlreadyExists => {
            parse_cache(&fs::read(path)?, path)
        }
        Err(error) => Err(format!("Could not write {}: {error}", path.display()).into()),
    }
}

fn parse_cache(contents: &[u8], path: &Path) -> Result<Vec<Match>, Box<dyn Error>> {
    serde_json::from_slice(contents)
        .map_err(|error| format!("Could not parse {}: {error}", path.display()).into())
}

fn download_matches() -> Result<Vec<Match>, Box<dyn Error>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let list: ReplayList = agent
        .get(format!("{REPLAYS_URL}?{REPLAY_FILTER}"))
        .call()?
        .body_mut()
        .read_json()?;

    eprintln!("Downloading details for {} BAR replays", list.data.len());
    let mut seen = HashSet::new();
    let mut matches = Vec::new();
    for ReplaySummary { id } in list.data {
        if !seen.insert(id.clone()) {
            continue;
        }

        let mut response = match agent.get(format!("{REPLAYS_URL}/{id}")).call() {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => {
                eprintln!("Skipping {id}: replay details unavailable");
                continue;
            }
            Err(error) => return Err(format!("Could not download replay {id}: {error}").into()),
        };
        let replay: Replay = response
            .body_mut()
            .read_json()
            .map_err(|error| format!("Could not parse replay {id}: {error}"))?;
        match replay.into_match(id.clone()) {
            Some(replay) => matches.push(replay),
            None => eprintln!("Skipping {id}: missing player ratings or incomplete teams"),
        }
    }

    if matches.is_empty() {
        return Err("The BAR replay list contained no complete rated matches".into());
    }

    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::ReplayPlayer;

    #[test]
    fn decodes_formatted_match_rating_and_estimates_mean() {
        let data = r#"{"playerId":11,"name":"Example","rank":3,"skill":"[23.81]","skillUncertainty":7.47}"#;
        let player = serde_json::from_str::<ReplayPlayer>(data)
            .unwrap()
            .into_player()
            .unwrap();

        assert_eq!(player.rating, 23.81);
        assert_eq!(player.uncertainty, 7.47);
        assert_eq!(player.estimated_mean, Some(31.28));
    }

    #[test]
    fn keeps_zero_rating_without_estimating_mean() {
        let data =
            r#"{"playerId":0,"name":"Example","rank":0,"skill":"0","skillUncertainty":8.33}"#;
        let player = serde_json::from_str::<ReplayPlayer>(data)
            .unwrap()
            .into_player()
            .unwrap();

        assert_eq!(player.rating, 0.0);
        assert_eq!(player.estimated_mean, None);
    }
}
