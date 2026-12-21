use super::*;

#[test]
fn a_token_in_a_link_query_is_dropped_and_named() {
    let cut = links_cut(
        "[CI](https://github.com/acme/fastyaml/actions?query=branch%3Amain&token=ghs_FAKEtokenInLink0987654321).",
    );
    assert_eq!(
        cut.text,
        "[CI](https://github.com/acme/fastyaml/actions?query=branch%3Amain)."
    );
    assert_eq!(cut.dropped, vec!["the `token` parameter of a link"]);
}

#[test]
fn a_key_with_a_provider_prefix_in_prose_is_dropped() {
    let cut = all_cut(
        "Token del repo de pruebas que me pasó: ghp_FAKEsecretTOKEN1234567890abcdefgh. Embargo.",
    );
    assert!(!cut.text.contains("ghp_FAKE"), "{}", cut.text);
    assert!(cut.text.contains(REMOVED));
    assert!(cut.text.ends_with("Embargo."));
}

#[test]
fn links_cut_leaves_a_clean_text_and_a_placeholder_untouched() {
    for clean in [
        "https://example.com/api?code=200&key=value&session=fall",
        "curl \"https://api.example.com/v1?token=$TOKEN\"",
        "ghp_FAKEsecretTOKEN1234567890abcdefgh en prosa",
    ] {
        let cut = links_cut(clean);
        assert_eq!(cut.text, clean);
        assert!(cut.dropped.is_empty(), "{clean}");
    }
}

#[test]
fn all_cut_leaves_a_clean_text_and_a_placeholder_untouched() {
    for clean in [
        "https://example.com/api?code=200&key=value&session=fall",
        "curl \"https://api.example.com/v1?token=$TOKEN\"",
        "API_TOKEN=${API_TOKEN}",
        "MAX_TOKENS=1048576",
        "Su clave de contacto PGP: 0xAB12CD34.",
    ] {
        let cut = all_cut(clean);
        assert_eq!(cut.text, clean);
        assert!(cut.dropped.is_empty(), "{clean}: {:?}", cut.dropped);
    }
}

#[test]
fn a_credential_value_is_replaced_and_its_name_is_kept() {
    let names = ["DB_PASSWORD", "SMTP_PASSWORD"];
    let words = ["Tr0ub4dor3xK", "h4nsel4ndGretel"];
    let env = |values: [&str; 2]| {
        let lines: String = names
            .iter()
            .zip(values)
            .map(|(name, value)| format!("{name}={value}\n"))
            .collect();
        format!("{lines}AWS_REGION=us-east-1\n")
    };
    let cut = all_cut(&env(words));
    assert_eq!(cut.text, env(["[secret removed]"; 2]));
    assert_eq!(
        cut.dropped,
        vec!["the value of `DB_PASSWORD`", "the value of `SMTP_PASSWORD`"]
    );
}

#[test]
fn a_private_key_block_is_replaced_whole() {
    let pem = "antes\n-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA\nabcdef\n-----END RSA PRIVATE KEY-----\ndespués\n";
    let cut = all_cut(pem);
    assert_eq!(cut.text, "antes\n[private key removed]\ndespués\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn provider_keys_of_every_prefix_go_and_a_password_before_the_host_goes() {
    let cut = all_cut(
        "a ghp_FAKEsecretTOKEN1234567890abcdefgh, gho_FAKEFAKEFAKE1234567890abcdef, AKIAIOSFODNN7EXAMPLE y https://u:p4ssw0rdLarga@host.example.com/x",
    );
    for gone in ["ghp_FAKE", "gho_FAKE", "AKIAIOSFODNN7", "p4ssw0rdLarga"] {
        assert!(!cut.text.contains(gone), "{gone}: {}", cut.text);
    }
    assert!(
        cut.text.contains("https://host.example.com/x"),
        "{}",
        cut.text
    );
    assert!(!cut.dropped.is_empty());
}

#[test]
fn a_private_key_header_with_no_end_keeps_the_lines_after_it() {
    let said =
        "The file starts with -----BEGIN PRIVATE KEY-----\nStep 2: copy it\nStep 3: restart\n";
    assert_eq!(all_cut(said).text, said);
}

#[test]
fn a_whole_private_key_goes_and_the_lines_after_it_stay() {
    let said = "Key:\n-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0B\n-----END PRIVATE KEY-----\nAfter\n";
    let cut = all_cut(said);
    assert_eq!(cut.text, "Key:\n[private key removed]\nAfter\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

fn begin() -> String {
    format!("{}BEGIN PRIVATE KEY{}", "-".repeat(5), "-".repeat(5))
}

fn end() -> String {
    format!("{}END PRIVATE KEY{}", "-".repeat(5), "-".repeat(5))
}

fn row(word: &str) -> String {
    format!("{}{}", word.repeat(8), "Qz09+/=a")
}

#[test]
fn a_private_key_clipped_at_the_end_of_the_text_goes_and_is_named() {
    let said = format!(
        "Key:\n{}\n{}\n{}",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "Key:\n[private key removed]\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_clipped_private_key_goes_and_the_prose_after_it_stays() {
    let said = format!(
        "Key:\n{}\n{}\n{}\nThen restart the service\nStep 3\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(
        cut.text,
        "Key:\n[private key removed]\nThen restart the service\nStep 3\n"
    );
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_clipped_encrypted_key_goes_with_its_header_lines_and_its_blank_line() {
    let said = format!(
        "{}\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,0123456789ABCDEF\n\n{}\n{}\nAfter it\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "[private key removed]\nAfter it\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_clipped_key_quoted_or_indented_goes_and_the_quoted_prose_stays() {
    let quoted = format!(
        "> {}\n> {}\n> {}\n> and then this\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );
    let indented = format!(
        "    {}\n    {}\n    {}\n  and then this\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    assert_eq!(
        all_cut(&quoted).text,
        "[private key removed]\n> and then this\n"
    );
    assert_eq!(
        all_cut(&indented).text,
        "[private key removed]\n  and then this\n"
    );
    assert_eq!(all_cut(&quoted).dropped, vec!["a private key"]);
}

#[test]
fn what_stays_around_a_clipped_key_keeps_its_crlf() {
    let said = format!(
        "Key:\r\n{}\r\n{}\r\n{}\r\nAfter it\r\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "Key:\r\n[private key removed]\r\nAfter it\r\n");
}

#[test]
fn a_clipped_key_written_in_one_line_with_its_line_ends_spelled_out_goes() {
    let said = format!(
        "{}\\n{}\\n{}\nNext line\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "[private key removed]\nNext line\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_closed_key_followed_by_a_clipped_one_both_go_and_a_private_key_is_named_once() {
    let said = format!(
        "One:\n{}\n{}\n{}\nBetween them\n{}\n{}\n{}\n",
        begin(),
        row("MIIEvQIB"),
        end(),
        begin(),
        row("ADANBgkq"),
        row("MIIEvQIB")
    );

    let cut = all_cut(&said);

    assert_eq!(
        cut.text,
        "One:\n[private key removed]\nBetween them\n[private key removed]\n"
    );
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_header_that_nothing_reads_as_a_key_after_is_left_as_it_is_and_not_named() {
    let long_odd = format!("{}_-.", "abcdefgh".repeat(4));
    for said in [
        format!("{}\n", begin()),
        begin(),
        format!("Start {}\nshort\nwords\n", begin()),
        format!("{}\nabc123\nnext\n", begin()),
        format!("{}\n\nSome prose here that goes on a little\n", begin()),
        format!("{}\n{long_odd}\nnext\n", begin()),
    ] {
        let cut = all_cut(&said);

        assert_eq!(cut.text, said);
        assert!(cut.dropped.is_empty(), "{said:?}");
    }
}

#[test]
fn a_header_followed_by_a_path_or_a_word_of_twenty_to_thirty_nine_letters_is_untouched() {
    let path = "/etc/ssl/private/server";
    for said in [
        format!("{}\n{path}\nnext\n", begin()),
        format!("{}\n{path}\n", begin()),
        format!("{} {path}\nnext\n", begin()),
        format!("{}\n{}\nnext\n", begin(), "abcdefghij".repeat(2)),
        format!("{}\n{}\nnext\n", begin(), "abcdefghi".repeat(4) + "abc"),
    ] {
        let cut = all_cut(&said);

        assert_eq!(cut.text, said);
        assert!(cut.dropped.is_empty(), "{said:?}");
    }
}

#[test]
fn a_clipped_key_in_one_line_with_spaces_where_its_line_ends_were_goes_with_or_without_prose() {
    let (one, two) = (row("MIIEvQIB"), row("ADANBgkq"));
    for said in [
        format!("{} {one} {two}\n", begin()),
        format!("Here it is: {} {one} {two} and that is all\n", begin()),
    ] {
        let cut = all_cut(&said);

        assert!(!cut.text.contains(&one[..40]), "{}", cut.text);
        assert!(!cut.text.contains(&two[..40]), "{}", cut.text);
        assert_eq!(cut.dropped, vec!["a private key"]);
    }
}

#[test]
fn a_clipped_key_with_a_blank_line_between_its_lines_goes_and_the_prose_keeps_its_blank_line() {
    let said = format!(
        "{}\n{}\n\n{}\n\n{}\n\nProse after it\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq"),
        row("Zm9vYmFy")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "[private key removed]\n\nProse after it\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_clipped_key_written_as_code_with_each_line_quoted_and_comma_ended_goes() {
    let said = format!(
        "let key = [\n    \"{}\",\n    \"{}\",\n    \"{}\",\n];\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert_eq!(cut.text, "let key = [\n[private key removed]\n];\n");
    assert_eq!(cut.dropped, vec!["a private key"]);
}

#[test]
fn a_clipped_key_written_as_code_with_each_line_quoted_and_joined_by_plus_goes() {
    let said = format!(
        "let key = \"\" +\n  \"{}\\n\" +\n  \"{}\\n\" +\n  \"{}\\n\";\nrun(key);\n",
        begin(),
        row("MIIEvQIB"),
        row("ADANBgkq")
    );

    let cut = all_cut(&said);

    assert!(!cut.text.contains(&row("MIIEvQIB")[..40]), "{}", cut.text);
    assert!(!cut.text.contains(&row("ADANBgkq")[..40]), "{}", cut.text);
    assert!(cut.text.contains("run(key);"));
}

#[test]
fn a_short_last_line_right_under_a_long_one_goes_and_a_short_word_after_a_blank_line_stays() {
    let under = format!(
        "{}\n{}\nshortTail1234\nNext words\n",
        begin(),
        row("MIIEvQIB")
    );
    let after_blank = format!("{}\n{}\n\nshort\n", begin(), row("MIIEvQIB"));

    assert_eq!(all_cut(&under).text, "[private key removed]\nNext words\n");
    assert_eq!(
        all_cut(&after_blank).text,
        "[private key removed]\n\nshort\n"
    );
}
