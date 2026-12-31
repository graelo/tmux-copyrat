pub(crate) mod alphabet;
mod model;
mod natural;
mod raw_span;
pub(crate) mod regexes;
mod span;

pub use model::Model;
pub use regexes::CustomPattern;
pub use span::{HintKind, Span};

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::alphabet::Alphabet;
    use super::{CustomPattern, Model};

    #[test]
    fn match_reverse() {
        let buffer = "lorem 127.0.0.1 lorem 255.255.255.255 lorem 127.0.0.1 lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().hint, "a");
        assert_eq!(spans.last().unwrap().hint, "c");
    }

    #[test]
    fn match_unique() {
        let buffer = "lorem 127.0.0.1 lorem 255.255.255.255 lorem 127.0.0.1 lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = true;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().hint, "a");
        assert_eq!(spans.last().unwrap().hint, "a");
    }

    #[test]
    fn match_docker() {
        let buffer = "latest sha256:30557a29d5abc51e5f1d5b472e79b7e296f595abcf19fe6b9199dbbc809c6ff4 20 hours ago";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(
            spans.first().unwrap().text,
            "30557a29d5abc51e5f1d5b472e79b7e296f595abcf19fe6b9199dbbc809c6ff4"
        );
    }

    #[test]
    fn match_ansi_colors() {
        let buffer = "path: [32m/var/log/nginx.log[m\npath: [32mtest/log/nginx-2.log:32[mfolder/.nginx@4df2.log";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = true;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().text, "/var/log/nginx.log");
        assert_eq!(spans.get(1).unwrap().text, "test/log/nginx-2.log");
        assert_eq!(spans.get(2).unwrap().text, "folder/.nginx@4df2.log");
    }

    #[test]
    fn match_paths() {
        let buffer = "Lorem /tmp/foo/bar_lol, lorem\n Lorem /var/log/boot-strap.log lorem ../log/kern.log lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().text, "/tmp/foo/bar_lol");
        assert_eq!(spans.get(1).unwrap().text, "/var/log/boot-strap.log");
        assert_eq!(spans.get(2).unwrap().text, "../log/kern.log");
    }

    #[test]
    fn match_home() {
        let buffer = "Lorem ~/.gnu/.config.txt, lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(spans.first().unwrap().text, "~/.gnu/.config.txt");
    }

    #[test]
    fn match_uuids() {
        let buffer = "Lorem ipsum 123e4567-e89b-12d3-a456-426655440000 lorem\n Lorem lorem lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
    }

    #[test]
    fn match_shas() {
        let buffer = "Lorem fd70b5695 5246ddf f924213 lorem\n Lorem 973113963b491874ab2e372ee60d4b4cb75f717c lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 4);
        assert_eq!(spans.first().unwrap().text, "fd70b5695");
        assert_eq!(spans.get(1).unwrap().text, "5246ddf");
        assert_eq!(spans.get(2).unwrap().text, "f924213");
        assert_eq!(
            spans.get(3).unwrap().text,
            "973113963b491874ab2e372ee60d4b4cb75f717c"
        );
    }

    #[test]
    fn uppercase_words_are_not_shas() {
        let buffer = "LICENSE MANIFEST\n[main 5246ddf] lorem FD70B5695";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].text, "5246ddf");
        assert_eq!(spans[1].text, "FD70B5695");
    }

    #[test]
    fn match_ipv4s() {
        let buffer = "Lorem ipsum 127.0.0.1 lorem\n Lorem 255.255.10.255 lorem 127.0.0.1 lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().pattern, "ipv4");
        assert_eq!(spans.first().unwrap().text, "127.0.0.1");
        assert_eq!(spans.get(1).unwrap().pattern, "ipv4");
        assert_eq!(spans.get(1).unwrap().text, "255.255.10.255");
        assert_eq!(spans.get(2).unwrap().pattern, "ipv4");
        assert_eq!(spans.get(2).unwrap().text, "127.0.0.1");
    }

    #[test]
    fn match_ipv6s() {
        let buffer = "Lorem ipsum fe80::2:202:fe4 lorem\n Lorem 2001:67c:670:202:7ba8:5e41:1591:d723 lorem fe80::2:1 lorem ipsum fe80:22:312:fe::1%eth0";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 4);
        assert_eq!(spans.first().unwrap().text, "fe80::2:202:fe4");
        assert_eq!(
            spans.get(1).unwrap().text,
            "2001:67c:670:202:7ba8:5e41:1591:d723"
        );
        assert_eq!(spans.get(2).unwrap().text, "fe80::2:1");
        assert_eq!(spans.get(3).unwrap().text, "fe80:22:312:fe::1%eth0");
    }

    #[test]
    fn uppercase_words_are_not_ipv6s() {
        let buffer = "KEY:VALUE\nlorem [::1]:8080 lorem FE80::2:202:FE4";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].text, "[::1]:8080");
        assert_eq!(spans[1].text, "FE80::2:202:FE4");
    }

    #[test]
    fn match_markdown_urls() {
        let buffer =
            "Lorem ipsum [link](https://github.io?foo=bar) ![](http://cdn.com/img.jpg) lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans.first().unwrap().pattern, "markdown-url");
        assert_eq!(spans.first().unwrap().text, "https://github.io?foo=bar");
        assert_eq!(spans.get(1).unwrap().pattern, "markdown-url");
        assert_eq!(spans.get(1).unwrap().text, "http://cdn.com/img.jpg");
    }

    #[test]
    fn match_urls() {
        let buffer = "Lorem ipsum https://www.rust-lang.org/tools lorem\
                      Lorem ipsumhttps://crates.io lorem https://github.io?foo=bar \
                      lorem ssh://github.io lorem s3://mybucket/mypath \
                      lorem gs://mybucket.domain/mypath lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 6);
        assert_eq!(
            spans.first().unwrap().text,
            "https://www.rust-lang.org/tools"
        );
        assert_eq!(spans.first().unwrap().pattern, "url");
        assert_eq!(spans.get(1).unwrap().text, "https://crates.io");
        assert_eq!(spans.get(1).unwrap().pattern, "url");
        assert_eq!(spans.get(2).unwrap().text, "https://github.io?foo=bar");
        assert_eq!(spans.get(2).unwrap().pattern, "url");
        assert_eq!(spans.get(3).unwrap().text, "ssh://github.io");
        assert_eq!(spans.get(3).unwrap().pattern, "url");
        assert_eq!(spans.get(4).unwrap().text, "s3://mybucket/mypath");
        assert_eq!(spans.get(4).unwrap().pattern, "url");
        assert_eq!(spans.get(5).unwrap().text, "gs://mybucket.domain/mypath");
        assert_eq!(spans.get(5).unwrap().pattern, "url");
    }

    #[test]
    fn match_emails() {
        let buffer =
            "Lorem ipsum <first.last+social@example.com> john@server.department.company.com lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans.first().unwrap().pattern, "email");
        assert_eq!(spans.first().unwrap().text, "first.last+social@example.com");
        assert_eq!(spans.get(1).unwrap().pattern, "email");
        assert_eq!(
            spans.get(1).unwrap().text,
            "john@server.department.company.com"
        );
    }

    #[test]
    fn brackets_are_not_part_of_emails() {
        let buffer = "lorem[first_last@example.com] [john@example.com][lorem]";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].text, "first_last@example.com");
        assert_eq!(spans[1].text, "john@example.com");
    }

    #[test]
    fn match_github_bot_emails() {
        let buffer = "lorem <12345678+lorem-bot[bot]@users.noreply.github.com>";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(
            spans[0].text,
            "12345678+lorem-bot[bot]@users.noreply.github.com"
        );
    }

    #[test]
    fn match_pointer_addresses() {
        let buffer = "Lorem 0xfd70b5695 0x5246ddf lorem\n Lorem 0x973113tlorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().pattern, "pointer-address");
        assert_eq!(spans.first().unwrap().text, "0xfd70b5695");
        assert_eq!(spans.get(1).unwrap().pattern, "pointer-address");
        assert_eq!(spans.get(1).unwrap().text, "0x5246ddf");
        assert_eq!(spans.get(2).unwrap().pattern, "pointer-address");
        assert_eq!(spans.get(2).unwrap().text, "0x973113");
    }

    #[test]
    fn match_hex_colors() {
        let buffer = "Lorem #fd7b56 lorem #FF00FF\n Lorem #00fF05 lorem #abcd00 lorem #afRR00";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 4);
        assert_eq!(spans.first().unwrap().text, "#fd7b56");
        assert_eq!(spans.get(1).unwrap().text, "#FF00FF");
        assert_eq!(spans.get(2).unwrap().text, "#00fF05");
        assert_eq!(spans.get(3).unwrap().text, "#abcd00");
    }

    #[test]
    fn match_ipfs() {
        let buffer = "Lorem QmRdbNSxDJBXmssAc9fvTtux4duptMvfSGiGuq6yHAQVKQ lorem Qmfoobar";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(
            spans.first().unwrap().text,
            "QmRdbNSxDJBXmssAc9fvTtux4duptMvfSGiGuq6yHAQVKQ"
        );
    }

    #[test]
    fn match_process_port() {
        let buffer = "Lorem 5695 52463 lorem\n Lorem 973113 lorem 99999 lorem 8888 lorem\n   23456 lorem 5432 lorem 23444";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 8);
    }

    #[test]
    fn match_diff_a() {
        let buffer = "Lorem lorem\n--- a/src/main.rs";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(spans.first().unwrap().pattern, "diff-a");
        assert_eq!(spans.first().unwrap().text, "src/main.rs");
    }

    #[test]
    fn match_diff_b() {
        let buffer = "Lorem lorem\n+++ b/src/main.rs";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(spans.first().unwrap().pattern, "diff-b");
        assert_eq!(spans.first().unwrap().text, "src/main.rs");
    }

    #[test]
    fn match_datetime() {
        let buffer = "12 days ago = 2021-03-04T12:23:34 text";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(spans.first().unwrap().pattern, "datetime");
        assert_eq!(spans.first().unwrap().text, "2021-03-04T12:23:34");
    }

    #[test]
    fn match_quoted_string() {
        let buffer =
            r#"Lorem 'first string' and "second string" and `rustc --explain E0223` ipsum."#;
        let lines = buffer.split('\n').collect::<Vec<_>>();

        let use_all_patterns = false;
        use crate::textbuf::regexes::parse_pattern_name;
        let named_pat = vec![
            parse_pattern_name("quoted-single").unwrap(),
            parse_pattern_name("quoted-double").unwrap(),
            parse_pattern_name("quoted-backtick").unwrap(),
        ];

        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 3);
        assert_eq!(spans.first().unwrap().text, "first string");
        assert_eq!(spans.get(1).unwrap().text, "second string");
        assert_eq!(spans.get(2).unwrap().text, "rustc --explain E0223");
    }

    #[test]
    fn match_commandline_args() {
        let buffer =
            "command --arg arg1 --arg=arg2 --arg arg3-long -x hashes -a -u -l -x others\n'";
        let lines = buffer.split('\n').collect::<Vec<_>>();

        let use_all_patterns = false;
        use crate::textbuf::regexes::parse_pattern_name;
        let named_pat = vec![parse_pattern_name("command-line-args").unwrap()];
        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 5);
        assert_eq!(spans.first().unwrap().text, "arg1");
        assert_eq!(spans.get(1).unwrap().text, "arg2");
        assert_eq!(spans.get(2).unwrap().text, "arg3-long");
        assert_eq!(spans.get(3).unwrap().text, "hashes");
        assert_eq!(spans.get(4).unwrap().text, "others");
    }

    #[test]
    fn zero_length_custom_match_is_ignored() {
        let lines = ["text"];
        let alphabet = Alphabet("abcd".to_string());
        let custom = [CustomPattern::from_str("()").unwrap()];

        // Without the non-empty-match guard, this test would hang because the
        // scanner would repeatedly process the unchanged input chunk.
        let spans = Model::new(&lines, &alphabet, false, &[], &custom, false, false).spans;

        assert!(spans.is_empty());
    }

    #[test]
    fn empty_custom_capture_is_ignored() {
        let lines = ["b"];
        let alphabet = Alphabet("abcd".to_string());
        let custom = [CustomPattern::from_str("(a*)b").unwrap()];

        let spans = Model::new(&lines, &alphabet, false, &[], &custom, false, false).spans;

        assert!(spans.is_empty());
    }

    #[test]
    fn context_sensitive_custom_pattern_is_matched() {
        let lines = ["xfoo"];
        let alphabet = Alphabet("abcd".to_string());
        let custom = [CustomPattern::from_str(r"\B(foo)").unwrap()];

        let spans = Model::new(&lines, &alphabet, false, &[], &custom, false, false).spans;

        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].text, "foo");
        assert_eq!(spans[0].x, 1);
    }

    #[test]
    fn priority_between_regexes() {
        let buffer = "Lorem [link](http://foo.bar) ipsum CUSTOM-52463 lorem ISSUE-123 lorem\nLorem /var/fd70b569/9999.log 52463 lorem\n Lorem 973113 lorem 123e4567-e89b-12d3-a456-426655440000 lorem 8888 lorem\n  https://crates.io/23456/fd70b569 lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let use_all_patterns = true;
        let named_pat = vec![];
        let custom = ["(CUSTOM-[0-9]{4,})", "(ISSUE-[0-9]{3})"]
            .map(|pattern| CustomPattern::from_str(pattern).unwrap());
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 9);
        assert_eq!(spans.first().unwrap().text, "http://foo.bar");
        assert_eq!(spans.get(1).unwrap().text, "CUSTOM-52463");
        assert_eq!(spans.get(2).unwrap().text, "ISSUE-123");
        assert_eq!(spans.get(3).unwrap().text, "/var/fd70b569/9999.log");
        assert_eq!(spans.get(4).unwrap().text, "52463");
        assert_eq!(spans.get(5).unwrap().text, "973113");
        assert_eq!(
            spans.get(6).unwrap().text,
            "123e4567-e89b-12d3-a456-426655440000"
        );
        assert_eq!(spans.get(7).unwrap().text, "8888");
        assert_eq!(
            spans.get(8).unwrap().text,
            "https://crates.io/23456/fd70b569"
        );
    }

    #[test]
    fn match_empty_buffer() {
        let buffer = "";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let alphabet = Alphabet("abcd".to_string());
        let spans = Model::new(&lines, &alphabet, true, &[], &[], false, false).spans;
        assert!(spans.is_empty());
    }

    #[test]
    fn match_no_matching_content() {
        let buffer = "just plain text with nothing to match";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let alphabet = Alphabet("abcd".to_string());
        let spans = Model::new(&lines, &alphabet, true, &[], &[], false, false).spans;
        assert!(spans.is_empty());
    }

    #[test]
    fn span_coordinates() {
        let buffer = "lorem 127.0.0.1 ipsum\n255.255.255.255 dolor";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let alphabet = Alphabet("abcd".to_string());
        let spans = Model::new(&lines, &alphabet, true, &[], &[], false, false).spans;

        // First IP on line 0, starting at column 6
        assert_eq!(spans[0].text, "127.0.0.1");
        assert_eq!(spans[0].x, 6);
        assert_eq!(spans[0].y, 0);

        // Second IP on line 1, starting at column 0
        assert_eq!(spans[1].text, "255.255.255.255");
        assert_eq!(spans[1].x, 0);
        assert_eq!(spans[1].y, 1);
    }

    #[test]
    fn span_coordinates_multiline() {
        let buffer = "aaa https://example.com bbb\nccc\nddd user@test.org eee";
        let lines = buffer.split('\n').collect::<Vec<_>>();
        let alphabet = Alphabet("abcd".to_string());
        let spans = Model::new(&lines, &alphabet, true, &[], &[], false, false).spans;

        let url_span = spans.iter().find(|s| s.pattern == "url").unwrap();
        assert_eq!(url_span.y, 0);
        assert_eq!(url_span.x, 4);

        let email_span = spans.iter().find(|s| s.pattern == "email").unwrap();
        assert_eq!(email_span.y, 2);
        assert_eq!(email_span.x, 4);
    }

    #[test]
    fn named_patterns() {
        let buffer = "Lorem [link](http://foo.bar) ipsum CUSTOM-52463 lorem ISSUE-123 lorem\nLorem /var/fd70b569/9999.log 52463 lorem\n Lorem 973113 lorem 123e4567-e89b-12d3-a456-426655440000 lorem 8888 lorem\n  https://crates.io/23456/fd70b569 lorem";
        let lines = buffer.split('\n').collect::<Vec<_>>();

        let use_all_patterns = false;
        use crate::textbuf::regexes::parse_pattern_name;
        let named_pat = vec![parse_pattern_name("url").unwrap()];

        let custom = vec![];
        let alphabet = Alphabet("abcd".to_string());
        let reverse = false;
        let unique_hint = false;
        let spans = Model::new(
            &lines,
            &alphabet,
            use_all_patterns,
            &named_pat,
            &custom,
            reverse,
            unique_hint,
        )
        .spans;

        assert_eq!(spans.len(), 2);
        assert_eq!(spans.first().unwrap().text, "http://foo.bar");
        assert_eq!(
            spans.get(1).unwrap().text,
            "https://crates.io/23456/fd70b569"
        );
    }
}
