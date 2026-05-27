use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub exec_id: String,
    pub symbol: String,
    pub side: String,
    pub price: String,
    pub qty: String,
    pub exec_time: i64,
}

// dedup ключ
impl PartialEq for Trade {
    fn eq(&self, other: &Self) -> bool {
        self.exec_id == other.exec_id
    }
}
impl Eq for Trade {}

impl Hash for Trade {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.exec_id.hash(state);
    }
}