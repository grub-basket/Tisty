use crate::{
    State,
    event::{DeviceId, Event, Filed, Op, Said, Signature},
    model::{DocId, Folder, FolderId, Kept, Reading, TaskId},
    state::{here, same_name},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Placement {
    Doc(Option<FolderId>, Option<DocId>, bool),
    Folder(String, Option<FolderId>, Option<String>, bool),
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Named {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
}

impl State {
    pub(crate) fn task_added(&mut self, event: &Event, id: TaskId, d: &crate::event::TaskAdd) {
        let mut task = crate::state::task_from(id, d);
        task.part_of = d
            .part_of
            .filter(|whole| self.may_hold(*whole, &task, self.assistants.contains(&event.device)));
        task.created_by = Some(event.device.clone());
        task.created_via = event.via.clone();
        task.retally();
        if let Some(source) = &task.source {
            self.sourced.insert(source.clone(), id);
        }
        self.tasks.insert(id, task);
    }

    pub(crate) fn folder_added(
        &mut self,
        event: &Event,
        id: &FolderId,
        d: &crate::event::FolderAdd,
    ) {
        // Naming a folder that is already here does not bring it out of the archive.
        let away = self.folders.get(id).is_some_and(|one| one.archived);
        // A computer's folder is its own word, so nobody makes one in another's name.
        let computer = match self.folders.get(id) {
            Some(was) => was.computer.clone(),
            None => d.computer.clone().filter(|one| *one == event.device),
        };
        self.folders.insert(
            *id,
            Folder {
                id: *id,
                name: crate::text::plainly(&d.name),
                order: d.order.clone(),
                parent: d.parent.filter(|at| at != id),
                icon: d.icon.clone().filter(|key| crate::model::icon::known(key)),
                color: d
                    .color
                    .clone()
                    .filter(|key| crate::model::hue::kept(key).is_some()),
                archived: away,
                placed_by: None,
                computer,
            },
        );
    }

    // Only a placement that changed counts: a move that only reorders, or one refused, says nothing of who placed it.
    pub(crate) fn placement(&self, event: &Event) -> Option<Placement> {
        match &event.op {
            Op::DocAdd { id, .. }
            | Op::DocMove { id, .. }
            | Op::DocArchive { id }
            | Op::DocUnarchive { id } => self
                .docs
                .get(id)
                .map(|doc| Placement::Doc(doc.folder, doc.page_of, doc.archived)),
            Op::FolderAdd { id, .. }
            | Op::FolderRename { id, .. }
            | Op::FolderLook { id, .. }
            | Op::FolderMove { id, .. }
            | Op::FolderArchive { id }
            | Op::FolderUnarchive { id } => self.folders.get(id).map(|folder| {
                Placement::Folder(
                    folder.name.clone(),
                    folder.parent,
                    folder.icon.clone(),
                    folder.archived,
                )
            }),
            _ => None,
        }
    }

    pub(crate) fn placed(&mut self, event: &Event, before: Option<Placement>) {
        let after = self.placement(event);
        if after.is_none() || after == before {
            return;
        }
        let who = Some(event.device.clone());
        match &event.op {
            Op::FolderAdd { id, .. }
            | Op::FolderRename { id, .. }
            | Op::FolderLook { id, .. }
            | Op::FolderMove { id, .. }
            | Op::FolderArchive { id }
            | Op::FolderUnarchive { id } => {
                if let Some(folder) = self.folders.get_mut(id) {
                    folder.placed_by = who;
                }
            }
            Op::DocAdd { id, .. }
            | Op::DocMove { id, .. }
            | Op::DocArchive { id }
            | Op::DocUnarchive { id } => {
                if let Some(doc) = self.docs.get_mut(id) {
                    doc.placed_by = who;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn task_resolved(&mut self, event: &Event, id: &TaskId, d: &crate::event::Resolve) {
        let said = crate::model::Resolved {
            at: d.at.unwrap_or(event.timestamp),
            by: d.by.clone().unwrap_or_else(|| event.device.clone()),
            entry: d.entry,
            via: d.via.clone().or_else(|| event.via.clone()),
            drop: d.drop,
            branch: d.branch.clone(),
            pr: d.pr.as_deref().map(crate::record_link::without_someone),
        };
        let assistant = self.assistants.contains(&event.device);
        self.with_task(*id, |t| {
            // Two agents speaking before they sync must not turn one word into the other.
            if t.is_open() && !(assistant && t.resolved.is_some()) {
                t.resolved = Some(said);
            }
        });
    }

    /// Only a task closed as done takes an asking: one reopened, dropped or erased on another
    /// machine before this arrived has nothing left to ask about.
    pub(crate) fn reopen_asked(&mut self, event: &Event, id: &TaskId, d: &crate::event::Resolve) {
        let said = crate::model::Resolved {
            at: d.at.unwrap_or(event.timestamp),
            by: d.by.clone().unwrap_or_else(|| event.device.clone()),
            entry: d.entry,
            via: d.via.clone().or_else(|| event.via.clone()),
            drop: false,
            branch: None,
            pr: None,
        };
        self.with_task(*id, |t| {
            if t.status == crate::model::Status::Done && t.reopen_asked.is_none() {
                t.reopen_asked = Some(said);
                t.left_closed = false;
            }
        });
    }

    // Who dropped it is read off the device that wrote the drop: an agent's is not the person's.
    pub(crate) fn task_dropped(&mut self, event: &Event, id: TaskId) {
        let by = match self.assistants.contains(&event.device) {
            true => crate::model::Owner::Agent,
            false => crate::model::Owner::Person,
        };
        self.with_task(id, |t| {
            t.status = crate::model::Status::Dropped;
            t.dropped_by = Some(by);
            t.completed_at = Some(event.timestamp);
        });
    }

    pub(crate) fn reopen_answered(&mut self, id: TaskId) {
        self.with_task(id, |t| {
            if t.reopen_asked.take().is_some() {
                t.left_closed = !t.is_open();
            }
        });
    }

    pub(crate) fn owner_changed(&mut self, event: &Event) {
        match &event.op {
            Op::TaskOwner { id, d } => self.owner_set(event, id, d),
            Op::TaskOwnerAsk { id, d } => self.owner_asked(event, id, d),
            Op::TaskOwnerUnask { id } => self.owner_answered(*id),
            _ => {}
        }
    }

    // `for_person` stays false on the person's own tasks, so none reads as filed for them by an agent.
    pub(crate) fn owner_set(&mut self, event: &Event, id: &TaskId, d: &crate::event::Handing) {
        let Some(filed) = self.tasks.get(id).map(|t| self.filed_by_agents(t)) else {
            return;
        };
        let by = d.by.clone().unwrap_or_else(|| event.device.clone());
        let handed =
            (d.for_person && self.assistants.contains(&by)).then(|| crate::model::Handed {
                at: d.at.unwrap_or(event.timestamp),
                by,
                entry: d.entry,
                via: d.via.clone().or_else(|| event.via.clone()),
            });
        self.with_task(*id, |t| {
            t.owner = Some(match d.for_person {
                true => crate::model::Owner::Person,
                false => crate::model::Owner::Agent,
            });
            t.for_person = d.for_person && filed;
            t.owner_asked = None;
            t.kept_mine = d.kept_mine && d.for_person;
            t.handed = handed;
        });
    }

    pub(crate) fn owner_asked(&mut self, event: &Event, id: &TaskId, d: &crate::event::Resolve) {
        let Some(agents) = self.tasks.get(id).map(|t| self.agents_own(t)) else {
            return;
        };
        let said = crate::model::Resolved {
            at: d.at.unwrap_or(event.timestamp),
            by: d.by.clone().unwrap_or_else(|| event.device.clone()),
            entry: d.entry,
            via: d.via.clone().or_else(|| event.via.clone()),
            drop: false,
            branch: None,
            pr: None,
        };
        self.with_task(*id, |t| {
            if t.is_open() && !agents && t.owner_asked.is_none() && !t.kept_mine {
                t.owner_asked = Some(said);
            }
        });
    }

    pub(crate) fn owner_answered(&mut self, id: TaskId) {
        let Some(agents) = self.tasks.get(&id).map(|t| self.agents_own(t)) else {
            return;
        };
        self.with_task(id, |t| {
            if t.owner_asked.take().is_some() {
                t.kept_mine = !agents;
            }
            t.handed = None;
        });
    }

    // Projected at replay so every machine agrees whether an agent may still take its task back.
    pub(crate) fn written_on(&mut self, event: &Event) {
        if matches!(event.op, Op::TaskAdd { .. }) {
            return;
        }
        if let Some(id) = event.op.about_whom()
            && let Some(t) = self.tasks.get_mut(&id)
            && t.created_by.as_ref() != Some(&event.device)
        {
            t.others_wrote = true;
        }
    }

    pub(crate) fn key_published(&mut self, event: &Event, d: &DeviceId, said: &str) {
        if !crate::signing::published(&mut self.keys, &event.device, d, said) {
            crate::witness::warn(
                crate::witness::channel::STORE,
                "a machine that already published a key published another, and the first one stands",
                &[("by", crate::witness::Fact::Id(d.0.clone()))],
            );
        }
    }

    // Only a machine's own word: anybody else's name for it would be a label the folder made up.
    pub(crate) fn device_named(&mut self, event: &Event, d: &DeviceId, n: &str, os: Option<&str>) {
        let name = crate::called::cleaned(n);
        if event.device != *d || name.is_empty() {
            return;
        }
        let os = os.map(crate::called::cleaned).filter(|one| !one.is_empty());
        self.named.insert(d.clone(), Named { name, os });
    }

    fn device_runs(&mut self, event: &Event, v: &str) {
        let v = crate::called::cleaned(v);
        if v.is_empty() || !self.devices.contains(&event.device) {
            return;
        }
        self.runs.insert(event.device.clone(), v);
    }

    pub(crate) fn said_by_a_machine(&mut self, event: &Event) {
        match &event.op {
            crate::Op::DeviceRelease { r } => self.device_runs(event, r),
            crate::Op::CloudSealed { s, k } => self.cloud_sealed(event, s, k.as_deref()),
            _ => {}
        }
    }

    fn cloud_sealed(&mut self, event: &Event, store: &str, key: Option<&str>) {
        let store = crate::called::cleaned(store);
        if store.is_empty()
            || !self.devices.contains(&event.device)
            || self.assistants.contains(&event.device)
        {
            return;
        }
        match key
            .map(crate::called::cleaned)
            .filter(|one| !one.is_empty())
        {
            Some(key) => {
                self.sealed_at
                    .insert(store.clone(), event.timestamp.as_second());
                self.sealed.insert(store, key);
            }
            None => {
                self.sealed_at.remove(&store);
                self.sealed.remove(&store);
            }
        }
    }

    pub fn sealed_cloud(&self) -> Option<(&str, &str)> {
        let mut sealed = self.sealed.iter();
        match (sealed.next(), sealed.next()) {
            (Some((cloud, key)), None) => Some((cloud.as_str(), key.as_str())),
            _ => None,
        }
    }

    pub fn not_yet_on(&self, release: &str) -> Vec<DeviceId> {
        let wanted = crate::released(release);
        self.devices
            .iter()
            .filter(|device| !self.assistants.contains(*device))
            .filter(|device| {
                self.runs
                    .get(*device)
                    .and_then(|runs| crate::released(runs))
                    .zip(wanted)
                    // A candidate of a release already carries what that release brings, so only its numbers count.
                    .is_none_or(|(runs, wanted)| {
                        (runs.0, runs.1, runs.2) < (wanted.0, wanted.1, wanted.2)
                    })
            })
            .cloned()
            .collect()
    }

    pub fn called(&self, device: &DeviceId) -> String {
        self.named
            .get(device)
            .map(|one| one.name.clone())
            .unwrap_or_else(|| crate::config::nicknamed(&device.0))
    }

    pub fn runs_to_say(&self, who: &DeviceId, version: &str) -> Option<crate::Op> {
        let v = crate::called::cleaned(version);
        let unchanged = self.runs.get(who) == Some(&v);
        (self.devices.contains(who) && !v.is_empty() && !unchanged)
            .then_some(crate::Op::DeviceRelease { r: v })
    }

    pub(crate) fn stores_joined(&mut self, d: &crate::event::Stitch) {
        self.forebears.insert(d.absorbed.clone());
        self.forebears.insert(d.survivor.clone());
    }

    pub(crate) fn device_removed(&mut self, d: &DeviceId) {
        self.devices.remove(d);
        self.agents.remove(d);
        self.hosts.remove(d);
        self.named.remove(d);
        self.runs.remove(d);
        self.heard.remove(d);
        self.dropped.insert(d.clone());
        self.holders.retain(|_, who| {
            who.remove(d);
            !who.is_empty()
        });
    }

    pub(crate) fn store_signed(&mut self, d: &Signature) {
        let said = |one: &Option<String>| {
            one.as_deref()
                .map(str::trim)
                .filter(|one| !one.is_empty())
                .map(str::to_string)
        };
        self.signed = crate::event::Signature {
            alias: said(&d.alias),
            name: said(&d.name),
            email: said(&d.email),
        };
        // Kept in the order they were signed, and never thinned: going back to a
        // name years later must not move it ahead of whoever was first.
        if let Some(one) = &self.signed.alias
            && !self
                .signed_before
                .last()
                .is_some_and(|was| same_name(was, one))
        {
            self.signed_before.push(one.clone());
        }
    }

    pub(crate) fn device_joined(
        &mut self,
        event: &Event,
        d: &DeviceId,
        k: &Option<crate::event::DeviceKind>,
        p: &Option<String>,
    ) {
        self.dropped.remove(d);
        self.devices.insert(d.clone());
        if let Some(said) = p.as_deref() {
            self.key_published(event, d, said);
        }
        match k.filter(|_| d == &event.device) {
            Some(crate::event::DeviceKind::Agent) => {
                self.agents.insert(d.clone());
                self.assistants.insert(d.clone());
            }
            Some(crate::event::DeviceKind::Machine) => {
                self.agents.remove(d);
            }
            None => {}
        }
    }

    pub(crate) fn folder_deleted(&mut self, id: &FolderId) {
        // What the folder held is only away because the folder said so. Losing the folder
        // would let all of it back out at once, so the mark is written down before the
        // anchor goes — here, where a delete arriving from another machine lands too.
        let away = self.folder_away(*id);
        let gone = self.named_trail(*id);
        let agents = self.agents_trail(*id);
        // Put away with its task, it comes back when the task is reopened, so it keeps where it was.
        let with_tasks: std::collections::HashSet<DocId> = self
            .docs
            .values()
            .filter(|one| one.folder == Some(*id) && self.gone_with_its_mother(one))
            .map(|one| one.id)
            .collect();
        self.folders.remove(id);
        self.tombstones.insert(*id);
        let orphaned: Vec<FolderId> = self
            .folders
            .values()
            .filter(|one| one.parent == Some(*id))
            .map(|one| one.id)
            .collect();
        for child in orphaned {
            if let Some(folder) = self.folders.get_mut(&child) {
                folder.parent = None;
                folder.archived = folder.archived || away;
            }
        }
        for doc in self.docs.values_mut() {
            if doc.folder == Some(*id) {
                doc.folder = None;
                doc.lifted_from = agents.clone();
                doc.archived = doc.archived || (away && doc.page_of.is_none());
                if (doc.archived || with_tasks.contains(&doc.id)) && doc.page_of.is_none() {
                    doc.folder_was = gone.clone();
                }
            }
        }
    }

    pub(crate) fn folder_moved(&mut self, event: &Event, id: &FolderId, d: &Filed) {
        let deepest = crate::event::deepest_for(event.version);
        let landed = match d.folder {
            None => true,
            Some(parent) => {
                let room = parent.is_none_or(|at| self.has_room_under(at, deepest))
                    && !self.would_loop(*id, parent)
                    && self.depth(parent) + self.tallest_under(*id) <= deepest;
                if room && let Some(folder) = self.folders.get_mut(id) {
                    folder.parent = parent;
                }
                room
            }
        };
        if landed
            && let Some(order) = d.order.clone()
            && let Some(folder) = self.folders.get_mut(id)
        {
            folder.order = order;
        }
    }

    pub(crate) fn task_deleted(&mut self, event: &Event, id: &TaskId) {
        if self
            .tasks
            .get(id)
            .is_some_and(|task| task.read_as == Some(Reading::Story))
        {
            crate::witness::warn(
                crate::witness::channel::STORE,
                "a delete reached a task kept as a story, and was let go",
                &[
                    ("at", crate::witness::Fact::Id(id.to_string())),
                    ("by", crate::witness::Fact::Id(event.device.0.clone())),
                ],
            );
            return;
        }
        let root = crate::task_docs::owner(self, *id);
        // What its closing put away stays in the archive, as a folder's delete leaves what it held.
        let with_it: Vec<DocId> = self
            .docs
            .values()
            .filter(|one| self.gone_with_its_mother(one))
            .map(|one| one.id)
            .collect();
        let steps: Vec<crate::model::StepId> = self
            .tasks
            .get(id)
            .map(|task| task.steps.iter().map(|step| step.id).collect())
            .unwrap_or_default();
        self.tasks.remove(id);
        self.tombstones.insert(*id);
        for part in self.tasks.values_mut().filter(|t| t.part_of == Some(*id)) {
            part.part_of = None;
        }
        let orphaned: Vec<DocId> = with_it
            .into_iter()
            .filter(|one| {
                self.docs
                    .get(one)
                    .is_some_and(|kept| !self.mother_stands(kept))
            })
            .collect();
        for one in orphaned {
            if let Some(kept) = self.docs.get_mut(&one) {
                kept.archived = true;
            }
        }
        // A delete that never named the task's words takes them, unless another turn of its routine writes there.
        let kept = self.tasks.contains_key(&root)
            || self
                .tasks
                .iter()
                .filter(|(_, one)| one.after.is_some())
                .any(|(turn, _)| crate::task_docs::owner(self, *turn) == root);
        let words: Vec<DocId> = self
            .docs
            .values()
            .filter(|one| !kept && one.task_of == Some(root))
            .map(|one| one.id)
            .collect();
        for one in words {
            self.doc_deleted(&one);
        }
        // A routine's words outlive one of its turns, but the pages of that turn's steps go with it.
        let pages: Vec<DocId> = self
            .docs
            .values()
            .filter(|one| one.step_of.is_some_and(|step| steps.contains(&step)))
            .map(|one| one.id)
            .collect();
        for one in pages {
            self.doc_deleted(&one);
        }
    }

    pub(crate) fn doc_signed(&mut self, id: &DocId, d: &str) {
        if let Some(kept) = self.docs.get_mut(id) {
            // Unnamed writing is no longer offered to sign, yet a signature already in the log must still hold.
            if kept.guest && kept.by.is_some() {
                return;
            }
            let said = d.trim();
            let now = (!said.is_empty()).then(|| said.to_string());
            if kept.born_by.is_none() {
                kept.born_by.clone_from(&now);
            }
            kept.guest = false;
            kept.by = now;
        }
    }

    pub(crate) fn doc_deleted(&mut self, id: &DocId) {
        // A word that never heard of the trash still reaches what waits there.
        if self.trash.contains_key(id) {
            self.purge_row(*id);
            return;
        }
        // A task's words go with it or not at all, so a story that kept its task keeps them too.
        let task = self.docs.get(id).and_then(|one| one.task_of);
        if task.is_some_and(|task| {
            self.tasks
                .get(&task)
                .is_some_and(|one| one.read_as == Some(Reading::Story))
        }) {
            return;
        }
        // A page is part of its document, so it goes where the document goes.
        let pages: Vec<DocId> = self
            .docs
            .values()
            .filter(|one| one.page_of == Some(*id))
            .map(|one| one.id)
            .collect();
        for one in pages.into_iter().chain(std::iter::once(*id)) {
            if let Some(gone) = self.docs.remove(&one) {
                self.shed.insert(gone.file);
            }
            self.agent_notes.remove(&one);
            self.proposals.remove(&one);
            self.came.remove(&one);
            self.tombstones.insert(one);
        }
    }

    pub(crate) fn doc_compacted(
        &mut self,
        event: &Event,
        id: &DocId,
        print: &Option<String>,
        before: &Option<String>,
    ) {
        let said = crate::model::Compacted {
            at: event.timestamp,
            by: event.device.clone(),
            via: event.via.clone(),
            print: print.clone(),
            before: before.clone(),
        };
        self.doc_marked(id, |doc| doc.compacted = Some(said));
    }

    pub(crate) fn gist_said(&mut self, event: &Event, id: &DocId, d: &crate::event::Gist) {
        if !self.docs.contains_key(id) {
            return;
        }
        let note = crate::model::AgentNote {
            print: d.print.clone(),
            summary: d.summary.clone(),
            notes: d.notes.clone(),
            at: event.timestamp,
            by: event.device.clone(),
        };
        self.agent_notes.insert(*id, note);
    }

    pub(crate) fn proposal_said(&mut self, event: &Event, id: &DocId, d: &crate::event::Proposal) {
        match (&d.body, &d.settles) {
            (Some(body), _) if self.docs.contains_key(id) => {
                let said = crate::model::Proposed {
                    print: crate::docs::print_of_text(body),
                    body: body.to_string(),
                    base: d.base.clone(),
                    at: event.timestamp,
                    by: event.device.clone(),
                    via: event.via.clone(),
                };
                self.proposals.insert(*id, said);
            }
            (None, Some(settles))
                if self
                    .proposals
                    .get(id)
                    .is_some_and(|one| &one.print == settles) =>
            {
                if let Some(gone) = self.proposals.remove(id)
                    && d.taken
                    && !self.assistants.contains(&event.device)
                {
                    let came = crate::model::Came {
                        print: gone.print,
                        at: gone.at,
                        via: gone.via,
                    };
                    self.came.insert(*id, came);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn draft_said(
        &mut self,
        event: &Event,
        id: &crate::event::DraftId,
        d: &crate::event::Draft,
    ) {
        match (&d.made, &d.settles) {
            (Some(made), _) => {
                let said = crate::model::Drafted {
                    print: crate::agents::draft_print(made),
                    made: made.clone(),
                    at: event.timestamp,
                    by: event.device.clone(),
                    via: event.via.clone(),
                };
                self.drafts.insert(*id, said);
            }
            (None, Some(settles))
                if self.drafts.get(id).is_some_and(|one| &one.print == settles) =>
            {
                self.drafts.remove(id);
            }
            _ => {}
        }
    }

    pub(crate) fn doc_said(&mut self, event: &Event, id: &DocId, d: &Said) {
        let agreed = self.agreed(event, d);
        let with_task_agreed = d.with_task_agreed && !self.assistants.contains(&event.device);
        if let Some(kept) = self.docs.get_mut(id) {
            // Stamped only when what it names changes, so reading the same body again moves nothing.
            if let Some(named) = d.with_task
                && kept.with_task != named
            {
                kept.with_task = named;
                kept.with_task_at = named.map(|_| event.timestamp);
                // A word given for what it named before says nothing about what it names now.
                kept.with_task_agreed = None;
            }
            if with_task_agreed {
                kept.with_task_agreed = kept.with_task;
            }
            if let Some(print) = agreed {
                kept.agreed = Some(print);
                kept.agreed_by = Some(event.device.clone());
                kept.agreed_knowing = d.knows_computers;
            }
            // An older version kept a blank title as it was, which no row could show.
            kept.title = Some(crate::text::title_said(&d.title));
            kept.bytes = d.bytes;
            if let Some(print) = &d.print {
                // A note that reads the same body again is not a hand writing it.
                if kept.print.as_ref() != Some(print) {
                    kept.wrote_via = event.via.clone();
                }
                kept.print = Some(print.clone());
                kept.told.insert(event.device.0.clone(), print.clone());
            }
            // A note from a build that never read tags says nothing about them.
            if let Some(tags) = &d.tags {
                kept.tags = crate::tagging::worth_keeping(tags);
            }
            if let Some(lang) = &d.lang {
                kept.lang = lang.clone();
            }
            if let Some(key) = &d.key {
                kept.key = key.clone();
            }
            kept.brainstorm |= d.brainstorm;
            kept.diary |= d.diary;
            kept.wrote = Some(event.timestamp);
            kept.wrote_by = Some(event.device.clone());
            // A note with no hand on it says nothing about whose it was, which is not
            // the same as saying nobody's: settling a body read from disk must not wipe
            // the name the machine that wrote it put there.
            if let Some(by) = &d.by {
                kept.edited_by = Some(by.clone());
            }
        }
    }

    fn agreed(&self, event: &Event, d: &Said) -> Option<String> {
        (d.agreed && !self.assistants.contains(&event.device))
            .then(|| d.print.clone())
            .flatten()
    }

    pub(crate) fn diary_let(&mut self, event: &Event, open: bool) {
        if !self.assistants.contains(&event.device) {
            self.diary_open = open;
        }
    }

    pub(crate) fn relay_pass(&mut self, event: &Event, task: TaskId, seen: jiff::Timestamp) {
        if self.assistants.contains(&event.device) {
            return;
        }
        let was = self.relay_passed.entry(task).or_insert(seen);
        *was = (*was).max(seen);
    }

    pub(crate) fn relay_show(&mut self, event: &Event, task: TaskId) {
        if !self.assistants.contains(&event.device) {
            self.relay_passed.remove(&task);
        }
    }

    pub(crate) fn doc_flagged(&mut self, event: &Event, id: &DocId, d: &crate::event::Flag) {
        let said = flagged_by(event, d);
        self.doc_marked(id, |doc| doc.flagged = Some(said));
    }

    pub(crate) fn idea_flagged(
        &mut self,
        event: &Event,
        id: &DocId,
        idea: &crate::event::Idea,
        d: &crate::event::Flag,
    ) {
        let said = crate::model::FlaggedIdea {
            idea: idea.clone(),
            mark: flagged_by(event, d),
        };
        self.doc_marked(id, |doc| {
            doc.ideas_flagged.retain(|one| one.idea != said.idea);
            doc.ideas_flagged.push(said);
        });
    }

    pub(crate) fn doc_marked(&mut self, id: &DocId, mark: impl FnOnce(&mut Kept)) {
        if let Some(doc) = self.docs.get_mut(id) {
            mark(doc);
        }
    }

    pub(crate) fn doc_added(&mut self, event: &Event, id: &DocId, d: &crate::event::DocAdd) {
        if self.trash.contains_key(id) {
            return;
        }
        // Every machine names a task's document and its steps' pages alike, so the second making must not undo the first.
        if (d.task_of.is_some() || d.step_of.is_some()) && self.docs.contains_key(id) {
            return;
        }
        // Words made for a task already erased elsewhere have nothing left to belong to.
        let later = |task| self.tasks.values().any(|one| one.after == Some(task));
        if d.task_of
            .is_some_and(|task| self.tombstones.contains(&task) && !later(task))
        {
            self.shed.insert(d.file.clone());
            self.tombstones.insert(*id);
            return;
        }
        // A step's page made for words already deleted has nothing left to hang from.
        if d.step_of.is_some() && d.page_of.is_some_and(|up| self.tombstones.contains(&up)) {
            self.shed.insert(d.file.clone());
            self.tombstones.insert(*id);
            return;
        }
        // A page of a page is not a thing; the deeper one is kept as a document. A step's page
        // keeps where it hangs while its task's words are still on their way.
        let page_of = d.page_of.filter(|up| match self.docs.get(up) {
            Some(one) => one.page_of.is_none(),
            None => d.step_of.is_some(),
        });
        let under = page_of.and_then(|up| self.docs.get(&up));
        let sown = d.sown && crate::untouched::written_as_sown(d) && under.is_none_or(|up| up.sown);
        let agreed = d.said.as_ref().and_then(|said| self.agreed(event, said));
        let with_task = d.said.as_ref().and_then(|one| one.with_task).flatten();
        let with_task_agreed = d.said.as_ref().is_some_and(|one| one.with_task_agreed)
            && !self.assistants.contains(&event.device);
        self.docs.insert(
            *id,
            Kept {
                id: *id,
                file: d.file.clone(),
                order: d.order.clone(),
                title: d.said.as_ref().map(|one| one.title.clone()),
                bytes: d.said.as_ref().and_then(|one| one.bytes),
                print: d.said.as_ref().and_then(|one| one.print.clone()),
                told: d
                    .said
                    .as_ref()
                    .and_then(|one| one.print.clone())
                    .map(|print| [(event.device.0.clone(), print)].into())
                    .unwrap_or_default(),
                wrote: Some(d.wrote.or(d.made).unwrap_or(event.timestamp)),
                made: Some(d.made.unwrap_or(event.timestamp)),
                made_by: Some(event.device.clone()),
                wrote_by: Some(event.device.clone()),
                wrote_via: event.via.clone(),
                by: d.by.clone().or_else(|| here(d, &self.signed)),
                born_by: d.by.clone().or_else(|| here(d, &self.signed)),
                edited_by: d.said.as_ref().and_then(|one| one.by.clone()),
                guest: d.guest,
                sown,
                sown_print: crate::untouched::written_as_sown(d)
                    .then(|| d.said.as_ref().and_then(|one| one.print.clone()))
                    .flatten(),
                folder: match under {
                    Some(one) => one.folder,
                    None => d.folder,
                },
                page_of,
                archived: page_of.is_none() && under.is_some_and(|one| one.archived),
                locked: false,
                tags: crate::tagging::worth_keeping(
                    &d.said
                        .as_ref()
                        .and_then(|one| one.tags.clone())
                        .unwrap_or_default(),
                ),
                flagged: None,
                ideas_flagged: Vec::new(),
                brainstorm: d.said.as_ref().is_some_and(|one| one.brainstorm),
                diary: d.said.as_ref().is_some_and(|one| one.diary),
                compacted: None,
                folder_was: None,
                lifted_from: None,
                task_of: d.task_of,
                step_of: d.step_of,
                with_task,
                with_task_at: with_task.map(|_| event.timestamp),
                with_task_agreed: with_task.filter(|_| with_task_agreed),
                lang: d.said.as_ref().and_then(|one| one.lang.clone()).flatten(),
                translation_of: None,
                joined: None,
                key: d.said.as_ref().and_then(|one| one.key.clone()).flatten(),
                edited: d.edited.clone(),
                agreed_by: agreed.is_some().then(|| event.device.clone()),
                agreed_knowing: agreed.is_some()
                    && d.said.as_ref().is_some_and(|one| one.knows_computers),
                agreed,
                placed_by: None,
            },
        );
    }

    pub(crate) fn doc_tongued(&mut self, event: &Event, id: &DocId, d: &crate::event::Tongue) {
        let bare = |one: &Kept| one.page_of.is_none() && one.task_of.is_none();
        if !self.docs.get(id).is_some_and(bare) {
            return;
        }
        // Joining a member joins its anchor, so a group is only ever one level deep.
        let anchor = d.of.map(|of| {
            self.docs
                .get(&of)
                .and_then(|one| one.translation_of)
                .unwrap_or(of)
        });
        if anchor == Some(*id)
            || anchor.is_some_and(|one| self.docs.get(&one).is_some_and(|up| !bare(up)))
        {
            return;
        }
        // An anchor joining another brings its own languages along.
        if let Some(anchor) = anchor {
            for one in self.docs.values_mut() {
                if one.translation_of == Some(*id) {
                    one.translation_of = Some(anchor);
                    one.joined = Some(event.timestamp);
                }
            }
        }
        // Handed to another anchor of the same group, it keeps its place among the languages.
        let staying = anchor.is_some_and(|one| {
            let of = |kept: &Kept| kept.translation_of.unwrap_or(kept.id);
            self.docs.get(&one).map(of) == self.docs.get(id).map(of)
        });
        if let Some(kept) = self.docs.get_mut(id) {
            kept.translation_of = anchor;
            if !staying {
                kept.joined = anchor.map(|_| event.timestamp);
            }
        }
    }

    pub(crate) fn doc_moved(&mut self, id: &DocId, d: &Filed) {
        if let Some(page_of) = d.page_of {
            let holds_pages = self.docs.values().any(|one| one.page_of == Some(*id));
            let allowed = page_of.filter(|up| {
                up != id
                    && !holds_pages
                    && self.docs.get(up).is_some_and(|one| one.page_of.is_none())
            });
            // Refusing to hang it somewhere is not a reason to unhang it from where it is.
            if allowed.is_some() || page_of.is_none() {
                let under = allowed
                    .and_then(|up| self.docs.get(&up))
                    .map(|one| one.folder);
                // Only the cover it is walking out of: a folder above it holds it
                // just the same once it is a document of its own.
                let leaving = allowed.is_none()
                    && self.docs.get(id).is_some_and(|one| {
                        !one.archived
                            && !one.folder.is_some_and(|at| self.folder_away(at))
                            && self.held_away(one)
                    });
                let beside = allowed.map(|up| {
                    crate::order::last_of(
                        self.docs
                            .values()
                            .filter(|one| one.page_of == Some(up))
                            .map(|one| one.order.as_str()),
                    )
                });
                if let Some(doc) = self.docs.get_mut(id) {
                    doc.page_of = allowed;
                    if let Some(folder) = under {
                        doc.folder = folder;
                        doc.archived = false;
                        doc.folder_was = None;
                        doc.flagged = None;
                        doc.locked = false;
                        doc.order = beside.unwrap_or_else(|| doc.order.clone());
                    }
                    if leaving {
                        doc.archived = true;
                    }
                }
            }
        }
        if let Some(order) = d.order.clone()
            && let Some(doc) = self.docs.get_mut(id)
        {
            doc.order = order;
        }
        if let Some(folder) = d.folder
            && let Some(doc) = self.docs.get_mut(id)
            && doc.page_of.is_none()
        {
            doc.folder = folder;
            doc.folder_was = None;
            doc.lifted_from = None;
        }
        // Pages live where their document lives, and follow it without being told.
        if let Some(under) = self.docs.get(id).filter(|one| one.page_of.is_none()) {
            let (parent, folder) = (under.id, under.folder);
            for one in self.docs.values_mut() {
                if one.page_of == Some(parent) {
                    one.folder = folder;
                    one.folder_was = None;
                }
            }
        }
    }
}

// A look says only what it changes, and an icon or a colour this build does not know is dropped.
pub(crate) fn looked(
    icon: &mut Option<String>,
    color: &mut Option<String>,
    d: &crate::event::Look,
) {
    if let Some(said) = &d.icon {
        *icon = said.clone().filter(|key| crate::model::icon::known(key));
    }
    if let Some(said) = &d.color {
        *color = said
            .clone()
            .filter(|key| crate::model::hue::kept(key).is_some());
    }
}

fn flagged_by(event: &Event, d: &crate::event::Flag) -> crate::model::Flagged {
    crate::model::Flagged {
        at: d.at.unwrap_or(event.timestamp),
        by: d.by.clone().unwrap_or_else(|| event.device.clone()),
        body: d.body.clone(),
        via: d.via.clone().or_else(|| event.via.clone()),
        reason: d.reason.clone(),
        instead: d.instead.clone(),
    }
}

#[cfg(test)]
#[path = "applying_test.rs"]
mod tests;
