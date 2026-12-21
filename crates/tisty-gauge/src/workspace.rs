//! A whole workspace as a person has it after months: tasks, linked documents, a diary, ideas and assistants' files.
//! What the window and the MCP server are timed on, the same words from the same seed on the same day.

use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use tisty_core::event::{DocAdd, Said};
use tisty_core::history::Writer;
use tisty_core::model::DocId;
use tisty_core::{Config, Op, Paths, State, Store, brainstorm, diary, docs, signing};

use crate::sow::{Sowing, Sown, sow};
use crate::words::{self, Rng};

/// With the weekly series that `sow` adds, 500 tasks in all: 306 open and 194 closed.
const OPEN: usize = 300;
const CLOSED: usize = 128;
pub const DOCUMENTS: usize = 300;
pub const DIARY_DAYS: usize = 60;
pub const IDEAS: usize = 40;
const LINKS: usize = 5;
const SEED: u64 = 0x7157_6A06_E202_6001;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub today: String,
    pub seed: u64,
    pub open: usize,
    pub closed: usize,
    pub documents: usize,
    pub diary_days: usize,
    pub ideas: usize,
    pub assistant_files: usize,
    pub links: usize,
    pub big_doc: String,
    pub small_doc: String,
    pub diary: String,
    pub ideas_sheet: String,
}

fn sowing() -> Sowing {
    Sowing {
        open: OPEN,
        closed: CLOSED,
        docs: DOCUMENTS,
        big_doc_bytes: 200 * 1024,
        links: LINKS,
        seed: SEED,
    }
}

/// `root` gets `data` and `config`, which go under `.tisty`, and `home`, which goes over the person's own folder.
pub fn made(root: &Path, today: Date) -> tisty_core::Result<Workspace> {
    let sown = sow(root, &sowing(), today)?;
    let mut rng = Rng::new(SEED ^ 0xD1A2);
    let mut desk = Desk::of(&sown)?;
    let diary = desk.diary(&mut rng, today)?;
    let ideas_sheet = desk.ideas(&mut rng, today)?;
    settled(&sown.paths)?;
    let assistant_files = assistants(&root.join("home"), &mut rng)?;
    let state = State::replay(&tisty_core::store::read_all(sown.paths.store())?);
    let open = state
        .tasks
        .values()
        .filter(|one| one.status == tisty_core::model::Status::Open)
        .count();
    Ok(Workspace {
        today: today.to_string(),
        seed: SEED,
        open,
        closed: state.tasks.len() - open,
        documents: DOCUMENTS,
        diary_days: DIARY_DAYS,
        ideas: IDEAS,
        assistant_files,
        links: linked(&sown.paths, &state)?,
        big_doc: sown.big_doc,
        small_doc: sown.small_doc,
        diary,
        ideas_sheet,
    })
}

// The guide is refused and the look is chosen, so no welcome, notice or theme of the computer's stands between runs.
fn settled(paths: &Paths) -> tisty_core::Result<()> {
    let mut config = Config::load_or_init(paths)?;
    config.sown = Some(false);
    config.theme = Some(tisty_core::config::Theme::Light);
    config.save(paths)
}

fn linked(paths: &Paths, state: &State) -> tisty_core::Result<usize> {
    let root = paths.docs();
    state.docs.values().try_fold(0, |sum, one| {
        Ok(sum + docs::read(&root, &one.file)?.matches("](tisty:").count())
    })
}

struct Desk<'a> {
    paths: &'a Paths,
    store: Store,
    made: u64,
}

impl<'a> Desk<'a> {
    fn of(sown: &'a Sown) -> tisty_core::Result<Self> {
        let key = signing::mine(&sown.paths, &sown.machine);
        let store = Store::open(sown.paths.store(), sown.machine.clone())?.signing_with(key);
        Ok(Self {
            paths: &sown.paths,
            store,
            made: 0,
        })
    }

    fn filed(
        &mut self,
        rng: &mut Rng,
        body: &str,
        page_of: Option<DocId>,
    ) -> tisty_core::Result<(DocId, String)> {
        let data = self.paths.data().to_path_buf();
        let by = Writer::now(&data, None);
        let kept = docs::create_by(&self.paths.docs(), &by, self.store.device(), body)?;
        self.made += 1;
        let id = rng.ulid(1_790_000_000_000 + self.made);
        self.store.append_batch(vec![Op::DocAdd {
            id,
            d: DocAdd {
                file: kept.id.clone(),
                order: format!("b{:05}", self.made),
                said: Some(Said::of(body)),
                page_of,
                ..DocAdd::default()
            },
        }])?;
        Ok((id, kept.id))
    }

    /// One book a year and one page a month, newest day first, as the window writes them; agents are let in.
    fn diary(&mut self, rng: &mut Rng, today: Date) -> tisty_core::Result<String> {
        let words = &**diary::SPANISH;
        let mut months: Vec<(i16, i8, Vec<Date>)> = Vec::new();
        for back in (0..DIARY_DAYS as i64).rev() {
            let day = today.saturating_sub(back.days());
            match months.last_mut() {
                Some((year, month, days)) if (*year, *month) == (day.year(), day.month()) => {
                    days.push(day)
                }
                _ => months.push((day.year(), day.month(), vec![day])),
            }
        }
        let mut book: Option<(i16, DocId, String)> = None;
        for (year, month, days) in months {
            let (_, up, file) = match book.take() {
                Some(one) if one.0 == year => one,
                _ => {
                    let (id, file) = self.filed(rng, &diary::book(year, words), None)?;
                    (year, id, file)
                }
            };
            let page = days.iter().fold(diary::page(month, words), |was, day| {
                diary::written_on(&was, *day, words, &a_day(rng))
            });
            let (_, page) = self.filed(rng, &page, Some(up))?;
            let data = self.paths.data().to_path_buf();
            let by = Writer::now(&data, None);
            docs::name_at_end(&self.paths.docs(), &by, &file, &[page.as_str()])?;
            book = Some((year, up, file));
        }
        self.store
            .append_batch(vec![Op::DiaryAgents { open: true }])?;
        Ok(book.map(|(_, _, file)| file).unwrap_or_default())
    }

    fn ideas(&mut self, rng: &mut Rng, today: Date) -> tisty_core::Result<String> {
        let mut sheet = brainstorm::opening(brainstorm_title());
        for back in (0..IDEAS as i64).rev() {
            let at = today.saturating_sub(back.days()).at(9, 30, 0, 0);
            let idea: String = words::sentence(rng)
                .chars()
                .take(brainstorm::IDEA_AT_MOST)
                .collect();
            let roll = rng.range(0, 1_000) as u32;
            let jotted = brainstorm::jotted_all(&sheet, &[], &[idea], at, || roll);
            sheet = format!("{}\n\n{jotted}\n", sheet.trim_end());
        }
        self.filed(rng, &sheet, None).map(|(_, file)| file)
    }
}

const fn brainstorm_title() -> &'static str {
    "Ideas"
}

fn a_day(rng: &mut Rng) -> String {
    let bytes = rng.range(200, 900);
    let mut said = words::prose(rng, bytes);
    said.push_str("\n\n");
    for _ in 0..rng.range(1, 4) {
        said.push_str(&format!("- {}\n", words::sentence(rng)));
    }
    said
}

const SKILLS: usize = 12;
const RULES: usize = 6;

// Claude Code, Codex, Gemini and Copilot as they leave their files in the person's folder.
fn assistants(home: &Path, rng: &mut Rng) -> tisty_core::Result<usize> {
    let mut files: Vec<(String, String)> = vec![
        (".claude/CLAUDE.md".into(), rules(rng, "Cómo trabajo")),
        (
            ".claude/projects/demo/memory/MEMORY.md".into(),
            rules(rng, "Memoria"),
        ),
        (".codex/AGENTS.md".into(), rules(rng, "Reglas para Codex")),
        (".gemini/GEMINI.md".into(), rules(rng, "Reglas para Gemini")),
        (
            ".copilot/copilot-instructions.md".into(),
            rules(rng, "Reglas para Copilot"),
        ),
    ];
    for n in 1..=RULES {
        files.push((
            format!(".claude/rules/regla-{n}.md"),
            rules(rng, &format!("Regla {n}")),
        ));
    }
    for n in 1..=SKILLS {
        let who = if n % 3 == 0 { ".codex" } else { ".claude" };
        let said = words::sentence(rng);
        files.push((
            format!("{who}/skills/tarea-{n}/SKILL.md"),
            format!(
                "---\nname: tarea-{n}\ndescription: {said}\n---\n{}",
                rules(rng, &format!("Tarea {n}"))
            ),
        ));
    }
    for (name, body) in &files {
        let at = home.join(name);
        if let Some(up) = at.parent() {
            std::fs::create_dir_all(up)?;
        }
        std::fs::write(at, body)?;
    }
    Ok(files.len())
}

fn rules(rng: &mut Rng, title: &str) -> String {
    let mut said = format!("# {title}\n\n{}\n\n## Siempre\n\n", words::prose(rng, 400));
    for _ in 0..rng.range(4, 9) {
        said.push_str(&format!("- {}\n", words::sentence(rng)));
    }
    said
}

#[cfg(test)]
#[path = "workspace_test.rs"]
mod tests;
