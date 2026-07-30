use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct DinkDonk {
    client: Client,
    base_url: String,
    api_key: String,
}
impl DinkDonk {
    pub fn new(api_key: &str) -> Result<Self> {
        Ok(Self {
            client: Client::new(),
            base_url: "https://dinkdonk.mov/api".to_owned(),
            api_key: api_key.to_owned(),
        })
    }
    pub async fn create_poll(&self, poll: PollCreate) -> Result<ApiResult> {
        let url = format!("{}/create", self.base_url);

        let options: Vec<String> = poll
            .options
            .iter()
            .map(|opt| serde_json::to_string(opt))
            .collect::<Result<Vec<String>, _>>()?;
        let poll_type_raw = match poll.poll_type {
            PollType::SingleChoice => "single_choice",
            _ => "",
        };
        let result_state_raw = match poll.result_state {
            PollResultState::Public => "public",
            _ => "",
        };

        let mut form = vec![
            ("apiKey", self.api_key.clone()),
            ("title", poll.title),
            ("options", serde_json::to_string(&options)?),
            ("type", poll_type_raw.to_owned()),
            ("resultState", result_state_raw.to_owned()),
            ("duration", poll.duration.to_string()),
            ("randomize", poll.randomize.unwrap_or(false).to_string()),
            ("broadcast", poll.broadcast.unwrap_or(false).to_string()),
        ];
        if let Some(max_options) = poll.max_options {
            form.push(("maxOptions", max_options.to_string()));
        }
        if let Some(max_points) = poll.max_points {
            form.push(("maxPoints", max_points.to_string()));
        }

        let response = self.client.post(&url).form(&form).send().await?;
        response.error_for_status_ref()?;

        let result: ApiResult = response.json().await?;

        Ok(result)
    }
    pub async fn get_poll(&self, poll_id: &str) -> Result<ApiResult> {
        let url = format!("{}/poll/{}", self.base_url, poll_id);
        let response = self
            .client
            .get(&url)
            .query(&[("apiKey", &self.api_key)])
            .send()
            .await?;
        response.error_for_status_ref()?;
        Ok(response.json().await?)
    }
    pub async fn get_poll_serdevalue(&self, poll_id: &str) -> Result<serde_json::Value> {
        let url = format!("{}/poll/{}", self.base_url, poll_id);
        let response = self
            .client
            .get(&url)
            .query(&[("apiKey", &self.api_key)])
            .send()
            .await?;
        response.error_for_status_ref()?;
        Ok(response.json().await?)
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum OptionType {
    Basic,
    Movie,
    Tv,
}

#[derive(Deserialize, Serialize)]
pub struct PollOption {
    id: i64,
    #[serde(rename = "type")]
    option_type: OptionType,
    option: OptionData,
    #[serde(rename = "subOptions")]
    sub_options: Option<Vec<PollOption>>,
}
#[derive(Deserialize, Serialize)]
#[serde(untagged, rename_all = "snake_case")]
pub enum OptionData {
    Basic(BasicOption),
    Movie(MovieOption),
    Tv(TvOption),
}

#[derive(Deserialize, Serialize)]
pub struct BasicOption {
    id: i64,
    title: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieOption {
    tmdb_id: i64,
    title: String,
    year: Option<String>,
    imdb_id: Option<String>,
    runtime: Option<String>,
    genres: Option<Vec<String>>,
    img: Option<String>,
    languages: Option<Vec<String>>,
    rating: Option<f64>,
    votes: Option<i64>,
    last_watched: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct TvOption {
    #[serde(rename = "tmdbId")]
    tmdb_id: i64,
    title: String,
    #[serde(rename = "imdbId")]
    imdb_id: Option<String>,
    subtitle: Option<String>,
    genres: Option<String>,
    img: Option<String>,
    rating: Option<f64>,
    votes: Option<i64>,
    runtime: Option<String>,
    #[serde(rename = "lastWatched")]
    last_watched: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct CreateBasicOption {
    #[serde(rename = "type")]
    option_type: OptionType, // Always Basic
    name: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct CreateMovieOption {
    #[serde(rename = "type")]
    option_type: OptionType, // Always Movie
    pub tmdb_id: i64,
    pub title: String,
    imdb_id: Option<String>,
    last_watched: Option<String>,
    poster_path: Option<String>,
    release_date: Option<String>,
    vote_average: Option<f64>,
    vote_count: Option<i64>,
    genres: Option<Vec<String>>,
    runtime: Option<i64>,
}

#[derive(Deserialize, Serialize)]
pub struct CreateTvSeasonOption {
    tmdb_id: i64,
    name: String,
    season_number: i64,
    episode_count: i64,
    release_date: Option<String>,
    poster_path: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct CreateTvOption {
    #[serde(rename = "type")]
    option_type: OptionType, //Always TV
    tmdb_id: i64,
    name: String,
    imdb_id: Option<String>,
    poster_path: Option<String>,
    release_date: Option<String>,
    vote_average: Option<f64>,
    vote_count: Option<i64>,
    genres: Option<Vec<String>>,
    seasons: Vec<CreateTvSeasonOption>,
    selected_season: Option<i64>,
    selected_start_episode: Option<i64>,
    selected_end_episode: Option<i64>,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum CreateOption {
    CreateBasicOption(CreateBasicOption),
    CreateMovieOption(CreateMovieOption),
    CreateTvOption(CreateTvOption),
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PollType {
    SingleChoice,
    MultiChoice,
    RankedChoice,
    InstantRunoff,
}
impl std::fmt::Display for PollType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SingleChoice => write!(f, "single_choice"),
            Self::MultiChoice => write!(f, "multi_choice"),
            Self::RankedChoice => write!(f, "ranked_choice"),
            Self::InstantRunoff => write!(f, "instant_runoff"),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PollResultState {
    Public,
    Conductor,
    Admin,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Poll {
    id: String,
    title: String,
    creator: String,
    end_time: i64,
    create_time: i64,
    #[serde(rename = "type")]
    poll_type: PollType,
    result_state: PollResultState,
    options: Vec<PollOption>,
}
#[derive(Deserialize, Serialize)]
pub struct ResultOption {
    id: i64,
    title: String,
    votes: i64,
    #[serde(rename = "subOptions")]
    sub_options: Option<Vec<ResultOption>>,
}
#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum PollResult {
    InstantRunoff(InstantRunoffPollResult),
    Standard(StandardPollResult),
}

#[derive(Deserialize, Serialize)]
pub struct StandardPollResult {
    poll: StandardPoll,
    results: Option<Vec<ResultOption>>,
}

#[derive(Deserialize, Serialize)]
pub struct StandardPoll {
    #[serde(flatten)]
    poll: Poll,
    points: Option<i64>,
    users: Option<i64>,
}

#[derive(Deserialize, Serialize)]
pub struct InstantRunoffPollResult {
    poll: InstantRunoffPoll,
    results: Option<Vec<InstantRunoffRound>>,
}

#[derive(Deserialize, Serialize)]
pub struct InstantRunoffPoll {
    #[serde(flatten)]
    poll: Poll,
    points: Option<i64>,
    users: Option<i64>,
}
#[derive(Deserialize, Serialize)]
pub struct InstantRunoffRound {
    round: i64,
    options: Option<Vec<ResultOption>>,
    eliminated: Option<Vec<ResultOption>>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rating {
    id: String,
    creator: String,
    end_time: i64,
    create_time: i64,
    option: PollOption,
}

#[derive(Deserialize, Serialize)]
pub struct RatingResult {
    rating: Rating,
    results: ResultsRating,
}

#[derive(Deserialize, Serialize)]
pub struct ResultsRating {
    not_watched: i64,
    scores: Vec<i64>,
    average: i64,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PollCreate {
    title: String,
    options: Vec<CreateOption>,
    #[serde(rename = "type")]
    poll_type: PollType,
    result_state: PollResultState,
    duration: i64,
    max_options: Option<i64>,
    max_points: Option<i64>,
    randomize: Option<bool>,
    broadcast: Option<bool>,
}
#[derive(Deserialize, Serialize)]
pub struct ApiResult {
    code: i64,
    status: String,
    data: PollData,
}
impl ApiResult {
    pub fn poll(&self) -> Option<&Poll> {
        match &self.data {
            PollData::Poll(p) => Some(p),
            PollData::PollResult(result) => match result {
                PollResult::Standard(s) => Some(&s.poll.poll),
                PollResult::InstantRunoff(i) => Some(&i.poll.poll),
            },
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum PollData {
    PollResult(PollResult),
    Poll(Poll),
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::env;

    fn setup() -> DinkDonk {
        dotenvy::dotenv().ok();
        let api_key = env::var("DINKDONK_API").unwrap();
        DinkDonk::new(&api_key).unwrap()
    }

    fn basic_poll() -> PollCreate {
        PollCreate {
            title: "Test Poll".to_owned(),
            options: vec![
                CreateOption::CreateBasicOption(CreateBasicOption {
                    option_type: OptionType::Basic,
                    name: "Option A".to_owned(),
                }),
                CreateOption::CreateBasicOption(CreateBasicOption {
                    option_type: OptionType::Basic,
                    name: "Option B".to_owned(),
                }),
            ],
            poll_type: PollType::SingleChoice,
            result_state: PollResultState::Public,
            duration: 1,
            max_options: None,
            max_points: None,
            randomize: Some(false),
            broadcast: Some(false),
        }
    }
    async fn test_create_poll() -> Result<()> {
        let client = setup();
        let result = client.create_poll(basic_poll()).await?;
        assert_eq!(result.code, 200);
        assert_eq!(result.status, "OK");
        Ok(())
    }
    async fn test_create_and_get_poll() -> Result<()> {
        let client = setup();

        let created = client.create_poll(basic_poll()).await?;
        assert_eq!(created.code, 200);

        let poll_id = match &created.data {
            PollData::Poll(poll) => poll.id.clone(),
            _ => anyhow::bail!("Expected Poll in response data"),
        };

        let fetched = client.get_poll(&poll_id).await?;
        assert_eq!(fetched.code, 200);

        Ok(())
    }
    #[tokio::test]
    async fn test_get_poll() -> Result<()> {
        let client = setup();
        let poll_id = "dWTwa";

        let fetched = client.get_poll(poll_id).await?;
        assert_eq!(fetched.code, 200);

        let poll = fetched.poll().unwrap();

        println!("{}", poll.creator);

        Ok(())
    }
}
