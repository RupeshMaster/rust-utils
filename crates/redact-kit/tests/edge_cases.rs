use rsutil_redact::{Redactor, Secret};

#[test]
fn ignores_empty_and_duplicate_secrets() {
    let mut redactor = Redactor::new();
    redactor.register_secret("");
    redactor.register_secret("token");
    redactor.register_secret("token");
    assert_eq!(redactor.secret_count(), 1);
    assert_eq!(redactor.redact("token and safe"), "[REDACTED] and safe");
}

#[test]
fn debug_output_does_not_expose_secret_or_registered_values() {
    let secret = Secret::new(String::from("private-value"));
    let redactor = Redactor::new().with_secret("registered-value");
    assert!(!format!("{secret:?}").contains("private-value"));
    assert!(!format!("{redactor:?}").contains("registered-value"));
}

#[test]
fn overlapping_secrets_are_redacted_as_one_span() {
    let redactor = Redactor::new().with_secret("abcd").with_secret("cdef");
    assert_eq!(redactor.redact("x abcdef y"), "x [REDACTED] y");

    let redactor = Redactor::new().with_secret("cdef").with_secret("abcd");
    assert_eq!(redactor.redact("x abcdef y"), "x [REDACTED] y");
}

#[test]
fn secrets_that_occur_in_the_marker_do_not_corrupt_it() {
    let redactor = Redactor::new().with_secret("hunter2").with_secret("RED");
    assert_eq!(redactor.redact("pw=hunter2"), "pw=[REDACTED]");

    let redactor = Redactor::new().with_secret("hunter2").with_secret("D");
    assert_eq!(redactor.redact("pw=hunter2 D"), "pw=[REDACTED] [REDACTED]");
}

#[test]
fn redaction_does_not_join_text_into_a_new_match() {
    // Removing "bc" must not make the surrounding "a" and "d" look like "ad".
    let redactor = Redactor::new().with_secret("bc").with_secret("a[");
    assert_eq!(redactor.redact("abcd"), "a[REDACTED]d");
}

#[test]
fn adjacent_and_repeated_secrets_are_all_redacted() {
    let redactor = Redactor::new().with_secret("aa").with_secret("token");
    assert_eq!(redactor.redact("aaa"), "[REDACTED]");
    assert_eq!(redactor.redact("tokentoken"), "[REDACTED][REDACTED]");
    assert_eq!(redactor.redact("token token"), "[REDACTED] [REDACTED]");
    assert_eq!(redactor.redact("no match"), "no match");
    assert_eq!(redactor.redact(""), "");
}

#[test]
fn multibyte_secrets_and_text_are_handled_on_character_boundaries() {
    let redactor = Redactor::new().with_secret("pässwörd").with_secret("秘密");
    assert_eq!(
        redactor.redact("é pässwörd 秘密 ü"),
        "é [REDACTED] [REDACTED] ü"
    );
}

#[test]
fn every_character_of_every_occurrence_is_removed_from_short_inputs() {
    let secrets = ["ab", "ba", "aab", "bbb", "abab"];
    let mut redactor = Redactor::new();
    for secret in secrets {
        redactor.register_secret(secret);
    }

    // Every string over {a, b} of up to ten characters.
    for length in 0..=10_usize {
        for bits in 0..(1_u32 << length) {
            let input: String = (0..length)
                .map(|index| if bits >> index & 1 == 0 { 'a' } else { 'b' })
                .collect();

            let mut covered = vec![false; length];
            for secret in secrets {
                for start in 0..length {
                    if input[start..].starts_with(secret) {
                        covered[start..start + secret.len()].fill(true);
                    }
                }
            }
            let expected: String = input
                .chars()
                .zip(&covered)
                .filter_map(|(character, covered)| (!covered).then_some(character))
                .collect();

            let output = redactor.redact(&input);
            assert_eq!(
                output.replace("[REDACTED]", ""),
                expected,
                "{input:?} became {output:?}"
            );
            assert_eq!(output == input, !covered.contains(&true));
        }
    }
}
