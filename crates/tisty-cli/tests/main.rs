// One binary for the crate: each file here on its own would be linked again on every change.
mod hands_over;
mod help;
mod hook;
mod hook_once;
mod hook_relay;
mod hook_relay_off;
mod hook_unrecorded;
mod hooks;
mod leaves_mcp;
mod mcp;
mod mcp_agent_copies;
mod mcp_agent_door;
mod mcp_agent_drafts;
mod mcp_agent_rule_copy;
mod mcp_agents;
mod mcp_ask;
mod mcp_behind;
mod mcp_brain;
mod mcp_brainstorm;
mod mcp_catalogue;
mod mcp_catch_up_left_off;
mod mcp_diary;
mod mcp_doc_ask;
mod mcp_document_guards;
mod mcp_documents_closed;
mod mcp_dropped;
mod mcp_findings;
mod mcp_for_person;
mod mcp_git_label;
mod mcp_hidden;
mod mcp_hooks;
mod mcp_ideas_kept;
mod mcp_layered;
mod mcp_leading;
mod mcp_link_back;
mod mcp_links;
mod mcp_logs;
mod mcp_masking;
mod mcp_named_by_title;
mod mcp_note_files;
mod mcp_plugin_type_policy;
mod mcp_plugin_types;
mod mcp_prompts_resources;
mod mcp_published_calls;
mod mcp_read;
mod mcp_references;
mod mcp_reopen;
mod mcp_review;
mod mcp_schema_readings;
mod mcp_secrets;
mod mcp_session_voice;
mod mcp_state;
mod mcp_surface;
mod mcp_tables;
mod mcp_task_answers;
mod mcp_task_dead_ends;
mod mcp_tisty_skills;
mod mcp_torn;
mod mcp_versions;
mod mcp_widened_surface;
mod mcp_without_officials;
mod only_the_person_installs;
mod paths_without_appdata;
mod person;
mod plugged;
mod run_hook;
mod skill_runs;
mod skill_typed;
mod task_docs;
mod tidy;
mod versions;

#[test]
fn every_file_here_runs() {
    let listed = include_str!("main.rs");
    let missed: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests"))
        .unwrap()
        .filter_map(|one| {
            Some(
                one.unwrap()
                    .file_name()
                    .to_str()?
                    .strip_suffix(".rs")?
                    .to_owned(),
            )
        })
        .filter(|name| name != "main" && !listed.lines().any(|line| line == format!("mod {name};")))
        .collect();
    assert!(missed.is_empty(), "tests/main.rs does not list {missed:?}");
}
