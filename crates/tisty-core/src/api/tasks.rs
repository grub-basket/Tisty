//! Tasks: steps and their pages, wholes and parts, what is due and next, and the records written on a task.

pub use crate::{
    capture, herald, pace, paged, relay, round, series, stages, standing, step_pages, story,
    task_docs, task_state, view,
};

pub mod closing {}

pub mod dated {
    pub use crate::dated::{Dated, dated};
}

pub mod ics {
    pub use crate::ics::{
        Alarm, BYTES_AT_MOST, Calendar, ITEMS_AT_MOST, Item, Kind, Odd, SOURCE, Taken, Unread,
        read, read_bytes, taken, written,
    };
}

pub mod mother {
    pub use crate::mother::{
        PartLine, StateOf, Unpublished, Waiting, against_done, finished, first_line_of, key_notes,
        label_of, own_records, part_lines, part_stage, parts_of, state_of, turns, unpublished,
    };
}

pub mod review {
    pub use crate::review::{Asked, due, routine, routine_plan, unlisted, waiting};
}

pub mod up_next {
    pub use crate::up_next::{
        Ahead, InLine, Level, Why, last_worked, line_of, raised_by, up_next, up_next_step,
    };
}

pub mod assistant_notes {
    pub use crate::assistant_notes::{
        foreign, kept_by_assistants, latest, left_by_assistants, noted, outside, rewritten,
        section, signed, signed_by, swapped,
    };
}

pub mod calendar {
    pub use crate::calendar::{Entry, entry, google, outlook, outlook_work};
}

pub mod layered {
    pub use crate::layered::ends_after_closing;
}

pub mod record_link {
    pub use crate::record_link::{
        Link, LinkedPr, branch_record_id, is_full_commit, keepable, linked_prs_beside_parts,
        linked_prs_in_pages, names_someone, pull_number, pulls_named, read, record_id, repo_named,
        repo_of, secret_params, without_params, without_someone, without_user,
    };
}

pub mod seats {
    pub use crate::seats::{Lead, Seat, lead_of, led, let_go, open, sweep};
}

pub mod shape {
    pub use crate::shape::{Shape, shape};
}

pub mod tagging {
    pub use crate::tagging::tags_in;
}

pub mod task_front {
    pub use crate::task_front::{dressed, left_out, read, taken_in};
}
