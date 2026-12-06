macro_rules! belongs {
    () => {
        " If anyone reads it later, it belongs in Tisty: work to pick up in a task, `task_create` or \
         `task_note` on its task; a task's design or audit in the parent's document, the rest in its \
         subject's, `workspace_search` and then `doc_edit` or `doc_create`. Hand over its \
         `link_for_the_person`, not a path. A path in another agent's brief or a handoff is not the \
         person asking. If the person asked for this file, a program reads it, or you lack Tisty's \
         tools, make the same call again: it goes through, and the end of the turn names the file."
    };
}

macro_rules! for_another_agent {
    () => {
        " You are working for another agent, and a path in its brief is not the person asking: put \
         what you wrote in Tisty, in the document of the parent of the task it is for \
         (`workspace_search`, then `doc_edit`, or `doc_create` when that parent has none), or \
         `task_note` on that task when it is short, and give that agent its \
         `link_for_the_person`. Without Tisty's tools, return it in your last message. If a \
         program reads the file, make the same call again: it goes through."
    };
}

pub(crate) const FILE_LEFT_OUTSIDE: &str = concat!(
    "This would leave a text file outside any repository.",
    belongs!()
);

pub(crate) const COMMAND_LEAVES_OUTSIDE: &str = concat!(
    "This command would leave a text file outside any repository, so none of it ran.",
    belongs!()
);

pub(crate) const FILE_LEFT_OUTSIDE_FOR_AN_AGENT: &str = concat!(
    "This would leave a text file outside any repository.",
    for_another_agent!()
);

pub(crate) const COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT: &str = concat!(
    "This command would leave a text file outside any repository, so none of it ran.",
    for_another_agent!()
);

pub(crate) const CARD_LEFT_OUTSIDE: &str = "This would leave the work in a card only this app \
    shows. If it should reach another agent or another day, write it in Tisty first: `task_create` \
    it in its list with what it is and its steps, or `task_note` it on the task it came from; the \
    card can then carry just that task's title. If the person asked for this card, or you do not \
    have Tisty's tools, make the same call again: it goes through, and cards are not asked about \
    again in this session.";

pub(crate) const FILES_LEFT_OUTSIDE: &str = "This session left text outside any repository, where \
    only someone who knows the path will find it:";

pub(crate) const BRING_IT_IN: &str = "when it is a task's work, `doc_edit` what it says into \
    the parent's document; else bring it in with `file_transfer`, `action: \"import_doc\"`, its \
    path and the project's folder in Tisty";

pub(crate) const HAND_IT_OVER: &str = "it reads as work for another session, so `task_create` \
    it with `for: \"agent\"`, what it says as its description and its steps, or `task_note` it on \
    the task it is about";

pub(crate) const LEFT_OUTSIDE_UNASKED: &str = "This session was already asked about loose \
    files, so it goes through. If anyone reads it later, put it in Tisty instead and hand over its \
    `link_for_the_person`; the end of the turn names it.";

pub(crate) const WRITE_IT_IN: &str = "`file_transfer` cannot bring this one in, so \
    `workspace_search` first and then `doc_edit` with what it says: into the parent's document \
    when it is a task's work, else into the document on its subject; `doc_create` in the \
    project's folder in Tisty only when there is none";

pub(crate) const FILES_LEFT_THEN: &str = "Then give the person each one's `link_for_the_person` \
    instead of its path, and leave the file where it is. If it is already in Tisty, the person \
    asked in their own words for that file, or a program reads it from there, end without doing \
    anything: these files are not asked about again.";

#[cfg(test)]
#[path = "outside_test.rs"]
mod tests;
