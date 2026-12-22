use serde_json::json;
use tisty_core::api::documents::docs::{self, BODY_AT_MOST};
use tisty_core::api::documents::kinds::{self, Mode};
use tisty_core::api::links::brainstorm;
use tisty_core::event::Idea;
use tisty_core::model::ListId;
use tisty_plugin::bridge::holds;

use super::{Asked, Refused, Sheet, Written, class_reached, kept_inside, refused};
use crate::answers::laying::held_alone;
use crate::answers::tasks::Carried;
use crate::plugin_bridge::{class_kept, text_arg};
use crate::plugin_tasks::{self, list_at, reached};
use crate::viewing::Stirred;
use crate::{Session, View};

enum Place {
    Task(Option<ListId>),
    Doc(Sheet),
    Today,
}

struct Landed {
    id: String,
    title: Option<String>,
    stirred: Option<Stirred>,
}

impl Asked<'_> {
    pub(super) fn moved(&self) -> Result<Written, Refused> {
        let (entry, print) = (self.text("entry")?, self.text("print")?);
        let words = text_arg(self.args, "text")?;
        let (mut now, alone) = held_alone(self.session).map_err(refused)?;
        let sheet = self.sheet(&now, self.text("id")?)?;
        let by_entries =
            kinds::declared(sheet.class).is_some_and(|one| one.write.mode == Mode::AppendEntries);
        if !by_entries {
            return Err(Refused::Unfit);
        }
        if docs::print_of_text(&sheet.was) != print {
            return Err(Refused::Changed);
        }
        let idea = named(&sheet.was, entry, words)?;
        if idea.text.trim().is_empty() {
            return Err(Refused::Invalid);
        }
        let left = brainstorm::without(&sheet.was, &idea).ok_or(Refused::Failed)?;
        let persons = self.persons(sheet.class);
        let place = self.place(&now, &sheet, &idea, persons)?;
        if (self.stopped)() {
            return Err(Refused::Cancelled);
        }

        let landed = match (&place, persons) {
            (Place::Today, _) | (_, true) => self.land(&mut now, &alone, place, &idea, persons),
            (_, false) => now.as_plugin(&self.record.id, |now| {
                self.land(now, &alone, place, &idea, persons)
            }),
        }?;
        let whole = self.put(
            &mut now,
            alone,
            persons,
            &sheet.file,
            &sheet.was,
            docs::settled(&left),
        )?;
        let gone = Stirred::of(&sheet.file, &sheet.was, &whole);
        let (said, task, doc) = match landed.title {
            Some(title) => (
                json!({ "id": landed.id, "title": title }),
                Some(landed.id),
                sheet.file,
            ),
            None => (json!({ "id": landed.id }), None, landed.id),
        };
        Ok(Written {
            said,
            task,
            doc,
            stirred: landed.stirred.into_iter().chain([gone]).collect(),
            told: !persons,
        })
    }

    fn place(
        &self,
        now: &Session,
        from: &Sheet,
        idea: &Idea,
        persons: bool,
    ) -> Result<Place, Refused> {
        let to = text_arg(self.args, "to")?;
        match self.text("kind")? {
            "task" => {
                if !holds(self.record, plugin_tasks::PERMISSION) {
                    return Err(Refused::Denied);
                }
                if !persons && now.seated_agent().is_none() {
                    return Err(Refused::Closed);
                }
                let list = to
                    .map(|to| list_at(&now.state, self.record, to))
                    .transpose()?;
                match list.is_some() || reached(self.record, None) {
                    true => Ok(Place::Task(list)),
                    false => Err(Refused::Invalid),
                }
            }
            "doc" => {
                let there = self.sheet(now, to.ok_or(Refused::Invalid)?)?;
                let will =
                    docs::appended(&there.was, &brainstorm::filed(&idea.text, &idea.heading));
                if will.len() as u64 > BODY_AT_MOST {
                    return Err(Refused::Unfit);
                }
                let kept = persons || class_kept(&there.was, &will, false);
                match there.file == from.file || kinds::declared(there.class).is_some() || !kept {
                    true => Err(Refused::Unfit),
                    false => Ok(Place::Doc(there)),
                }
            }
            "entry" => {
                let kind = kinds::declared(to.ok_or(Refused::Invalid)?).ok_or(Refused::Invalid)?;
                if kind.write.mode != Mode::AppendDated {
                    return Err(Refused::Unfit);
                }
                match class_reached(&now.state, self.record, kind.kind.as_str()) {
                    true => Ok(Place::Today),
                    false => Err(Refused::Denied),
                }
            }
            _ => Err(Refused::Invalid),
        }
    }

    fn land(
        &self,
        now: &mut Session,
        alone: &docs::Alone,
        place: Place,
        idea: &Idea,
        persons: bool,
    ) -> Result<Landed, Refused> {
        let root = now.paths.docs();
        let (file, was) = match place {
            Place::Task(list) => return self.as_task(now, list, idea, persons),
            Place::Doc(there) => {
                crate::answers::brainstorming::filing_on(
                    now,
                    alone,
                    &there.file,
                    &idea.text,
                    &idea.heading,
                )
                .map_err(refused)?;
                (there.file, there.was)
            }
            Place::Today => {
                let today = jiff::ZonedDateTime::now().date();
                let page = crate::answers::diary::opening(now, alone, today)
                    .map_err(refused)?
                    .page;
                kept_inside(now, &page)?;
                let was = docs::read(&root, &page).unwrap_or_default();
                crate::answers::diary::filing_on(now, alone, &idea.text, &idea.heading, today)
                    .map_err(refused)?;
                (page, was)
            }
        };
        let whole = docs::read(&root, &file).map_err(|_| Refused::Failed)?;
        Ok(Landed {
            stirred: Some(Stirred::of(&file, &was, &whole)),
            id: file,
            title: None,
        })
    }

    fn as_task(
        &self,
        now: &mut Session,
        list: Option<ListId>,
        idea: &Idea,
        persons: bool,
    ) -> Result<Landed, Refused> {
        let spoken = tisty_core::model::spoken(now.locale.as_deref());
        let read = persons && reached(self.record, None);
        let view = View {
            list: list.map(|one| one.to_string()),
            ..View::default()
        };
        let carried = Carried {
            verbatim: Some(!read),
            ..Carried::default()
        };
        let made = crate::answers::tasks::filed(
            now,
            &idea.text,
            &spoken,
            Some(view),
            None,
            None,
            Some(carried),
        )
        .map_err(refused)?;
        Ok(Landed {
            id: made.id.to_string(),
            title: Some(made.title),
            stirred: None,
        })
    }
}

fn named(body: &str, entry: &str, words: Option<&str>) -> Result<Idea, Refused> {
    let mut there: Vec<Idea> = brainstorm::ideas_on(body)
        .into_iter()
        .filter(|one| one.heading == entry)
        .collect();
    let idea = there.first().cloned().ok_or(Refused::Invalid)?;
    if there.iter().all(|one| *one == idea) {
        return Ok(idea);
    }
    there.retain(|one| Some(one.text.as_str()) == words);
    there.into_iter().next().ok_or(Refused::Unfit)
}
