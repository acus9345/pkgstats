//! Followed users / packages and their daily snapshots, saved as JSON in the
//! user's data directory (e.g. %APPDATA%\PkgStats\following.json on Windows).

use crate::api::{FetchResult, Kind, Report, Source};
use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// date (YYYY-MM-DD) -> metric label -> value
pub type History = BTreeMap<String, BTreeMap<String, f64>>;

#[derive(Clone, Serialize, Deserialize)]
pub struct Followed {
    pub source: Source,
    pub kind: Kind,
    pub query: String,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub history: History,
    #[serde(default)]
    pub last_error: Option<String>,
}

impl Followed {
    pub fn key(&self) -> String {
        key(self.source, self.kind, &self.query)
    }

    /// Latest snapshot and its date.
    pub fn latest(&self) -> Option<(&String, &BTreeMap<String, f64>)> {
        self.history.iter().next_back()
    }

    /// Change of `metric` between the latest snapshot and the newest one at
    /// least `days` days older. `None` until enough history exists.
    pub fn change(&self, metric: &str, days: i64) -> Option<f64> {
        let (date, snap) = self.latest()?;
        let now = *snap.get(metric)?;
        let cutoff = parse_date(date)? - Duration::days(days);
        let (_, old) = self
            .history
            .iter()
            .rev()
            .find(|(d, _)| parse_date(d).is_some_and(|d| d <= cutoff))?;
        Some(now - old.get(metric)?)
    }

    /// (date, value) pairs for one metric, oldest first.
    pub fn series(&self, metric: &str) -> Vec<(String, f64)> {
        self.history
            .iter()
            .filter_map(|(d, snap)| Some((d.clone(), *snap.get(metric)?)))
            .collect()
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub my_username: String,
    #[serde(default)]
    pub followed: Vec<Followed>,
    /// Why the saved file could not be read. While set, nothing is saved, so
    /// the file with the followed list and its history is not replaced.
    #[serde(skip)]
    pub unread: Option<String>,
}

pub fn key(source: Source, kind: Kind, query: &str) -> String {
    format!("{source:?}/{kind:?}/{}", query.trim().to_lowercase())
}

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn parse_date(d: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()
}

impl Store {
    pub fn path() -> PathBuf {
        dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("PkgStats").join("following.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    /// The saved list, or an empty one if there is none yet. A file that can't
    /// be read is left alone; one that isn't valid is kept as a copy.
    fn load_from(path: &Path) -> Self {
        let unread = |why: String| Self { unread: Some(why), ..Default::default() };
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => return unread(format!("{} can't be read ({e}); restart PkgStats to try again", path.display())),
        };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            let copy = path.with_file_name(format!("following.damaged-{}.json", today()));
            match std::fs::copy(path, copy) {
                Ok(_) => Self::default(),
                Err(_) => unread(format!("{} is damaged ({e})", path.display())),
            }
        })
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(why) = &self.unread {
            return Err(why.clone());
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Write then rename, so a crash mid-write can't wipe the history.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    /// Fetch and save today's numbers for everything that lacks them.
    pub fn snapshot(fetch: impl Fn(&Followed) -> FetchResult) -> Result<(), String> {
        Self::snapshot_at(&Self::path(), fetch)
    }

    fn snapshot_at(path: &Path, fetch: impl Fn(&Followed) -> FetchResult) -> Result<(), String> {
        let results: Vec<(String, FetchResult)> =
            Self::load_from(path).stale().iter().map(|f| (f.key(), fetch(f))).collect();
        if results.is_empty() {
            return Ok(());
        }
        // Fetching takes a while and the app may be open, so the results go
        // into the list as it is now, not as it was at the start.
        let mut store = Self::load_from(path);
        for (key, result) in results {
            match result {
                Ok(report) => {
                    store.record(&key, &report);
                }
                Err(e) => store.record_error(&key, e),
            }
        }
        store.save_to(path)
    }

    pub fn find(&self, key: &str) -> Option<&Followed> {
        self.followed.iter().find(|f| f.key() == key)
    }

    pub fn is_followed(&self, source: Source, kind: Kind, query: &str) -> bool {
        self.find(&key(source, kind, query)).is_some()
    }

    /// Start following; returns false if it was already followed.
    pub fn follow(&mut self, source: Source, kind: Kind, query: &str) -> bool {
        if self.is_followed(source, kind, query) {
            return false;
        }
        self.followed.push(Followed {
            source,
            kind,
            query: query.trim().to_string(),
            title: query.trim().to_string(),
            url: String::new(),
            history: History::new(),
            last_error: None,
        });
        true
    }

    pub fn unfollow(&mut self, key: &str) {
        self.followed.retain(|f| f.key() != key);
    }

    /// Store today's numbers from a fresh report (replacing any earlier snapshot from today).
    pub fn record(&mut self, key: &str, report: &Report) -> bool {
        let Some(f) = self.followed.iter_mut().find(|f| f.key() == key) else {
            return false;
        };
        f.title = report.title.clone();
        f.url = report.url.clone();
        f.last_error = None;
        let snap = report.tracked();
        if !snap.is_empty() {
            f.history.insert(today(), snap);
        }
        true
    }

    pub fn record_error(&mut self, key: &str, error: String) {
        if let Some(f) = self.followed.iter_mut().find(|f| f.key() == key) {
            f.last_error = Some(error);
        }
    }

    /// Entries without a snapshot for today.
    pub fn stale(&self) -> Vec<Followed> {
        let today = today();
        self.followed.iter().filter(|f| !f.history.contains_key(&today)).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder of its own for one test's `following.json`.
    fn file(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pkgstats-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("following.json")
    }

    fn queries(path: &Path) -> Vec<String> {
        Store::load_from(path).followed.into_iter().map(|f| f.query).collect()
    }

    #[test]
    fn a_snapshot_keeps_what_the_open_app_saved_meanwhile() {
        let path = file("meanwhile");
        let mut app = Store::default();
        app.follow(Source::Npm, Kind::Package, "a");
        app.follow(Source::Npm, Kind::Package, "b");
        app.save_to(&path).unwrap();
        Store::snapshot_at(&path, |f| {
            if f.query == "a" {
                // While the first fetch runs, the person follows c and unfollows b.
                let mut app = Store::load_from(&path);
                app.follow(Source::Npm, Kind::Package, "c");
                app.unfollow(&key(Source::Npm, Kind::Package, "b"));
                app.save_to(&path).unwrap();
            }
            Err("offline".into())
        })
        .unwrap();
        assert_eq!(queries(&path), ["a", "c"]);
        assert_eq!(Store::load_from(&path).followed[0].last_error.as_deref(), Some("offline"));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_file_that_does_not_load_is_not_lost() {
        let path = file("damaged");
        std::fs::write(&path, "{\"followed\": [ {\"source\": \"Hex\"").unwrap();
        // The hourly snapshot changes nothing, and starting over keeps a copy.
        Store::snapshot_at(&path, |_| unreachable!()).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("Hex"));
        let mut store = Store::load_from(&path);
        store.follow(Source::Npm, Kind::Package, "a");
        store.save_to(&path).unwrap();
        let copy = path.with_file_name(format!("following.damaged-{}.json", today()));
        assert!(std::fs::read_to_string(copy).unwrap().contains("Hex"));
        // A file that can't even be read (here: a folder) is never written over.
        let dir = path.with_file_name("folder.json");
        std::fs::create_dir(&dir).unwrap();
        assert!(Store::load_from(&dir).save_to(&dir).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn computes_changes_against_older_snapshots() {
        let mut f = Followed {
            source: Source::GitHub,
            kind: Kind::User,
            query: "x".into(),
            title: String::new(),
            url: String::new(),
            history: History::new(),
            last_error: None,
        };
        for (d, v) in [("2026-10-01", 10.0), ("2026-10-07", 25.0), ("2026-10-08", 30.0)] {
            f.history.insert(d.into(), BTreeMap::from([("Stars".to_string(), v)]));
        }
        assert_eq!(f.change("Stars", 1), Some(5.0));
        assert_eq!(f.change("Stars", 7), Some(20.0));
        assert_eq!(f.change("Stars", 30), None);
        assert_eq!(f.series("Stars").len(), 3);
    }
}
