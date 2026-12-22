use std::sync::Mutex;

use serde_json::{Value, json};
use tisty_core::State;
use tisty_core::api::documents::docs::{self, BODY_AT_MOST};
use tisty_core::api::documents::kinds::{self, Mode, Rewrite};
use tisty_core::api::documents::places::Making;
use tisty_core::api::documents::policy::{self, Plugins};
use tisty_core::api::links::brainstorm;
use tisty_core::api::syncing::agents;
use tisty_core::model::{DocId, FolderId, Kept};
use tisty_plugin::bridge::{Kind, Method, Seen, Target, holds, reaches};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;
use tisty_plugin::sheets::may_show;

use crate::answers::laying::held_alone;
use crate::answers::papers::{book_of, made_with, named_anew, writable};
use crate::plugin_bridge::{
    Refused, caught_up, class_kept, class_of, doc_judged, doc_writable, folders_up, linked_to,
    own_kinds, text_arg,
};
use crate::to_window::ToWindow;
use crate::viewing::Stirred;
use crate::{Refusal, Session};

#[path = "plugin_docs_move.rs"]
mod moving;

pub const PERMISSION: &str = "docs.write";

const TITLE_AT_MOST: usize = 200;

#[derive(Debug)]
pub struct Written {
    pub said: Value,
    pub doc: String,
    pub task: Option<String>,
    pub stirred: Vec<Stirred>,
    pub told: bool,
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
) -> Result<Written, Refused> {
    if !holds(record, PERMISSION) {
        return Err(Refused::Denied);
    }
    if !only_known(method, args) {
        return Err(Refused::Invalid);
    }
    caught_up(session)?;
    let said = Asked {
        session,
        record,
        args,
        stopped,
    };
    let written = match method {
        Method::DocsUpdate => said.rewritten(),
        Method::DocsAppend => said.appended(),
        Method::DocsAddEntry => said.added().map_err(|why| match why {
            Refused::TooBig => Refused::Unfit,
            why => why,
        }),
        Method::DocsCreate => said.created(),
        Method::DocsUnflag => said.unflagged(),
        Method::DocsMoveEntry => said.moved(),
        _ => Err(Refused::Unknown),
    }?;
    let _ = caught_up(session);
    Ok(written)
}

fn only_known(method: Method, args: &Value) -> bool {
    let known: &[&str] = match method {
        Method::DocsUpdate => &["id", "print", "text"],
        Method::DocsAppend => &["id", "text"],
        Method::DocsAddEntry => &["type", "text", "title", "note"],
        Method::DocsCreate => &["text", "folder"],
        Method::DocsUnflag => &["id", "heading", "text"],
        Method::DocsMoveEntry => &["id", "entry", "print", "kind", "to"],
        _ => return false,
    };
    args.as_object()
        .is_some_and(|all| all.keys().all(|key| known.contains(&key.as_str())))
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Told {
    pub plugin: String,
    pub doc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
}

pub fn said(app: &tauri::AppHandle, record: &Installed, written: Written) -> Value {
    for stirred in written.stirred {
        let _ = ToWindow::Stirred(Some(stirred)).to(app, "main");
    }
    if written.told {
        let told = Told {
            plugin: record.id.clone(),
            doc: written.doc,
            task: written.task,
        };
        let _ = ToWindow::PluginDoc(told).to(app, "main");
    }
    written.said
}

struct Asked<'a> {
    session: &'a Mutex<Session>,
    record: &'a Installed,
    args: &'a Value,
    stopped: &'a dyn Fn() -> bool,
}

impl Asked<'_> {
    fn text(&self, key: &str) -> Result<&str, Refused> {
        text_arg(self.args, key)?.ok_or(Refused::Invalid)
    }

    fn body(&self) -> Result<&str, Refused> {
        let said = self.text("text")?;
        if said.len() as u64 > BODY_AT_MOST {
            return Err(Refused::TooBig);
        }
        match said.trim().is_empty() || !plain(said) {
            true => Err(Refused::Invalid),
            false => Ok(said),
        }
    }

    fn rewritten(&self) -> Result<Written, Refused> {
        let (print, will) = (self.text("print")?, self.body()?);
        self.changed(|was| match docs::print_of_text(was) == print {
            true => Ok(will.to_owned()),
            false => Err(Refused::Changed),
        })
    }

    fn appended(&self) -> Result<Written, Refused> {
        let more = self.body()?;
        self.changed(|was| Ok(docs::appended(was, more)))
    }

    fn sheet(&self, now: &Session, id: DocId) -> Result<Sheet, Refused> {
        let root = now.paths.docs();
        let kept = now
            .state
            .papers()
            .find(|kept| kept.id == id)
            .filter(|kept| doc_writable(&now.state, self.record, kept))
            .ok_or(Refused::Denied)?;
        let outside = agents::owns(&root, &now.state, kept) || linked_to(&now.paths, id);
        if outside || kept.compacted.is_some() {
            return Err(Refused::Unfit);
        }
        writable(&now.state, &kept.file).map_err(refused)?;
        let was = docs::read(&root, &kept.file).map_err(|_| Refused::Failed)?;
        if agents::claimed(&was) {
            return Err(Refused::Unfit);
        }
        Ok(Sheet {
            file: kept.file.clone(),
            class: policy::class_held(&root, &now.state, kept),
            was,
        })
    }

    fn changed(
        &self,
        make: impl FnOnce(&str) -> Result<String, Refused>,
    ) -> Result<Written, Refused> {
        let id: DocId = self.text("id")?.parse().map_err(|_| Refused::Invalid)?;
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        let Sheet { file, class, was } = self.sheet(&now, id)?;
        let will = docs::settled(&make(&was)?);
        if will.len() as u64 > BODY_AT_MOST {
            return Err(Refused::TooBig);
        }
        let declared = kinds::declared(class);
        if declared.is_some_and(|one| one.write.rewrite == Rewrite::No) {
            return Err(Refused::Unfit);
        }
        if agents::claimed(&will) || !class_kept(&was, &will, declared.is_some()) {
            return Err(Refused::Unfit);
        }
        let most = declared.and_then(|one| Some(one.entries.as_ref()?.at_most));
        if most.is_some_and(|most| longer(&was, &will, most)) {
            return Err(Refused::Invalid);
        }
        if (self.stopped)() {
            return Err(Refused::Cancelled);
        }
        let persons = self.persons(class);
        let whole = self.put(&mut now, alone, persons, &file, &was, will)?;
        Ok(written(id, &file, &was, &whole, !persons))
    }

    fn put(
        &self,
        now: &mut Session,
        alone: docs::Alone,
        persons: bool,
        file: &str,
        was: &str,
        will: String,
    ) -> Result<String, Refused> {
        let print = docs::print_of_text(was);
        if persons {
            let held = Some(print);
            crate::answers::papers::written_open(now, alone, file.to_owned(), will, None, held)
                .map_err(refused)?;
            return docs::read(&now.paths.docs(), file).map_err(|_| Refused::Failed);
        }
        now.as_plugin(&self.record.id, |now| {
            let made = docs::rewrite(&alone, &now.writer(), file, &will, &print)
                .map_err(|_| Refused::Failed)?;
            let docs::Rewrite::Made { whole, .. } = made else {
                return Err(Refused::Changed);
            };
            now.corpus.forget(file);
            let title = docs::titled(&whole);
            let book = book_of(now, file, &title);
            now.retell(file, &whole, None);
            named_anew(now, &alone, book, file, &title);
            Ok(whole)
        })
    }

    fn unflagged(&self) -> Result<Written, Refused> {
        let id: DocId = self.text("id")?.parse().map_err(|_| Refused::Invalid)?;
        let idea = tisty_core::event::Idea {
            heading: self.text("heading")?.to_owned(),
            text: self.text("text")?.to_owned(),
        };
        let mut now = crate::held(self.session);
        let kept = now
            .state
            .papers()
            .find(|kept| kept.id == id)
            .filter(|kept| doc_writable(&now.state, self.record, kept))
            .ok_or(Refused::Denied)?;
        writable(&now.state, &kept.file).map_err(refused)?;
        if !kept.ideas_flagged.iter().any(|one| one.idea == idea) {
            return Err(Refused::Missing);
        }
        let root = now.paths.docs();
        let class = policy::class_held(&root, &now.state, kept);
        let file = kept.file.clone();
        let whole = docs::read(&root, &file).map_err(|_| Refused::Failed)?;
        if (self.stopped)() {
            return Err(Refused::Cancelled);
        }
        let persons = self.persons(class);
        let lift = |now: &mut Session| crate::answers::brainstorming::unflagging(now, &file, idea);
        match persons {
            true => lift(&mut now),
            false => now.as_plugin(&self.record.id, lift),
        }
        .map_err(refused)?;
        Ok(written(id, &file, &whole, &whole, !persons))
    }

    fn added(&self) -> Result<Written, Refused> {
        let declared = kinds::declared(self.text("type")?).ok_or(Refused::Invalid)?;
        let class = declared.kind.as_str();
        let dated = match declared.write.mode {
            Mode::AppendDated => true,
            Mode::AppendEntries => false,
            Mode::Free | Mode::None => return Err(Refused::Unfit),
        };
        let words = match self.body() {
            Err(Refused::TooBig) => return Err(Refused::Invalid),
            words => words?,
        };
        let note = match &self.args["note"] {
            Value::Null => false,
            Value::Bool(asked) if dated || !asked => *asked,
            _ => return Err(Refused::Invalid),
        };
        let most = match &declared.entries {
            Some(entries) => Some(entries.at_most),
            None => note.then_some(brainstorm::IDEA_AT_MOST),
        };
        if most.is_some_and(|most| too_long(words, most)) {
            return Err(Refused::Invalid);
        }
        let title = match text_arg(self.args, "title")? {
            Some(title)
                if title.trim().is_empty()
                    || title.chars().count() > TITLE_AT_MOST
                    || title.chars().any(char::is_control) =>
            {
                return Err(Refused::Invalid);
            }
            Some(title) => title.trim(),
            None if !dated => return Err(Refused::Invalid),
            None => "",
        };
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        if !class_reached(&now.state, self.record, class) {
            return Err(Refused::Denied);
        }
        if (self.stopped)() {
            return Err(Refused::Cancelled);
        }
        let root = now.paths.docs();
        let (at, roll) = (jiff::ZonedDateTime::now().datetime(), brainstorm::roll());
        let make = |now: &mut Session| match dated {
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
                    None => String::new(),
                };
                let made =
                    crate::answers::brainstorming::jotting(now, alone, words, title, at, roll)
                        .map_err(refused)?;
                Ok((made.file, was))
            }
        };
        let (file, was) = match declared.write.persons {
            true => make(&mut now),
            false => now.as_plugin(&self.record.id, make),
        }?;
        let id = id_of(&now.state, &file)?;
        let whole = docs::read(&root, &file).map_err(|_| Refused::Failed)?;
        Ok(written(id, &file, &was, &whole, !self.persons(class)))
    }

    fn created(&self) -> Result<Written, Refused> {
        let seed = self.body()?;
        if agents::claimed(seed) || !own_kinds(seed, &self.record.id) {
            return Err(Refused::Unfit);
        }
        let folder: Option<FolderId> = text_arg(self.args, "folder")?
            .map(|at| at.parse().map_err(|_| Refused::Invalid))
            .transpose()?;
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
            return Err(Refused::Denied);
        }
        if let Some(at) = folder {
            crate::folder_open(&now.state, at, true).map_err(refused)?;
        }
        crate::answers::placing::may_make(&now, folder, None, Making::Doc)
            .map_err(|_| Refused::Unfit)?;
        if (self.stopped)() {
            return Err(Refused::Cancelled);
        }
        let made = now
            .as_plugin(&self.record.id, |now| made_with(now, folder, None, seed))
            .map_err(refused)?;
        let id = id_of(&now.state, &made.id)?;
        Ok(written(id, &made.id, "", &docs::settled(seed), true))
    }

    fn persons(&self, class: &str) -> bool {
        self.record.is_official()
            && may_show(self.record, class)
            && kinds::declared(class).is_some_and(|one| one.write.persons)
    }
}

struct Sheet {
    file: String,
    class: &'static str,
    was: String,
}

fn written(id: DocId, file: &str, was: &str, whole: &str, told: bool) -> Written {
    Written {
        said: json!({ "id": id.to_string(), "print": docs::print_of_text(whole) }),
        doc: id.to_string(),
        task: None,
        stirred: vec![Stirred::of(file, was, whole)],
        told,
    }
}

fn id_of(state: &State, file: &str) -> Result<DocId, Refused> {
    let mut docs = state.docs.values();
    docs.find(|one| one.file == file)
        .map(|one| one.id)
        .ok_or(Refused::Failed)
}

fn kept_inside(now: &Session, file: &str) -> Result<(), Refused> {
    match linked_to(&now.paths, id_of(&now.state, file)?) {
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
    let of_class = |kept: &&Kept| kept.page_of.is_none() && class_of(state, kept) == class;
    let mut there = state.papers().filter(of_class).peekable();
    if there.peek().is_some() {
        return there.all(|kept| doc_judged(state, record, kept, PERMISSION, false));
    }
    let seen = match policy::of(state, class).plugins {
        Plugins::Visible => Seen::Visible,
        Plugins::Own => Seen::Own,
        Plugins::Hidden => Seen::Hidden,
    };
    let kind = Kind {
        diary: class == policy::DIARY,
        seen,
    };
    let target = Target::Doc {
        folders: &[],
        root: None,
        held_back: false,
        kind,
    };
    reaches(record, PERMISSION, target)
}

fn refused(why: Refusal) -> Refused {
    match why.code {
        "documentLocked" | "documentAway" | "folderAwayHolds" => Refused::Locked,
        "diaryBehind" => Refused::Behind,
        "documentMoved" => Refused::Changed,
        "documentTooLong" => Refused::TooBig,
        "documentBeingWritten" | "documentHeldOpen" => Refused::Busy,
        "untitled" | "ideaTooLong" => Refused::Invalid,
        "noSuchDoc" | "inTrash" | "noSuchFolder" => Refused::Denied,
        _ => Refused::Failed,
    }
}

#[cfg(test)]
#[path = "plugin_docs_test.rs"]
mod tests;
