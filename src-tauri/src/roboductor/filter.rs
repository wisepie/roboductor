use std::collections::{HashMap, HashSet};

use std::fs::OpenOptions;
use std::io::{BufRead, BufReader};

use anyhow::Result;
use chrono::{Duration, NaiveDateTime, Utc};

pub struct Filter {
    whitelisted_ids: HashSet<i64>,
    blacklisted_ids: HashSet<i64>,
    temp_users: HashSet<String>,
    banned_keywords: HashSet<i64>,
    history: HashMap<String, String>, // imdb id -> date
}
impl Filter {
    pub fn new(
        history: HashMap<String, String>,
        wi_path: &str,
        bi_path: &str,
        bk_path: &str,
    ) -> Result<Self> {
        let whitelisted_ids = hashset_from_file(wi_path)?;
        let blacklisted_ids = hashset_from_file(bi_path)?;
        let banned_keywords = hashset_from_file(bk_path)?;

        Ok(Self {
            whitelisted_ids,
            blacklisted_ids,
            temp_users: HashSet::new(),
            banned_keywords,
            history,
        })
    }
    pub fn is_whitelisted(&self, id: &i64) -> bool {
        self.whitelisted_ids.contains(id)
    }
    pub fn is_blacklisted(&self, id: &i64) -> bool {
        self.blacklisted_ids.contains(id)
    }
    pub fn has_banned_keywords(&self, ids: Vec<&i64>) -> bool {
        ids.iter().any(|&&id| self.banned_keywords.contains(&id))
    }
    pub fn user_already_requested(&self, username: String) -> bool {
        self.temp_users.contains(&username)
    }
    pub fn add_user(&mut self, username: String) {
        self.temp_users.insert(username);
    }
    pub fn wipe_users(&mut self) {
        self.temp_users.clear();
    }
    pub fn played_recently(
        &self,
        imdb_id: &str,
        days_cutoff: Option<i64>,
    ) -> (bool, Option<NaiveDateTime>) {
        let days_cutoff = days_cutoff.unwrap_or(365);
        if let Some(played_str) = self.history.get(imdb_id) {
            let played_date = NaiveDateTime::parse_from_str(played_str, "%Y-%m-%d %H:%M:%S").ok();
            if let Some(played_date) = played_date {
                let cutoff = Utc::now().naive_utc() - Duration::days(days_cutoff);

                return (played_date > cutoff, Some(played_date));
            }
        }
        (false, None)
    }
}

pub fn hashset_from_file(path: &str) -> Result<HashSet<i64>> {
    let file = OpenOptions::new().write(true).create(true).open(path)?;
    let reader = BufReader::new(file);

    let ids: HashSet<i64> = reader
        .lines()
        .map(|line| line.expect("Error"))
        .map(|line| line.trim().to_string())
        .filter_map(|line| line.parse().ok())
        .collect();

    Ok(ids)
}
