use super::*;

fn paths(command: &str) -> Vec<String> {
    written(command).into_iter().map(|one| one.path).collect()
}

fn moved(command: &str) -> Vec<bool> {
    written(command).into_iter().map(|one| one.moved).collect()
}

#[test]
fn a_shell_redirect_names_the_file_it_writes() {
    for (command, expected) in [
        ("echo x > a.md", vec!["a.md"]),
        ("printf x >> a.md", vec!["a.md"]),
        ("echo x>a.md", vec!["a.md"]),
        ("echo x 1>a.md", vec!["a.md"]),
        ("echo x >|a.md", vec!["a.md"]),
        ("echo x > \"a b.md\"", vec!["a b.md"]),
        ("echo x > 'a b.md'", vec!["a b.md"]),
        ("echo x &> a.md", vec!["a.md"]),
        ("echo x > ~/a.md", vec!["~/a.md"]),
        ("echo x > $HOME/a.md", vec!["$HOME/a.md"]),
    ] {
        assert_eq!(paths(command), expected, "{command}");
    }
}

#[test]
fn a_redirect_is_found_after_any_separator_or_inside_a_group() {
    for command in [
        "ls && echo x > a.md",
        "ls ; echo x > a.md",
        "ls\necho x > a.md",
        "ls || echo x > a.md",
        "ls | cat > a.md",
        "(echo x > a.md)",
        "( echo x > a.md )",
        "{ echo x > a.md; }",
        "echo x \\\n  > a.md",
        "echo x > \\\na.md",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command:?}");
    }
}

#[test]
fn a_here_document_is_never_read_for_what_it_holds() {
    for command in [
        "cat > a.md <<'EOF'\nsee > b.md\nEOF",
        "cat > a.md <<EOF\nsee > b.md\nEOF\n",
        "cat <<EOF > a.md\nsee > b.md\nEOF",
        "cat <<'EOF' > a.md\nsee > b.md\nEOF",
        "cat <<-EOF > a.md\n\tsee > b.md\n\tEOF",
        "cat <<\"END_1\" > a.md\nsee > b.md\nEND_1",
        "cat <<\\EOF > a.md\nsee > b.md\nEOF",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command:?}");
    }
}

#[test]
fn what_follows_a_here_document_is_read_again() {
    assert_eq!(
        paths("cat > a.md <<EOF\nx > b.md\nEOF\necho y > c.md"),
        ["a.md", "c.md"]
    );
}

#[test]
fn tee_names_every_file_that_is_not_an_option() {
    for (command, expected) in [
        ("echo x | tee a.md", vec!["a.md"]),
        ("echo x | tee -a a.md", vec!["a.md"]),
        ("echo x | tee a.md b.md", vec!["a.md", "b.md"]),
        ("echo x | /usr/bin/tee a.md", vec!["a.md"]),
        ("echo x | Tee-Object a.md", vec!["a.md"]),
    ] {
        assert_eq!(paths(command), expected, "{command}");
    }
}

#[test]
fn powershell_cmdlets_name_the_file_they_write() {
    for (command, expected) in [
        ("Set-Content -Path a.md -Value 'x > y.md'", "a.md"),
        ("Set-Content a.md x", "a.md"),
        ("Set-Content a.md -Value x", "a.md"),
        ("Set-Content -Value x a.md", "a.md"),
        (
            "'x' | Out-File -FilePath \"C:\\A B\\a.md\"",
            "C:\\A B\\a.md",
        ),
        ("Add-Content -LiteralPath a.md x", "a.md"),
        ("Add-Content -PSPath a.md x", "a.md"),
        ("New-Item a.md", "a.md"),
        ("New-Item -Path a.md -ItemType File", "a.md"),
        ("sc a.md x", "a.md"),
        ("ac a.md x", "a.md"),
        ("ni a.md", "a.md"),
        ("set-content a.md x", "a.md"),
    ] {
        assert_eq!(paths(command), [expected], "{command}");
    }
}

#[test]
fn a_powershell_here_string_is_never_read_for_what_it_holds() {
    for command in [
        "@'\nx > b.md\n'@ | Set-Content a.md",
        "@\"\nx > b.md\n\"@ | Set-Content a.md",
        "@'\nx > b.md\n'@ | Out-File -FilePath a.md",
        "@'\nx > b.md\n'@ > a.md",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command:?}");
    }
}

#[test]
fn a_program_that_writes_for_itself_names_nothing() {
    for command in [
        "python x.py > a.md",
        "npm test > a.txt",
        "git log > a.md",
        "cargo run >> a.md",
        "echo x 2> a.md",
        "echo x 2>> a.md",
        "echo x >&2",
        "echo x 1>&2",
        "echo \"a > b.md\"",
        "echo 'a > b.md'",
        "grep x < a.md",
        "cat < a.md",
        "# echo > a.md",
        "ls # echo > a.md",
        "git commit -m \"echo > a.md\"",
        "ls a.md",
        "",
        "   \n  ",
    ] {
        assert!(
            paths(command).is_empty(),
            "{command:?}: {:?}",
            paths(command)
        );
    }
}

#[test]
fn what_is_left_open_never_panics() {
    for command in [
        "echo x > \"a.md",
        "echo 'x > a.md",
        "cat > a.md <<EOF\nnever closed > b.md",
        "@'\nnever closed > b.md",
        "echo $(echo > a.md",
        "echo ${x",
        ">",
        ">>",
        "<<",
        "<<-",
        "@'",
        "\\",
        "`",
        "echo x >",
        "&",
        "$",
    ] {
        let _ = written(command);
    }
}

#[test]
fn a_move_before_the_write_marks_it_and_one_after_does_not() {
    for (command, expected) in [
        ("cd /x && echo y > a.md", true),
        ("echo y > a.md && cd /x", false),
        ("pushd /x; echo y > a.md", true),
        ("Push-Location C:\\x; Set-Content a.md y", true),
        ("push-location /x; echo y > a.md", true),
        ("chdir /x\necho y > a.md", true),
        ("Set-Location C:\\x; 'y' | Out-File a.md", true),
        ("sl C:\\x; Set-Content a.md y", true),
        ("Set-Content a.md y; Set-Location C:\\x", false),
        ("ls && echo y > a.md", false),
        ("cd /x && ls && echo y > a.md", true),
    ] {
        assert_eq!(moved(command), [expected], "{command}");
    }
}

#[test]
fn only_the_writes_after_a_move_are_marked() {
    assert_eq!(
        moved("echo a > one.md && cd /x && echo b > two.md"),
        [false, true]
    );
}

#[test]
fn a_push_a_pull_request_opened_or_merged_publishes() {
    for command in [
        "git push",
        "git push origin main",
        "git push -u origin feat/x",
        "git push --force-with-lease",
        "gh pr create --title x --body y",
        "gh pr create",
        "gh pr merge 12 --squash",
        "gh pr merge",
        "/usr/bin/git push",
        "git.exe push",
    ] {
        assert!(publishes(command), "{command}");
    }
}

#[test]
fn options_before_the_subcommand_do_not_hide_a_push() {
    for command in [
        "git -C ../repo push",
        "git -C ../repo push origin main",
        "git -c user.name=x push",
        "git -c core.editor=true -C repo push",
        "git --git-dir x push",
        "git --work-tree y push",
        "git --no-pager push",
        "git --git-dir=x push",
        "gh -R owner/repo pr merge 3",
        "gh --repo owner/repo pr create",
        "gh -R owner/repo pr create --fill",
    ] {
        assert!(publishes(command), "{command}");
    }
}

#[test]
fn a_push_chained_with_other_commands_still_publishes() {
    for command in [
        "git add . && git commit -m x && git push",
        "git status; git push",
        "git push && echo done",
        "git push || echo failed",
        "git push\necho done",
        "echo start; gh pr create --fill; echo end",
        "cargo test && gh pr merge 4 --squash",
        "(git push)",
        "{ git push; }",
    ] {
        assert!(publishes(command), "{command}");
    }
}

#[test]
fn what_only_looks_at_a_repository_or_a_pull_request_does_not_publish() {
    for command in [
        "git status",
        "git pull",
        "git fetch",
        "git commit -m x",
        "git stash push",
        "git log --oneline",
        "git diff",
        "git branch push",
        "git remote add push url",
        "gh pr view",
        "gh pr view 12 --json state",
        "gh pr list",
        "gh pr checks",
        "gh pr status",
        "gh issue create",
        "gh -R owner/repo pr view 3",
        "ls",
        "",
    ] {
        assert!(!publishes(command), "{command}");
    }
}

#[test]
fn a_quoted_push_is_text_and_not_a_command() {
    for command in [
        "echo \"git push\"",
        "echo 'git push'",
        "echo \"gh pr merge 3\"",
        "printf 'run git push later'",
        "grep \"git push\" notes.md",
    ] {
        assert!(!publishes(command), "{command}");
    }
}

#[test]
fn a_push_written_inside_a_here_document_is_not_run() {
    for command in [
        "cat <<EOF\ngit push\nEOF",
        "cat <<'EOF' > notes.md\ngit push origin main\ngh pr merge 3\nEOF",
        "cat > run.sh <<EOF\ngit push\nEOF\nls",
        "cat <<EOF\ngh pr create\nEOF\necho done",
    ] {
        assert!(!publishes(command), "{command}");
    }
}

#[test]
fn a_push_after_a_here_document_is_still_run() {
    let command = "cat <<EOF > notes.md\nthe plan\nEOF\ngit push";
    assert!(publishes(command));
}

#[test]
fn a_push_written_into_a_here_string_is_not_run() {
    assert!(!publishes("cat <<< \"git push\""));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_command_that_changes_git_is_said_to_move_it() {
    for command in [
        "git commit -m x",
        "git push origin main",
        "git pull --rebase",
        "git checkout -b feat/x",
        "git switch main",
        "git merge main",
        "git rebase main",
        "git reset --hard HEAD~1",
        "git stash",
        "git cherry-pick abc",
        "git revert abc",
        "git am patch",
        "git restore a.txt",
        "git add .",
        "git -C sub commit -m x",
        "ls && git commit -m x",
        "cd x; git push",
        "gh pr merge 3",
        "gh pr checkout 3",
    ] {
        assert!(moves_git(command), "{command}");
    }
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_command_that_only_reads_or_is_not_git_does_not_move_it() {
    for command in [
        "git status",
        "git log --oneline",
        "git diff",
        "git fetch",
        "git branch",
        "git show HEAD",
        "ls -la",
        "cargo test",
        "echo git commit",
        "gh pr view 3",
        "gh pr list",
        "",
    ] {
        assert!(!moves_git(command), "{command}");
    }
}

#[cfg(tisty_flag = "relay")]
#[test]
fn leading_variable_assignments_do_not_hide_a_git_that_moves() {
    for command in [
        "FOO=1 git add a",
        "A=1 B_2=x git commit -m m",
        "ls && FOO=1 git push",
    ] {
        assert!(moves_git(command), "{command}");
    }
    for command in ["FOO=1 ls", "A=1 B_2=x git status", "FOO=1"] {
        assert!(!moves_git(command), "{command}");
    }
}

fn copies_of(command: &str) -> Vec<(String, Option<String>)> {
    written(command)
        .into_iter()
        .map(|one| (one.path, one.copied))
        .collect()
}

fn into(path: &str, name: &str) -> (String, Option<String>) {
    (path.to_string(), Some(name.to_string()))
}

#[test]
fn a_copy_or_a_move_names_where_it_lands_and_what_it_brings() {
    for (command, expected) in [
        ("cp a.md /out/", vec![into("/out/", "a.md")]),
        ("mv a.md /out/b.md", vec![into("/out/b.md", "a.md")]),
        ("cp -r src/a.md /out", vec![into("/out", "a.md")]),
        (
            "cp a.md b.md dir/",
            vec![into("dir/", "a.md"), into("dir/", "b.md")],
        ),
        ("cp -t dir a.md", vec![into("dir", "a.md")]),
        (
            "cp --target-directory=dir a.md b.md",
            vec![into("dir", "a.md"), into("dir", "b.md")],
        ),
        (
            "Copy-Item -Path a.md -Destination X",
            vec![into("X", "a.md")],
        ),
        (
            "Copy-Item -LiteralPath a.md -Dest X",
            vec![into("X", "a.md")],
        ),
        ("Copy-Item a.md X", vec![into("X", "a.md")]),
        ("cpi a.md X", vec![into("X", "a.md")]),
        ("Move-Item a.md X", vec![into("X", "a.md")]),
        ("mi a.md X", vec![into("X", "a.md")]),
        ("copy a.md b.md /Y", vec![into("b.md", "a.md")]),
        ("copy a.md C:\\out\\", vec![into("C:\\out", "a.md")]),
        (
            "move a.md C:\\out\\b.md",
            vec![into("C:\\out\\b.md", "a.md")],
        ),
        ("ls && cp a.md /out/", vec![into("/out/", "a.md")]),
    ] {
        assert_eq!(copies_of(command), expected, "{command}");
    }
}

#[test]
fn a_copy_with_one_word_or_none_writes_nothing() {
    for command in ["cp a.md", "cp", "mv", "cp -r", "Copy-Item", "copy /Y a.md"] {
        assert_eq!(copies_of(command), [], "{command}");
    }
}

#[test]
fn python_names_the_file_it_opens_to_write() {
    for (command, expected) in [
        ("python -c \"open('a.md','w').write('x')\"", "a.md"),
        ("python3 -c \"open('a.md', 'a').write('x')\"", "a.md"),
        ("python -c \"open('a.md','x').write('x')\"", "a.md"),
        ("python -c \"open('a.md','r+').write('x')\"", "a.md"),
        ("python -c \"open('a.md', mode='w').write('x')\"", "a.md"),
        ("python2 -c \"open(\\\"a.md\\\", 'wb')\"", "a.md"),
        ("py -c \"open(r'C:\\x\\a.md','w')\"", "C:\\x\\a.md"),
        ("python -c \"import io; io.open('a.md','w')\"", "a.md"),
        (
            "python -c \"import codecs; codecs.open('a.md','w')\"",
            "a.md",
        ),
        (
            "python -c \"from pathlib import Path; Path('a.md').write_text('x')\"",
            "a.md",
        ),
    ] {
        assert_eq!(paths(command), [expected], "{command}");
    }
}

#[test]
fn python_that_only_reads_or_prints_names_nothing() {
    for command in [
        "python -c \"open('a.md').read()\"",
        "python -c \"open('a.md','r').read()\"",
        "python -c \"print(1)\"",
        "python -c \"reopen('a.md','w')\"",
        "python x.py \"open('a.md','w')\"",
        "echo \"open('a.md','w')\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

#[test]
fn a_dotnet_file_call_names_the_path_it_is_given() {
    for (command, expected) in [
        ("[IO.File]::WriteAllText(\"C:\\x.md\", \"y\")", "C:\\x.md"),
        ("[System.IO.File]::AppendAllText('x.md', 'y')", "x.md"),
        ("$null = [IO.File]::WriteAllText('x.md', 'y')", "x.md"),
        ("[IO.File]::WriteAllLines('x.md', $lines)", "x.md"),
        ("[IO.File]::AppendAllLines('x.md', $lines)", "x.md"),
        ("[IO.File]::CreateText('x.md')", "x.md"),
        ("[IO.File]::AppendText('x.md')", "x.md"),
        ("[io.file]::writealltext('x.md', 'y')", "x.md"),
        ("[IO.File]::WriteAllText('x.md','y')", "x.md"),
        ("Copy-Item a.md -Destination:C:\\x.md", "C:\\x.md"),
        ("[IO.File]::WriteAllText(\"x.md\",\"y\")", "x.md"),
    ] {
        assert_eq!(paths(command), [expected], "{command}");
    }
}

#[test]
fn what_only_mentions_a_write_names_nothing() {
    for command in [
        "git commit -m \"[IO.File]::WriteAllText(x.md, y)\"",
        "grep \"open('a.md','w')\" f",
        "echo \"cp a.md b.md\"",
        "echo \"[IO.File]::WriteAllText('x.md','y')\"",
        "[IO.File]::ReadAllText('x.md')",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

fn each(command: &str) -> Vec<Published> {
    published(command)
}

fn only(command: &str) -> Published {
    let mut all = published(command);
    assert_eq!(all.len(), 1, "{command}: {all:?}");
    all.remove(0)
}

fn folder(moves: &[&str], lost: bool) -> Folder {
    Folder {
        moves: moves.iter().map(|one| one.to_string()).collect(),
        lost,
    }
}

#[test]
fn a_bare_push_is_one_push_with_no_branch_named() {
    let one = only("git push");

    assert_eq!(one.happened, Happened::Pushed);
    assert_eq!((one.branch, one.from, one.remote), (None, None, None));
    assert!(!one.every);
}

#[test]
fn a_push_names_its_remote_and_branch() {
    let one = only("git push -u origin feat/x");

    assert_eq!(one.remote.as_deref(), Some("origin"));
    assert_eq!(one.branch.as_deref(), Some("feat/x"));
    assert_eq!(one.from, None);
}

#[test]
fn a_push_of_head_to_a_branch_comes_from_head() {
    let one = only("git push origin HEAD:feat/x");

    assert_eq!(one.branch.as_deref(), Some("feat/x"));
    assert_eq!(one.from.as_deref(), Some("HEAD"));
}

#[test]
fn a_forced_refspec_to_a_full_ref_comes_from_its_source() {
    let one = only("git push origin +main:refs/heads/x");

    assert_eq!(one.branch.as_deref(), Some("x"));
    assert_eq!(one.from.as_deref(), Some("main"));
}

#[test]
fn a_push_of_several_branches_is_one_each() {
    let all = each("git push origin a b");

    let branches: Vec<_> = all.iter().map(|one| one.branch.as_deref()).collect();
    assert_eq!(branches, vec![Some("a"), Some("b")]);
}

#[test]
fn a_push_that_changes_nothing_published_does_not_count() {
    for command in [
        "git push --tags",
        "git push origin --tags",
        "git push --dry-run",
        "git push -n",
        "git push -nu origin x",
        "git push --delete origin x",
        "git push -d origin x",
        "git push origin :x",
        "git push origin refs/tags/v1",
        "git push origin v1:refs/tags/v1",
        "git status",
        "git pull",
        "git commit -m push",
    ] {
        assert_eq!(each(command), vec![], "{command}");
    }
}

#[test]
fn a_tag_pushed_with_the_tag_word_publishes_nothing_and_leaves_the_branches_beside_it() {
    assert_eq!(each("git push origin tag v1"), vec![]);

    let all = each("git push origin tag v1 main");

    let branches: Vec<_> = all.iter().map(|one| one.branch.as_deref()).collect();
    assert_eq!(branches, vec![Some("main")]);

    let alone = each("git push origin tag");
    let branches: Vec<_> = alone.iter().map(|one| one.branch.as_deref()).collect();
    assert_eq!(branches, vec![Some("tag")]);
}

#[test]
fn a_push_of_every_branch_is_flagged_and_names_none() {
    for command in [
        "git push --all",
        "git push --mirror origin",
        "git push origin --branches",
    ] {
        let one = only(command);
        assert!(one.every, "{command}");
        assert_eq!(one.branch, None, "{command}");
    }
}

#[test]
fn a_push_option_value_is_not_taken_for_the_remote() {
    let one = only("git push -o ci.skip origin feat/x");

    assert_eq!(one.remote.as_deref(), Some("origin"));
    assert_eq!(one.branch.as_deref(), Some("feat/x"));
}

#[test]
fn an_environment_prefix_does_not_hide_the_push() {
    let one = only("GIT_TRACE=1 git push origin feat/x");

    assert_eq!(one.branch.as_deref(), Some("feat/x"));
}

#[test]
fn the_folder_is_read_from_cd_pushd_set_location_and_git_dash_c() {
    assert_eq!(only("cd sub && git push").folder, folder(&["sub"], false));
    assert_eq!(only("pushd sub; git push").folder, folder(&["sub"], false));
    assert_eq!(
        only("Set-Location sub; git push").folder,
        folder(&["sub"], false)
    );
    assert_eq!(only("git -C sub push").folder, folder(&["sub"], false));
    assert_eq!(
        only("cd a && cd b && git push").folder,
        folder(&["a", "b"], false)
    );
    assert_eq!(
        only("cd a && git -C b push").folder,
        folder(&["a", "b"], false)
    );
}

#[test]
fn push_location_moves_the_folder_and_pop_location_loses_it_in_any_case() {
    assert_eq!(
        only("Push-Location ..\\B; git push").folder,
        folder(&["..\\B"], false)
    );
    assert_eq!(
        only("push-location sub; git push").folder,
        folder(&["sub"], false)
    );
    assert!(only("Pop-Location; git push").folder.lost);
    assert!(only("cd a && POP-LOCATION && git push").folder.lost);
}

#[test]
fn a_folder_that_cannot_be_known_is_lost() {
    for command in [
        "cd a && popd && git push",
        "cd a && cd - && git push",
        "cd $X && git push",
        "cd ~/x && git push",
        "cd && git push",
    ] {
        assert!(only(command).folder.lost, "{command}");
    }
}

#[test]
fn a_pull_request_opened_is_found_and_the_web_or_a_dry_run_is_not() {
    assert_eq!(only("gh pr create --fill").happened, Happened::Opened);
    assert_eq!(each("gh pr create --web"), vec![]);
    assert_eq!(each("gh pr create -w"), vec![]);
    assert_eq!(each("gh pr create --dry-run"), vec![]);
    assert_eq!(each("gh pr list"), vec![]);
    assert_eq!(each("gh issue create"), vec![]);
}

#[test]
fn a_head_with_an_owner_keeps_only_the_branch() {
    let one = only("gh pr create --fill --head owner:feat/x");

    assert_eq!(one.branch.as_deref(), Some("feat/x"));
    assert_eq!(
        only("gh pr create -H feat/y --title \"a b\"")
            .branch
            .as_deref(),
        Some("feat/y")
    );
}

#[test]
fn the_repo_named_with_dash_r_is_kept_as_written() {
    assert_eq!(
        only("gh pr create -R owner/repo --fill").repo.as_deref(),
        Some("owner/repo")
    );
    assert_eq!(
        only("gh -R owner/repo pr merge 3").repo.as_deref(),
        Some("owner/repo")
    );
    assert_eq!(only("gh -R owner/repo pr merge 3").number, Some(3));
}

#[test]
fn a_merge_names_a_url_a_number_or_a_branch() {
    let url = "https://github.com/owner/repo/pull/12";

    assert_eq!(
        only(&format!("gh pr merge {url} --squash")).url.as_deref(),
        Some(url)
    );
    assert_eq!(only("gh pr merge 12 --squash").number, Some(12));
    assert_eq!(only("gh pr merge '#12'").number, Some(12));
    assert_eq!(only("gh pr merge feat/x").branch.as_deref(), Some("feat/x"));
    let bare = only("gh pr merge --squash");
    assert_eq!((bare.url, bare.number, bare.branch), (None, None, None));
    assert_eq!(bare.happened, Happened::Merged);
}

#[test]
fn auto_merge_only_arms_and_disabling_it_does_not_count() {
    assert_eq!(
        only("gh pr merge 12 --auto --squash").happened,
        Happened::Armed
    );
    assert_eq!(each("gh pr merge 12 --disable-auto"), vec![]);
}

#[test]
fn the_value_of_a_merge_option_is_not_taken_for_the_pull_request() {
    let before = only("gh pr merge 285 --auto --squash --subject \"feat: x (#285)\" --body \"\"");
    let after = only("gh pr merge --auto --squash --subject \"x\" --body \"\" 285");

    assert_eq!(
        (before.happened, before.number),
        (Happened::Armed, Some(285))
    );
    assert_eq!((after.happened, after.number), (Happened::Armed, Some(285)));
    assert_eq!(
        only("gh pr merge --subject 12 feat/x").branch.as_deref(),
        Some("feat/x")
    );
}

#[test]
fn chained_commands_each_count_in_order() {
    let all = each("git push origin feat/x && gh pr create --fill && gh pr merge --auto");

    let seen: Vec<_> = all.iter().map(|one| one.happened).collect();
    assert_eq!(
        seen,
        vec![Happened::Pushed, Happened::Opened, Happened::Armed]
    );
}

#[test]
fn a_folder_moved_inside_a_subshell_is_left_behind_when_it_closes() {
    let all = published("(cd sub && git push); git push");

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].folder, folder(&["sub"], false));
    assert_eq!(all[1].folder, folder(&[], false));
    assert_eq!(
        only("{ cd sub; }; git push").folder,
        folder(&["sub"], false)
    );
}

#[test]
fn any_python_head_is_read_for_its_code() {
    for command in [
        "python3.12 -c \"open('a.md','w')\"",
        "python3 -c \"open('a.md','w')\"",
        "py -c \"open('a.md','w')\"",
        "python -c \"open('a.md','w')\"",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command}");
    }
    for command in [
        "pythonx -c \"open('a.md','w')\"",
        "python3.x -c \"open('a.md','w')\"",
        "pytest -c \"open('a.md','w')\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

#[test]
fn python_finds_its_code_through_the_options_before_it() {
    for command in [
        "python -Ic \"open('a.md','w')\"",
        "python -uc \"open('a.md','w')\"",
        "python -I -c \"open('a.md','w')\"",
        "python -W ignore -c \"open('a.md','w')\"",
        "python -Wignore -c \"open('a.md','w')\"",
        "python -X utf8 -c \"open('a.md','w')\"",
        "python -Xutf8 -c \"open('a.md','w')\"",
        "python -c\"open('a.md','w')\"",
        "python -c \"open('a.md','w')\" extra",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command}");
    }
}

#[test]
fn python_stops_reading_options_at_a_module_or_a_script() {
    for command in [
        "python -m pip install -c constraints.txt",
        "python script.py -c x",
        "python script.py -c \"open('a.md','w')\"",
        "python -m pytest -c \"open('a.md','w')\"",
        "python -Im pip -c \"open('a.md','w')\"",
        "python --version -c \"open('a.md','w')\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

#[test]
fn a_python_string_prefix_of_up_to_two_letters_is_read() {
    for command in [
        "python -c \"open(rb'a.md','w')\"",
        "python -c \"open(br'a.md','w')\"",
        "python -c \"open(b'a.md','w')\"",
        "python -c \"open(u'a.md','w')\"",
        "python -c \"open(ur'a.md','w')\"",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command}");
    }
    assert!(paths("python -c \"open(rbu'a.md','w')\"").is_empty());
}

#[test]
fn a_path_object_names_the_file_it_writes_or_opens_to_write() {
    for command in [
        "python -c \"from pathlib import Path; Path('a.md').write_bytes(b'x')\"",
        "python -c \"from pathlib import Path; Path('a.md').open('w')\"",
        "python -c \"from pathlib import Path; Path('a.md').open(mode='a')\"",
        "python -c \"from pathlib import Path; Path('a.md').open(mode = 'w')\"",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command}");
    }
}

#[test]
fn a_path_object_that_only_reads_or_is_not_a_path_names_nothing() {
    for command in [
        "python -c \"from pathlib import Path; Path('a.md').open()\"",
        "python -c \"from pathlib import Path; Path('a.md').open('r')\"",
        "python -c \"from pathlib import Path; Path('a.md').read_text()\"",
        "python -c \"from pathlib import PurePath; PurePath('a.md').write_text('x')\"",
        "python -c \"PurePath('a.md').open('w')\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

#[test]
fn a_copy_names_a_joined_source_and_never_a_suffix_as_one() {
    assert_eq!(
        copies_of("Copy-Item -Path:a.md -Destination:~/Docs/"),
        [into("~/Docs/", "a.md")]
    );
    assert_eq!(
        copies_of("Copy-Item -LiteralPath:a.md -Destination X"),
        [into("X", "a.md")]
    );
    for command in [
        "cp -S .bak a.md x.md",
        "cp --suffix .bak a.md x.md",
        "cp -s a.md x.md",
    ] {
        assert_eq!(copies_of(command), [into("x.md", "a.md")], "{command}");
    }
}

#[test]
fn powershell_command_is_read_again_as_a_script() {
    for (command, expected) in [
        (
            "powershell -NoProfile -Command \"[IO.File]::WriteAllText('C:/Users/me/Documents/a.md','x')\"",
            "C:/Users/me/Documents/a.md",
        ),
        ("pwsh -c \"Set-Content -Path a.md -Value x\"", "a.md"),
        ("powershell -Command \"'x' | Out-File a.md\"", "a.md"),
        ("powershell -com \"Set-Content a.md x\"", "a.md"),
        ("powershell -COMMAND \"Set-Content a.md x\"", "a.md"),
        ("powershell -C \"Set-Content a.md x\"", "a.md"),
        ("powershell -Command Set-Content a.md x", "a.md"),
        ("pwsh -Command \"Set-Content a.md x\"", "a.md"),
        (
            "powershell -Command \"powershell -Command 'Set-Content a.md x'\"",
            "a.md",
        ),
    ] {
        assert_eq!(paths(command), [expected], "{command}");
    }
}

#[test]
fn powershell_nested_deeper_than_two_levels_is_left_alone() {
    assert!(
        paths("powershell -c \"powershell -c \\\"powershell -c 'Set-Content a.md x'\\\"\"")
            .is_empty()
    );
}

#[test]
fn a_move_before_powershell_carries_into_what_it_names() {
    assert_eq!(
        moved("cd x && powershell -Command \"Set-Content a.md x\""),
        [true]
    );
    assert_eq!(moved("powershell -Command \"Set-Content a.md x\""), [false]);
}

#[test]
fn powershell_that_reads_or_runs_a_file_names_nothing() {
    for command in [
        "powershell -Command \"Get-Content a.md\"",
        "powershell -File a.ps1",
        "powershell -EncodedCommand U2V0LUNvbnRlbnQ=",
        "powershell -NoProfile",
        "powershell -Command",
        "powershell -c",
        "git commit -m \"powershell -Command \\\"Set-Content a.md x\\\"\"",
        "echo \"powershell -Command 'Set-Content a.md x'\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

#[test]
fn a_windows_or_posix_path_object_names_the_file_it_writes() {
    for command in [
        "python -c \"from pathlib import WindowsPath; WindowsPath('a.md').write_text('x')\"",
        "python -c \"import pathlib; pathlib.PosixPath('a.md').write_bytes(b'x')\"",
    ] {
        assert_eq!(paths(command), ["a.md"], "{command}");
    }
}

#[test]
fn python_reading_its_program_from_stdin_takes_no_later_c_as_code() {
    assert!(paths("python - -c \"open('a.md','w')\"").is_empty());
}

#[test]
fn a_copy_source_joined_by_a_colon_and_a_space_is_still_read() {
    assert_eq!(
        copies_of("Copy-Item -Path: a.md -Destination ~/Docs/"),
        [into("~/Docs/", "a.md")]
    );
}

#[test]
fn powershell_reads_no_command_flag_given_to_the_script_it_runs() {
    for command in [
        "powershell -File build.ps1 -c \"Set-Content a.md x\"",
        "pwsh -f build.ps1 -Command \"Set-Content a.md x\"",
    ] {
        assert!(paths(command).is_empty(), "{command}");
    }
}

fn handed(command: &str) -> Vec<String> {
    handed_to_git(command)
        .into_iter()
        .map(|one| one.path)
        .collect()
}

#[test]
fn a_file_git_or_gh_takes_its_message_from_is_named() {
    for (command, expected) in [
        ("git commit -F m.txt", vec!["m.txt"]),
        ("git commit --file m.txt", vec!["m.txt"]),
        ("git commit --file=m.txt", vec!["m.txt"]),
        ("git -C dir commit -F m.txt", vec!["m.txt"]),
        ("git tag -a v1 -F t.txt", vec!["t.txt"]),
        ("git notes add -F n.txt", vec!["n.txt"]),
        ("gh pr create -F b.md", vec!["b.md"]),
        ("gh pr create --body-file b.md", vec!["b.md"]),
        ("gh -R o/r pr create --body-file=b.md", vec!["b.md"]),
        ("gh issue create --body-file b.md", vec!["b.md"]),
        ("gh release create v1 --notes-file r.md", vec!["r.md"]),
        ("gh release create v1 --notes-file=r.md", vec!["r.md"]),
        ("gh pr create --body \"$(cat b.md)\"", vec!["b.md"]),
        ("git commit -m \"$(cat m.txt)\"", vec!["m.txt"]),
        (
            "cat > b.md <<'EOF'\nhello\nEOF\ngh pr create -F b.md",
            vec!["b.md"],
        ),
        ("echo x > b.md && gh pr create -F b.md", vec!["b.md"]),
    ] {
        assert_eq!(handed(command), expected, "{command}");
    }
}

#[test]
fn what_is_not_a_file_handed_to_git_or_gh_names_nothing() {
    for command in [
        "git commit -F -",
        "git commit -m x",
        "gh api -F k=v repos/o/r",
        "gh api repos/o/r -F body=@b.md",
        "git grep -F x",
        "git log -F m.txt",
        "git status",
        "curl -F file=@b.md http://x",
        "cat b.md",
        "cat > b.md <<'EOF'\nx\nEOF",
        "echo hi",
        "gh pr create --body-file -",
        "gh repo view -F b.md",
        "",
    ] {
        assert!(
            handed(command).is_empty(),
            "{command}: {:?}",
            handed(command)
        );
    }
}

#[test]
fn a_file_handed_to_git_after_a_move_is_marked_and_one_before_is_not() {
    let after = handed_to_git("cd x && gh pr create -F b.md");
    assert_eq!(after.len(), 1);
    assert!(after[0].moved);
    let before = handed_to_git("gh pr create -F b.md && cd x");
    assert_eq!(before.len(), 1);
    assert!(!before[0].moved);
}

#[test]
fn a_commit_message_file_is_placed_elsewhere_only_by_dash_c_before_the_verb() {
    let elsewhere = handed_to_git("git -C sub commit -F m.txt");
    assert_eq!(elsewhere.len(), 1);
    assert_eq!(elsewhere[0].path, "m.txt");
    assert!(elsewhere[0].moved);

    let reused = handed_to_git("git commit -C HEAD -F m.txt");
    assert_eq!(reused.len(), 1);
    assert_eq!(reused[0].path, "m.txt");
    assert!(!reused[0].moved);
}

#[test]
fn a_file_handed_to_git_in_a_chain_is_named_for_each_command() {
    assert_eq!(
        handed("git commit -F a.txt && gh pr create -F b.md"),
        vec!["a.txt", "b.md"]
    );
}

fn skills(command: &str) -> Vec<String> {
    skills_read(command)
}

#[test]
fn a_reader_of_a_skill_file_names_the_skill() {
    for command in [
        "cat /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "cat ~/.codex/skills/zebra-ledger/SKILL.md",
        "sed -n '1,200p' /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "head -n 50 /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "tail /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "tail -n 20 /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "type /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "Get-Content /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "Get-Content -Path /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "gc /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "cat C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md",
        "type C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md",
        "Get-Content C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md",
        "Get-Content -Path 'C:\\Users\\u name\\.codex\\skills\\zebra-ledger\\SKILL.md'",
        "gc \"C:\\Users\\u name\\.codex\\skills\\zebra-ledger\\SKILL.md\"",
        "powershell -Command \"Get-Content C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md\"",
        "pwsh -Command \"gc /home/u/.codex/skills/zebra-ledger/SKILL.md\"",
        "bash -lc 'cat /home/u/.codex/skills/zebra-ledger/SKILL.md'",
        "sh -c \"cat /home/u/.codex/skills/zebra-ledger/SKILL.md\"",
        "cd x && cat /home/u/.codex/skills/zebra-ledger/SKILL.md",
        "bash --login -c 'cat /home/u/.codex/skills/zebra-ledger/SKILL.md'",
        "bash -o pipefail -c 'cat /home/u/.codex/skills/zebra-ledger/SKILL.md'",
        "bash -euo pipefail -c 'cat /home/u/.codex/skills/zebra-ledger/SKILL.md'",
        "cmd /c type C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md",
        "cmd.exe /C \"type C:\\Users\\u\\.codex\\skills\\zebra-ledger\\SKILL.md\"",
    ] {
        assert_eq!(skills(command), ["zebra-ledger"], "{command}");
    }
    assert_eq!(skills("cat ~/.agents/skills/x/SKILL.md"), ["x"],);
}

#[test]
fn a_skill_read_twice_counts_once_and_two_skills_count_both() {
    assert_eq!(
        skills("cat ~/.agents/skills/a/SKILL.md && cat ~/.agents/skills/a/SKILL.md"),
        ["a"]
    );
    assert_eq!(
        skills("cat ~/.agents/skills/a/SKILL.md ~/.agents/skills/a/SKILL.md"),
        ["a"]
    );
    assert_eq!(
        skills("cat ~/.agents/skills/a/SKILL.md && head ~/.agents/skills/b/SKILL.md"),
        ["a", "b"]
    );
}

#[test]
fn a_path_that_only_looks_like_a_skill_file_names_nothing() {
    for command in [
        "cat ~/.agents/skills/x/SKILL.md.bak",
        "cat ~/.agents/skills/x/SKILL.mdx",
        "cat ~/.agents/myskills/x/SKILL.md",
        "cat ~/.agents/skills/SKILL.md",
        "cat ~/.agents/skills/x/sub/SKILL.md",
        "cat ~/.agents/skills/$NAME/SKILL.md",
        "cat ~/.agents/skills/*/SKILL.md",
        "cat ~/.agents/skills/../SKILL.md",
        "cat ~/.agents/skills/x/skill.md",
        "cat ~/.agents/skills/x/README.md",
    ] {
        assert!(skills(command).is_empty(), "{command}");
    }
}

#[test]
fn a_command_that_writes_a_skill_file_names_nothing() {
    for command in [
        "echo x > ~/.agents/skills/x/SKILL.md",
        "cat a > ~/.agents/skills/x/SKILL.md",
        "cat > ~/.agents/skills/x/SKILL.md <<EOF\nbody\nEOF",
        "tee ~/.agents/skills/x/SKILL.md",
        "Set-Content ~/.agents/skills/x/SKILL.md",
        "cp a ~/.agents/skills/x/SKILL.md",
        "sed -i 's/a/b/' ~/.agents/skills/x/SKILL.md",
        "sed -i.bak 's/a/b/' ~/.agents/skills/x/SKILL.md",
        "sed -ni 's/a/b/p' ~/.agents/skills/x/SKILL.md",
        "sed --in-place 's/a/b/' ~/.agents/skills/x/SKILL.md",
        "Get-Content a | Set-Content ~/.agents/skills/x/SKILL.md",
    ] {
        assert!(skills(command).is_empty(), "{command:?}");
    }
}

#[test]
fn a_read_beside_a_write_names_only_what_is_read() {
    assert_eq!(skills("cat skills/a/SKILL.md > skills/b/SKILL.md"), ["a"]);
}
