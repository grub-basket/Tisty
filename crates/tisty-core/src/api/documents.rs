//! Documents: bodies, versions, attachments, folders, the diary, the trash and what comes in from elsewhere.

pub use crate::{
    address, arriving, attach, beside, diary, diary_day, docs, guide_seal, history, keepers, kinds,
    merge, policy, tidy, trash, untouched,
};

pub mod forgotten {
    pub use crate::forgotten::{Forgotten, at_random, forgotten, opened, opened_here};
}

pub mod joining {
    pub use crate::joining::{Candidate, keeper, relinked_all, shelved};
}

pub mod places {
    pub use crate::places::{Making, PLACES, Place, Places, Ruled, Rules};
}

pub mod tongues {
    pub use crate::tongues::TRANSLATION_KEY;
}

pub mod attached_text {
    pub use crate::attached_text::{Part, kind_of, part, read_as_text};
}

pub mod diary_page {
    pub use crate::diary_page::{Page, Said, days, laid, print, strips};
}

pub mod doubled {
    pub use crate::doubled::{Repeated, doubled, repeated};
}

pub mod dressing {
    pub use crate::dressing::dressed;
}

pub mod guarded {
    pub use crate::guarded::guarded;
}

pub mod leaving_word {
    pub use crate::leaving_word::{Dateline, drawn_key, to_word_drawn};
}

pub mod mending {
    pub use crate::mending::{Mend, mends};
}

pub mod out_of_sight {
    pub use crate::out_of_sight::{OUT_OF_SIGHT, in_sight, masked, unmasked};
}
