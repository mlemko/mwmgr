/*
 * Contains the structs and code related to storing data on managed apps/items.
 */

use std::{collections::{HashMap}, path::{PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use rmp_serde;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, PartialEq, Debug)]
struct WorkshopItem {
    item_id: u64,
    item_name: String,
    last_updated: u64,
    last_checked: u64
}

impl WorkshopItem {
    /// Updates the "last checked" and "last updated" time to the current time.
    fn update_time(&mut self, checked_only: bool) {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(t) => {
                if !checked_only {
                    self.last_updated = t.as_secs();
                }
                self.last_checked = t.as_secs();
            },
            Err(_) => {dbg!("System time get failed for some reason!");},
        }
    }
}

#[derive(Serialize, Deserialize)]
struct AppData {
    app_id: u64,
    app_name: String,
    install_path: PathBuf,
    items: HashMap<u64, WorkshopItem>

}

impl AppData {
    fn add_item(&mut self, item: WorkshopItem) {
        self.items.insert(item.item_id, item);
    }

    fn new(app_id: u64, app_name: String, install_path: PathBuf) -> Self {
        AppData { app_id, app_name, install_path, items: HashMap::new() }
    }
}

#[test]
fn something() {
    let mut a = WorkshopItem { item_id: 12, item_name: "Sangria".to_string(), last_updated: 34, last_checked: 56 };
    a.update_time(false);
    let b = rmp_serde::to_vec(&a).unwrap();
    println!("{:02x?}",b);
    println!("{:?}", a);
    let c: WorkshopItem = rmp_serde::from_slice(&b).unwrap();

    assert_eq!(c, a);
}
