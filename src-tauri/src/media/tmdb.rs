use anyhow::Result;
use reqwest::{header, Client};
use serde::{Deserialize, Serialize};

use crate::clean_string;

pub struct TMDB {
    client: Client,
    base_url: String,
}
impl TMDB {
    pub fn new(bearer_token: &str) -> Result<Self> {
        let mut headers = header::HeaderMap::new();
        let auth = header::HeaderValue::from_str(&format!("Bearer {}", bearer_token))?;
        headers.insert(header::AUTHORIZATION, auth);

        let client = Client::builder().default_headers(headers).build()?;

        Ok(Self {
            client,
            base_url: "https://api.themoviedb.org/3".to_owned(),
        })
    }
    pub async fn get_movie_details(&self, tmdb_id: u64) -> Result<MovieDetails> {
        let url = format!("{}/movie/{}", &self.base_url, tmdb_id);

        let resp: MovieDetails = self.client.get(&url).send().await?.json().await?;

        Ok(resp)
    }
    pub async fn get_movie_keywords(&self, tmdb_id: u64) -> Result<Keywords> {
        let url = format!("{}/movie/{}", &self.base_url, tmdb_id);

        let resp: Keywords = self.client.get(&url).send().await?.json().await?;

        Ok(resp)
    }
    pub async fn search(&self, title: String, year: Option<String>) -> Result<MovieSearch> {
        let mut params = vec![("query", title)];
        if let Some(year) = year {
            params.push(("year", year));
        }
        let url = format!("{}/search/movie", self.base_url);

        let resp: MovieSearch = self
            .client
            .get(&url)
            .query(&params)
            .send()
            .await?
            .json()
            .await?;

        Ok(resp)
    }
    fn pick_best(
        movies: Vec<MovieSearchDetails>,
        query: &str,
        year: Option<i32>,
    ) -> Option<MovieSearchDetails> {
        let query = clean_string(query);

        movies.into_iter().max_by(|a, b| {
            Self::score(a, &query, year)
                .partial_cmp(&Self::score(b, &query, year))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    fn score(movie: &MovieSearchDetails, query: &str, year: Option<i32>) -> f64 {
        let title = clean_string(&movie.title);
        let release_year: Option<i32> = movie
            .release_date
            .split("-")
            .next()
            .and_then(|y| y.parse().ok());
        let mut score = 0.0;

        if title == query {
            score += 1000.0;
        } else if title.starts_with(query) {
            score += 500.0;
        } else if title.contains(query) {
            score += 200.0;
        }
        if let (Some(year), Some(release_year)) = (year, release_year) {
            let diff = (release_year - year).abs() as f64;
            score += 300.0 * (-diff / 2.0).exp();
        }

        if movie.vote_count > 0 {
            score += (movie.vote_count as f64).log10() * 30.0;
        }
        score += movie.popularity.log10().max(0.0) * 20.0;

        if movie.vote_count > 20 {
            score += (movie.vote_average - 5.0) * 10.0;
        }

        score
    }
}

#[derive(Deserialize, Serialize)]
pub struct MovieDetails {
    adult: bool,
    genres: Vec<Genre>,
    id: i64,
    imdb_id: String,
    original_language: String,
    popularity: f64,
    release_date: String,
    runtime: i64,
    status: String,
    title: String,
    vote_average: f64,
    vote_count: i64,
}
#[derive(Deserialize, Serialize)]
pub struct Genre {
    id: i64,
    name: String,
}
#[derive(Deserialize, Serialize)]
pub struct MovieSearch {
    results: Vec<MovieSearchDetails>,
}
#[derive(Deserialize, Serialize)]
pub struct MovieSearchDetails {
    genre_ids: Vec<i64>,
    id: i64,
    original_language: String,
    popularity: f64,
    release_date: String,
    title: String,
    vote_average: f64,
    vote_count: i64,
}

#[derive(Deserialize, Serialize)]
pub struct Keywords {
    id: u64,
    keywords: Vec<Keyword>,
}
#[derive(Deserialize, Serialize)]
pub struct Keyword {
    id: u64,
    name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::env;

    #[tokio::test]
    async fn tmdb_test() -> Result<()> {
        dotenvy::dotenv().ok();
        let token = env::var("TMDB_TOKEN")?;
        let client = TMDB::new(&token)?;

        let details = client.get_movie_details(11).await?;

        println!("{}", details.title);

        let search = client.search("Virgin".to_owned(), None).await?;
        println!("{}", search.results.len());

        search
            .results
            .iter()
            .map(|movie| &movie.title)
            .for_each(|title| println!("{title}"));

        Ok(())
    }
}
