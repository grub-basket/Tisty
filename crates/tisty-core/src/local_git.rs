//! Git as this computer has it, read without the network; the index of repo folders never leaves it.
mod barred;
mod commits;
mod merging;
pub mod origin;
mod reach;
mod remote;
mod repos;
mod run;
mod standing;

pub use barred::{denied, other_owner};
pub use commits::{
    Apart, COMMITS_AT_MOST, Change, Commit, FILES_AT_MOST, File, Line, Reading, Tip, commits,
};
pub use merging::{Fit, Lines, Merging, added_in, merging};
pub use origin::{common, root_of};
pub use reach::{git, missing, startable};
pub use remote::{Rewrite, normalized};
pub use repos::{Chosen, choose, denied_in, folders, found, is_repo, learned, remember};
pub use run::{BASES, Ran, WAITED_AT_MOST, has_commit, is_hash, ran, ran_until, ran_with};
pub use standing::{CommitAt, Said, Standing, checkout_of, commit_at, standing};
