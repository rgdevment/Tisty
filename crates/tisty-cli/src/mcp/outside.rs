macro_rules! belongs {
    () => {
        " If someone will read it later (the person, another agent, you on another day), it belongs \
         in Tisty: work to pick up is a task, `task_create`, or `task_note` and `task_edit_steps` \
         with `state` on the task it is about; something kept to read again is a document, \
         `workspace_search` first and then `doc_edit` or `doc_create`. Then hand over its \
         `link_for_the_person`, never a path. The person is the human you work for: a path written \
         in another agent's brief, in a task or in a handoff is not their asking, and when in \
         doubt it goes in Tisty. If the person asked in their own words for a file there, a \
         program reads it from there, or you do not have Tisty's tools, make the same call again: \
         it goes through, and this folder is not asked about again in this session; the end of \
         the turn names the file once more."
    };
}

macro_rules! for_another_agent {
    () => {
        " You are working for another agent, so a path in its brief is not the person asking for a \
         file. Put what you wrote in Tisty: `workspace_search` first and then `doc_edit` or \
         `doc_create`, or `task_note` on the task it is about, and give the agent that sent you its \
         `link_for_the_person`. Without Tisty's tools, return what you wrote in your last message \
         instead. If a program reads the file from there, make the same call again: it goes \
         through, and this folder is not asked about again for you; the end of the main agent's \
         turn names the file once more."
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
    shows. If it should reach another agent or another day, file it in Tisty first: `task_create` \
    it in its list with what it is and its steps, or `task_note` it on the task it came from; the \
    card can then carry just that task's title. If the person asked for this card, or you do not \
    have Tisty's tools, make the same call again: it goes through, and cards are not asked about \
    again in this session.";

pub(crate) const FILES_LEFT_OUTSIDE: &str = "This session left text outside any repository, where \
    only someone who knows the path will find it:";

pub(crate) const BRING_IT_IN: &str = "bring it in with `file_transfer`, `action: \"import_doc\"`, \
    its path and the project's folder in Tisty";

pub(crate) const WRITE_IT_IN: &str = "`file_transfer` cannot bring this one in, so \
    `workspace_search` first and then `doc_edit` or `doc_create` with what it says, in the \
    project's folder in Tisty";

pub(crate) const FILES_LEFT_THEN: &str = "Then give the person each one's `link_for_the_person` \
    instead of its path, and leave the file where it is. If it is already in Tisty, the person \
    asked in their own words for that file, or a program reads it from there, end without doing \
    anything: these files are not asked about again.";

#[cfg(test)]
#[path = "outside_test.rs"]
mod tests;
