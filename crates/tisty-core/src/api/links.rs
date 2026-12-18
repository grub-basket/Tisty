//! Links: what ties tasks and documents by layer and score, the references a body makes, and the one search.

pub use crate::{brainstorm, brainsty, links, refs};

pub mod search {
    pub use crate::search::{Asked, Carded, Found, Order, Walked, search};
}
