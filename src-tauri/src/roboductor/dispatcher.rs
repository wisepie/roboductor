use std::{
    collections::HashMap,
    sync::{mpsc::Receiver, Arc},
};

use anyhow::Result;
use rand::distr::{weighted::WeightedIndex, Distribution};
use tokio::sync::Mutex;

use crate::{
    chat::{dgg::DGGMSG, dinkdonk::CreateMovieOption},
    roboductor::conductor::{Conductor, Phase},
};

pub struct Dispatcher {}
impl Dispatcher {
    pub async fn start(conductor: Arc<Mutex<Conductor>>, mut rx: Receiver<DGGMSG>) {}
}

pub struct ChatCommand {
    name: String,
    allowed_phases: Vec<Phase>,
    required_roles: Vec<String>,
    enabled_in_manual: bool,
    execute: fn(ctx: CommandContext) -> Result<()>,
}
pub struct CommandContext {
    conductor: Arc<Mutex<Conductor>>,
}

pub struct RequestsHandler {
    requests: HashMap<String, CreateMovieOption>,
}
impl RequestsHandler {
    pub fn add_request(&mut self, user: String, movie: CreateMovieOption) {
        self.requests.insert(user, movie);
    }
    pub fn cancel_request(&mut self, user: &str) {
        self.requests.remove(user);
    }
    pub fn randomize_unique(&self, count: usize) -> Vec<CreateMovieOption> {
        let mut unique_movies: HashMap<i64, (&CreateMovieOption, i32)> = HashMap::new();

        for option in self.requests.values() {
            let entry = unique_movies.entry(option.tmdb_id).or_insert((option, 0));
            entry.1 += 1;
        }

        let mut rng = rand::rng();

        if unique_movies.len() <= count {
            return unique_movies
                .into_values()
                .map(|(opt, _)| opt.clone())
                .collect();
        }

        let mut results = Vec::new();
        let mut items: Vec<_> = unique_movies.into_values().collect();

        for _ in 0..count {
            let weights: Vec<i32> = items.iter().map(|(_, w)| *w).collect();
            let dist = WeightedIndex::new(&weights).unwrap();
            let index = dist.sample(&mut rng);
            results.push(items.remove(index).0.clone());
        }

        results
    }
}
