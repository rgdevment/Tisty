use std::path::Path;
use std::sync::Mutex;

use serde_json::Value;
use tisty_core::State;
use tisty_core::api::documents::diary;
use tisty_core::api::documents::docs::{self, BODY_AT_MOST};
use tisty_core::api::documents::kinds::{self, Mode, Rewrite};
use tisty_core::api::documents::places::Making;
use tisty_core::api::documents::policy::{self, Plugins};
use tisty_core::api::links::brainstorm;
use tisty_core::api::syncing::agents;
use tisty_core::api::tasks::assistant_notes;
use tisty_core::api::tasks::herald::Happening;
use tisty_core::event::Idea;
use tisty_core::model::{Kept, TaskId};
use tisty_markdown::front;
use tisty_plugin::bridge::{Kind, Method, Seen, Target, reaches};
use tisty_plugin::calls::docs::{
    DocWritten, DocsAddEntry, DocsAppend, DocsCreate, DocsMoveEntry, DocsUnflag, DocsUpdate,
    EntryGoes, EntryMoved,
};
use tisty_plugin::calls::{Fault, read};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;
use tisty_plugin::sheets::may_show;

use crate::answers::laying::held_alone;
use crate::answers::papers::{book_of, made_with, named_anew, unwritten, writable};
use crate::plugin_bridge::why::{because, told, unread};
use crate::plugin_bridge::{
    Refused, admitted, caught_up, class_kept, doc_judged, doc_named, doc_writable, folders_up,
    json, linked_to, own_kinds,
};
use crate::to_window::ToWindow;
use crate::viewing::Stirred;
use crate::{Refusal, Session};

pub const PERMISSION: &str = "docs.write";

#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub id: TaskId,
    pub title: String,
}

#[derive(Debug)]
pub struct Written {
    pub said: Value,
    pub doc: String,
    pub stirred: Vec<Stirred>,
    pub told: bool,
    pub task: Option<Made>,
}

pub fn answers(method: Method) -> bool {
    method.permission() == PERMISSION
}

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Written, Fault> {
    admitted(record, method)?;
    caught_up(session)?;
    let said = Asked {
        session,
        record,
        stopped,
    };
    let written = match method {
        Method::DocsUpdate => said.rewritten(&read(args)?),
        Method::DocsAppend => said.appended(&read(args)?),
        Method::DocsAddEntry => said.added(&read(args)?),
        Method::DocsCreate => said.created(&read(args)?),
        Method::DocsUnflag => said.unflagged(read(args)?),
        Method::DocsMoveEntry => said.moved(&read(args)?),
        _ => Err(Refused::Unknown.into()),
    }?;
    let _ = caught_up(session);
    Ok(written)
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Told {
    pub plugin: String,
    pub doc: String,
}

pub fn said(app: &tauri::AppHandle, record: &Installed, written: Written) -> Value {
    for stirred in written.stirred {
        let _ = ToWindow::Stirred(Some(stirred)).to(app, "main");
    }
    if let Some(Made { id, title }) = written.task {
        let _ = ToWindow::Stirred(None).everywhere(app);
        if written.told {
            let told = crate::plugin_tasks::Told {
                plugin: record.id.clone(),
                task: id.to_string(),
            };
            let _ = ToWindow::PluginTask(told).to(app, "main");
        } else {
            let _ = crate::herald::told(app, Happening::Filed { title });
        }
        return written.said;
    }
    if written.told {
        let told = Told {
            plugin: record.id.clone(),
            doc: written.doc,
        };
        let _ = ToWindow::PluginDoc(told).to(app, "main");
    }
    written.said
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ideas {
    AsTheyAre,
    Arriving,
}

struct Change {
    file: String,
    was: String,
    will: String,
    class: &'static str,
}

struct Asked<'a> {
    session: &'a Mutex<Session>,
    record: &'a Installed,
    stopped: &'a dyn Fn() -> bool,
}

// What the person writes on a wall of notes is theirs, whether it is the sheet of ideas or a document seen as one.
fn shown_as<'a>(class: &'a str, body: &str) -> &'a str {
    match class == policy::DOC && front::noted(body) {
        true => policy::IDEAS,
        false => class,
    }
}

// Told in full, as the sheet of a day names it: "2026-12" or a time with it is no day.
fn day_said(said: &str) -> Option<jiff::civil::Date> {
    said.parse()
        .ok()
        .filter(|day: &jiff::civil::Date| day.to_string() == said)
}

fn body(said: &str) -> Result<&str, Fault> {
    if said.len() as u64 > BODY_AT_MOST {
        return Err(Refused::TooBig.into());
    }
    match said.trim().is_empty() || !plain(said) {
        true => Err(Fault::invalid("text")),
        false => Ok(said),
    }
}

impl Asked<'_> {
    fn rewritten(&self, asked: &DocsUpdate) -> Result<Written, Fault> {
        let will = body(&asked.text)?;
        self.changed(asked.id.as_str(), |was| {
            let print = docs::print_of_text(was);
            match print == asked.print {
                true => Ok(will.to_owned()),
                false => Err(Fault::changed(print)),
            }
        })
    }

    fn appended(&self, asked: &DocsAppend) -> Result<Written, Fault> {
        let more = body(&asked.text)?;
        self.changed(asked.id.as_str(), |was| Ok(docs::appended(was, more)))
    }

    fn changed(
        &self,
        id: &str,
        make: impl FnOnce(&str) -> Result<String, Fault>,
    ) -> Result<Written, Fault> {
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        let change = self.judged(&now, id, Ideas::AsTheyAre, make)?;
        let persons = self.persons(shown_as(change.class, &change.was));
        self.put(&mut now, alone, change, persons)
    }

    fn judged(
        &self,
        now: &Session,
        id: &str,
        ideas: Ideas,
        make: impl FnOnce(&str) -> Result<String, Fault>,
    ) -> Result<Change, Fault> {
        let root = now.paths.docs();
        let kept = doc_named(&now.state, id)
            .filter(|kept| doc_writable(&now.state, self.record, kept))
            .ok_or(Refused::Missing)?;
        if agents::owns(&root, &now.state, kept) {
            return Err(because(
                Refused::Unfit,
                Refusal::of("agentDocNotForPlugins"),
            ));
        }
        if linked_to(&now.paths, &kept.file) {
            return Err(Refused::Unfit.into());
        }
        if kept.compacted.is_some() {
            return Err(because(Refused::Unfit, Refusal::of("compactionUnjudged")));
        }
        writable(&now.state, &kept.file).map_err(refused)?;
        let class = policy::class_held(&root, &now.state, kept);
        let file = kept.file.clone();
        let was = docs::read(&root, &file).map_err(unread)?;
        let will = docs::settled(&make(&was)?);
        if will.len() as u64 > BODY_AT_MOST {
            return Err(Refused::TooBig.into());
        }
        let declared = kinds::declared(class);
        if declared.is_some_and(|one| one.write.rewrite == Rewrite::No) {
            return Err(Refused::Unfit.into());
        }
        let as_notes = front::noted(&was) && front::noted(&will);
        let holds_ideas = declared.is_some() || as_notes || ideas == Ideas::Arriving;
        if agents::claimed(&was) || agents::claimed(&will) || !class_kept(&was, &will, holds_ideas)
        {
            return Err(Refused::Unfit.into());
        }
        let most = declared.and_then(|one| Some(one.entries.as_ref()?.at_most));
        if most.is_some_and(|most| longer(&was, &will, most)) {
            return Err(Fault::invalid("text"));
        }
        if (self.stopped)() {
            return Err(Refused::Cancelled.into());
        }
        Ok(Change {
            file,
            was,
            will,
            class,
        })
    }

    fn put(
        &self,
        now: &mut Session,
        alone: docs::Alone,
        change: Change,
        persons: bool,
    ) -> Result<Written, Fault> {
        let Change {
            file, was, will, ..
        } = change;
        let root = now.paths.docs();
        let print = docs::print_of_text(&was);
        if persons {
            let body = will.clone();
            crate::answers::papers::written_open(now, alone, file.clone(), body, None, Some(print))
                .map_err(|why| fault_of(&root, &file, refused(why)))?;
            let whole = docs::read(&root, &file).unwrap_or(will);
            return written(&file, &was, &whole, false);
        }
        let made = now.as_plugin(&self.record.id, |now| {
            let made = docs::rewrite(&alone, &now.writer(), &file, &will, &print)
                .map_err(|why| refused(unwritten(why)))?;
            let docs::Rewrite::Made { whole, .. } = made else {
                return Err(Refused::Changed.into());
            };
            now.corpus.forget(&file);
            let title = docs::titled(&whole);
            let book = book_of(now, &file, &title);
            now.retell(&file, &whole, None);
            named_anew(now, &alone, book, &file, &title);
            Ok(whole)
        });
        let whole = made.map_err(|why: Fault| fault_of(&root, &file, why))?;
        written(&file, &was, &whole, true)
    }

    fn moved(&self, asked: &DocsMoveEntry) -> Result<Written, Fault> {
        let to = asked.to.0.as_ref().map(|to| to.as_str());
        let today = crate::today();
        let day = match (asked.kind, to) {
            (EntryGoes::Diary, Some(day)) => day_said(day)
                .filter(|day| *day <= today)
                .ok_or_else(|| Fault::invalid("to"))?,
            _ => today,
        };
        match (asked.kind, to) {
            (EntryGoes::Doc, None) => {
                return Err(Fault::invalid("to"));
            }
            (EntryGoes::Doc, Some(to)) if to == asked.doc.as_str() => {
                return Err(Refused::Unfit.into());
            }
            _ => {}
        }
        if asked.kind == EntryGoes::Task {
            crate::plugin_tasks::writes(self.record)?;
        }
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        let mut entry = None;
        let leaving = self.judged(&now, asked.doc.as_str(), Ideas::AsTheyAre, |was| {
            let print = docs::print_of_text(was);
            if print != asked.print {
                return Err(Fault::changed(print));
            }
            let found = one_entry(was, &asked.heading, asked.text.0.as_deref())?;
            let left = brainstorm::without(was, &found).ok_or(Refused::Failed)?;
            entry = Some(found);
            Ok(left)
        })?;
        let entry = entry.ok_or(Refused::Failed)?;
        let by_entries =
            kinds::declared(leaving.class).is_some_and(|one| one.write.mode == Mode::AppendEntries);
        if !by_entries && !front::noted(&leaving.was) {
            return Err(Refused::Unfit.into());
        }
        let persons = self.persons(shown_as(leaving.class, &leaving.was));
        let arrived = match (asked.kind, to) {
            (EntryGoes::Task, list) => {
                drop(alone);
                self.to_a_task(&mut now, &entry.text, &leaving.file, list, persons)
            }
            (EntryGoes::Doc, to) => {
                let filed = brainstorm::filed(&entry.text, &entry.heading);
                let to = to.unwrap_or_default();
                let change = self.judged(&now, to, Ideas::Arriving, |was| {
                    Ok(docs::appended(was, &filed))
                })?;
                if kinds::declared(change.class).is_some() {
                    return Err(Refused::Unfit.into());
                }
                self.put(&mut now, alone, change, persons)
            }
            (EntryGoes::Diary, _) => self.to_the_diary(&mut now, alone, &entry, day, persons),
        }?;
        let root = now.paths.docs();
        let left =
            docs::hold(&root).and_then(|alone| self.put(&mut now, alone, leaving, persons).ok());
        let said = EntryMoved {
            id: arrived.doc.clone(),
            removed: left.is_some(),
            title: arrived.task.as_ref().map(|made| made.title.clone()),
        };
        Ok(Written {
            said: json(&said)?,
            stirred: arrived
                .stirred
                .into_iter()
                .chain(left.into_iter().flat_map(|one| one.stirred))
                .collect(),
            ..arrived
        })
    }

    fn to_a_task(
        &self,
        now: &mut Session,
        text: &str,
        file: &str,
        list: Option<&str>,
        persons: bool,
    ) -> Result<Written, Fault> {
        let made = crate::plugin_tasks::from_an_entry(now, self.record, text, file, list, persons)?;
        Ok(Written {
            said: Value::Null,
            doc: made.id.to_string(),
            stirred: Vec::new(),
            told: !persons,
            task: Some(made),
        })
    }

    fn to_the_diary(
        &self,
        now: &mut Session,
        alone: docs::Alone,
        entry: &Idea,
        day: jiff::civil::Date,
        persons: bool,
    ) -> Result<Written, Fault> {
        if !class_reached(&now.state, self.record, policy::DIARY) {
            return Err(Refused::Missing.into());
        }
        let root = now.paths.docs();
        // Today's page is made when there is none; another day's is the person's to begin.
        let begun = diary::book_of(&root, &now.state, day.year())
            .and_then(|book| diary::page_of(&now.state, book.id, day.month()))
            .is_some();
        if day != crate::today() && !begun {
            return Err(Refused::Missing.into());
        }
        let (page, was) = self.signing(now, persons, |now| -> Result<_, Fault> {
            let page = crate::answers::diary::opening(now, &alone, day)
                .map_err(refused)?
                .page;
            kept_inside(now, &page)?;
            let was = docs::read(&root, &page).unwrap_or_default();
            crate::answers::diary::filing(now, alone, &entry.text, &entry.heading, day)
                .map_err(refused)?;
            Ok((page, was))
        })?;
        let whole = docs::read(&root, &page).unwrap_or_else(|_| was.clone());
        written(&page, &was, &whole, !persons)
    }

    fn unflagged(&self, asked: DocsUnflag) -> Result<Written, Fault> {
        let id = asked.doc.as_str();
        let idea = Idea {
            heading: asked.heading,
            text: asked.text,
        };
        let mut now = crate::held(self.session);
        let kept = doc_named(&now.state, id)
            .filter(|kept| doc_writable(&now.state, self.record, kept))
            .ok_or(Refused::Missing)?;
        writable(&now.state, &kept.file).map_err(refused)?;
        if !kept.ideas_flagged.iter().any(|one| one.idea == idea) {
            return Err(Refused::Missing.into());
        }
        let root = now.paths.docs();
        let class = policy::class_held(&root, &now.state, kept);
        let file = kept.file.clone();
        let whole = docs::read(&root, &file).map_err(unread)?;
        if (self.stopped)() {
            return Err(Refused::Cancelled.into());
        }
        let persons = self.persons(shown_as(class, &whole));
        let lift = |now: &mut Session| crate::answers::brainstorming::unflagging(now, &file, idea);
        self.signing(&mut now, persons, lift).map_err(refused)?;
        written(&file, &whole, &whole, !persons)
    }

    fn added(&self, asked: &DocsAddEntry) -> Result<Written, Fault> {
        let declared =
            kinds::declared(asked.kind.as_str()).ok_or_else(|| Fault::invalid("kind"))?;
        let class = declared.kind.as_str();
        let dated = match declared.write.mode {
            Mode::AppendDated => true,
            Mode::AppendEntries => false,
            Mode::Free | Mode::None => return Err(Refused::Unfit.into()),
        };
        let words = body(&asked.text)?;
        let note = match asked.note && !dated {
            true => return Err(Fault::invalid("note")),
            false => asked.note,
        };
        let most = match &declared.entries {
            Some(entries) => Some(entries.at_most),
            None => note.then_some(brainstorm::IDEA_AT_MOST),
        };
        if most.is_some_and(|most| too_long(words, most)) {
            return Err(Refused::TooBig.into());
        }
        let title = match asked.title.0.as_ref().map(|title| title.as_str()) {
            Some(title) if title.chars().any(char::is_control) => {
                return Err(Fault::invalid("title"));
            }
            Some(title) => title,
            None if !dated => return Err(Fault::invalid("title")),
            None => "",
        };
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        if !class_reached(&now.state, self.record, class) {
            return Err(Refused::Missing.into());
        }
        if (self.stopped)() {
            return Err(Refused::Cancelled.into());
        }
        let root = now.paths.docs();
        let (now_here, roll) = (jiff::ZonedDateTime::now(), brainstorm::roll());
        let at = now_here.datetime();
        let persons = self.persons(class);
        // On the page of a day nothing else tells its words from the person's own.
        let signed = (dated && !note && declared.write.signed && !persons)
            .then(|| assistant_notes::signed_by(&self.record.name, &now_here, words));
        let words = signed.as_deref().unwrap_or(words);
        let make = |now: &mut Session| -> Result<(String, String), Fault> {
            match dated {
                true => {
                    let day = at.date();
                    let page = crate::answers::diary::opening(now, &alone, day)
                        .map_err(refused)?
                        .page;
                    kept_inside(now, &page)?;
                    let was = docs::read(&root, &page).unwrap_or_default();
                    match note {
                        true => crate::answers::diary::sticking(now, alone, words, at, roll),
                        false => crate::answers::diary::writing(now, alone, words, day),
                    }
                    .map_err(refused)?;
                    Ok((page, was))
                }
                false => {
                    let known = now.brainstorm.clone();
                    let sheet = brainstorm::find(&root, &now.state, known.as_deref(), true)
                        .map(|(kept, body)| (kept.file.clone(), body));
                    let was = match sheet {
                        Some((file, body)) => {
                            kept_inside(now, &file)?;
                            body
                        }
                        None => {
                            self.sheet_free(now, &root)?;
                            String::new()
                        }
                    };
                    let made =
                        crate::answers::brainstorming::jotting(now, alone, words, title, at, roll)
                            .map_err(refused)?;
                    Ok((made.file, was))
                }
            }
        };
        let made = self.signing(&mut now, persons, make);
        let (file, was) = made.map_err(|fault| match fault.why {
            // The document can hold no more, whatever the length of what was sent.
            Refused::TooBig => Refused::Unfit.into(),
            _ => fault,
        })?;
        // It is written already: refused for the look back, it would be written again.
        let whole = docs::read(&root, &file).unwrap_or_else(|_| was.clone());
        written(&file, &was, &whole, !persons)
    }

    // One that cannot be read now is still the sheet of ideas: it is waited for, and no second one made.
    fn sheet_free(&self, now: &Session, root: &Path) -> Result<(), Fault> {
        let last = now.brainstorm.as_deref();
        let held = now
            .state
            .docs
            .values()
            .filter(|one| one.page_of.is_none() && !now.state.held_away(one))
            .filter(|one| one.brainstorm || last == Some(one.file.as_str()))
            .filter_map(|one| docs::read(root, &one.file).err())
            .find(tisty_core::Error::held_open);
        held.map_or(Ok(()), |why| Err(unread(why)))
    }

    fn created(&self, asked: &DocsCreate) -> Result<Written, Fault> {
        let seed = body(&asked.text)?;
        if agents::claimed(seed) || !own_kinds(seed, &self.record.id) {
            return Err(Refused::Unfit.into());
        }
        let folder = asked.folder.0.map(|at| at.0);
        let mut now = crate::held(self.session);
        let folders = folders_up(&now.state, folder);
        let target = Target::Doc {
            folders: &folders,
            root: folder
                .filter(|at| agents::holds_folder(&now.state, *at))
                .map(|_| Root::Agents),
            held_back: false,
            kind: Kind::DOC,
        };
        if !reaches(self.record, PERMISSION, target)
            || folder.is_some_and(|at| !now.state.folders.contains_key(&at))
        {
            return Err(Refused::Missing.into());
        }
        if let Some(at) = folder {
            crate::folder_open(&now.state, at, true).map_err(refused)?;
        }
        crate::answers::placing::may_make(&now, folder, None, Making::Doc)
            .map_err(|_| Refused::Unfit)?;
        if (self.stopped)() {
            return Err(Refused::Cancelled.into());
        }
        let made = now
            .as_plugin(&self.record.id, |now| made_with(now, folder, None, seed))
            .map_err(refused)?;
        written(&made.id, "", &docs::settled(seed), true)
    }

    fn signing<T>(
        &self,
        now: &mut Session,
        persons: bool,
        run: impl FnOnce(&mut Session) -> T,
    ) -> T {
        match persons {
            true => run(now),
            false => now.as_plugin(&self.record.id, run),
        }
    }

    fn persons(&self, class: &str) -> bool {
        self.record.came_with_tisty()
            && may_show(self.record, class)
            && kinds::declared(class).is_some_and(|one| one.write.persons)
    }
}

fn written(file: &str, was: &str, whole: &str, told: bool) -> Result<Written, Fault> {
    let said = DocWritten {
        id: file.to_owned(),
        print: docs::print_of_text(whole),
    };
    Ok(Written {
        said: json(&said)?,
        doc: file.to_owned(),
        stirred: vec![Stirred::of(file, was, whole)],
        told,
        task: None,
    })
}

fn one_entry(body: &str, heading: &str, text: Option<&str>) -> Result<Idea, Fault> {
    let mut named = brainstorm::ideas_on(body);
    named.retain(|one| one.heading == heading);
    named.dedup();
    let several = named.len() > 1;
    if several {
        let asked = text.map(|said| said.trim_matches(tisty_markdown::is_blank));
        named.retain(|one| Some(one.text.as_str()) == asked);
        named.truncate(1);
    }
    let one = named.pop().ok_or(match several {
        true => Refused::Unfit,
        false => Refused::Missing,
    })?;
    match one.text.is_empty() {
        true => Err(Refused::Unfit.into()),
        false => Ok(one),
    }
}

fn fault_of(root: &Path, file: &str, fault: Fault) -> Fault {
    match (fault.why, docs::read(root, file)) {
        (Refused::Changed, Ok(now)) => Fault {
            reason: fault.reason,
            ..Fault::changed(docs::print_of_text(&now))
        },
        _ => fault,
    }
}

fn kept_inside(now: &Session, file: &str) -> Result<(), Refused> {
    match linked_to(&now.paths, file) {
        true => Err(Refused::Unfit),
        false => Ok(()),
    }
}

fn too_long(entry: &str, most: usize) -> bool {
    entry.trim().chars().count() > most
}

fn longer(was: &str, will: &str, most: usize) -> bool {
    let had = brainstorm::ideas_on(was);
    brainstorm::ideas_on(will)
        .iter()
        .any(|one| too_long(&one.text, most) && !had.iter().any(|old| old.text == one.text))
}

fn plain(said: &str) -> bool {
    !said
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}

pub(crate) fn class_reached(state: &State, record: &Installed, class: &str) -> bool {
    let of_class =
        |kept: &&Kept| kept.page_of.is_none() && policy::class_unread(state, kept) == class;
    let mut there = state.papers().filter(of_class).peekable();
    if there.peek().is_some() {
        return there.all(|kept| doc_judged(state, record, kept, PERMISSION, false));
    }
    let seen = match policy::of(state, class).plugins {
        Plugins::Visible => Seen::Visible,
        Plugins::Own => Seen::Own,
        Plugins::Hidden => Seen::Hidden,
    };
    let types = [class.to_owned()];
    let kind = Kind {
        seen,
        types: &types,
    };
    let target = Target::Doc {
        folders: &[],
        root: None,
        held_back: false,
        kind,
    };
    reaches(record, PERMISSION, target)
}

fn refused(why: Refusal) -> Fault {
    let near = match why.code {
        "documentLocked" | "documentAway" | "folderAwayHolds" => Refused::Locked,
        "diaryBehind" => Refused::Behind,
        "documentMoved" => Refused::Changed,
        "documentTooLong" => Refused::TooBig,
        "documentBeingWritten" | "documentHeldOpen" | "storeBusy" => Refused::Busy,
        "untitled" | "ideaTooLong" => Refused::Invalid,
        "noSuchDoc" | "inTrash" | "noSuchFolder" => return Refused::Missing.into(),
        _ => return told(why),
    };
    because(near, why)
}

#[cfg(test)]
#[path = "plugin_docs_test.rs"]
mod tests;
