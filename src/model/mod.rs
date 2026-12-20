use ijson::IString;
use smallvec::SmallVec;

pub const DATA_JSON: &str = include_str!("../../data/items.json");
pub const SPAWNS_JSON: &str = include_str!("../../data/spawns.json");
pub const STATS_JSON: &str = include_str!("../../data/stats.json");

/// Item strings are `ijson::IString` handles (8 bytes, short strings inline,
/// longer ones interned process-wide). Lists are inline `SmallVec`s because an
/// item never has more than four schema tiers or slugs.
pub type StringList = SmallVec<[IString; 4]>;

mod item;
mod prices;
mod spawns;
mod state;
mod stats;
mod unlock;

pub use item::*;
pub use prices::*;
pub use spawns::*;
pub use state::*;
pub use stats::*;
pub use unlock::*;

#[cfg(test)]
pub mod alloc_counter;

#[cfg(test)]
mod tests;
