//! The order in which videos are dubbed, and which of them were left out because of an error. How far each one is stands
//! in its project, so the two can never disagree.

use super::Store;
use rusqlite::{params, Connection};

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Of the dubbing.
    pub id: String,
    /// Why it was left out. The others go on without it.
    pub problem: Option<String>,
    /// The dubbing whose translation the user wants to approve before this one is translated.
    pub after: Option<String>,
}

fn places(db: &Connection) -> rusqlite::Result<Vec<Place>> {
    let mut query = db.prepare("SELECT id, problem, after FROM dubbing_queue ORDER BY place, rowid")?;
    let rows = query.query_map([], |row| Ok(Place { id: row.get(0)?, problem: row.get(1)?, after: row.get(2)? }))?;
    rows.collect()
}

impl Store {
    pub fn dubbing_queue(&self) -> Result<Vec<Place>, String> {
        self.with(|db| Ok(places(db)?))
    }

    /// Puts them at the end. Those that are there already keep their place.
    pub fn add_to_queue(&self, id: &str, after: Option<&str>) -> Result<(), String> {
        let add = "INSERT INTO dubbing_queue (id, place, after) SELECT ?1, COALESCE(MAX(place), 0) + 1, ?2 FROM dubbing_queue WHERE true ON CONFLICT (id) DO NOTHING";
        self.with(|db| Ok(db.execute(add, params![id, after]).map(drop)?))
    }

    pub fn remove_from_queue(&self, id: &str) -> Result<(), String> {
        self.with(|db| Ok(db.execute("DELETE FROM dubbing_queue WHERE id = ?1", [id]).map(drop)?))
    }

    /// These come first, in this order. Others, which may have been added meanwhile, follow as they were.
    pub fn order_queue(&self, ids: &[String]) -> Result<(), String> {
        self.with(|db| {
            let change = db.transaction()?;
            let known = places(&change)?;
            let others = known.iter().map(|place| &place.id).filter(|id| !ids.contains(id));
            for (place, id) in ids.iter().chain(others).enumerate() {
                change.execute("UPDATE dubbing_queue SET place = ?2 WHERE id = ?1", params![id, place as i64 + 1])?;
            }
            Ok(change.commit()?)
        })
    }

    pub fn set_queue_problem(&self, id: &str, problem: Option<&str>) -> Result<(), String> {
        self.with(|db| Ok(db.execute("UPDATE dubbing_queue SET problem = ?2 WHERE id = ?1", params![id, problem]).map(drop)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_is_kept_and_can_be_changed() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&folder);
        let order = |store: &Store| store.dubbing_queue().unwrap().into_iter().map(|place| place.id).collect::<String>();
        for id in ["a", "b", "c", "b"] {
            store.add_to_queue(id, None).unwrap();
        }
        assert_eq!(order(&store), "abc");
        store.set_queue_problem("b", Some("hỏng")).unwrap();
        // "d" came while the user moved the others, and "x" is gone.
        store.add_to_queue("d", Some("c")).unwrap();
        store.order_queue(&["c", "x", "a", "b"].map(String::from)).unwrap();
        store.remove_from_queue("a").unwrap();
        store.add_to_queue("a", None).unwrap();
        store.close();
        drop(store);
        let store = Store::open(&folder);
        assert_eq!(order(&store), "cbda");
        assert_eq!(store.dubbing_queue().unwrap()[2].after.as_deref(), Some("c"));
        let problems = |store: &Store| store.dubbing_queue().unwrap().into_iter().filter_map(|place| place.problem).collect::<Vec<_>>();
        assert_eq!(problems(&store), ["hỏng"]);
        store.set_queue_problem("b", None).unwrap();
        assert!(problems(&store).is_empty());
        drop(store);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
