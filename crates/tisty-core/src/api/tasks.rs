//! Tasks: steps and their pages, wholes and parts, what is due and next, and the records written on a task.

pub use crate::{
    capture, closing, dated, herald, ics, mother, pace, paged, relay, review, round, series,
    stages, standing, step_pages, story, task_docs, task_state, up_next, view,
};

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
