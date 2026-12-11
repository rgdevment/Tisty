use proptest::prelude::*;

use super::super::Run;
use super::*;

const NAMES: [&str; 4] = ["guard.sh", "fmt.py", "audit", "x"];

fn outcome_of(code: usize) -> Outcome {
    OUTCOMES[code % OUTCOMES.len()]
}

fn rows(calls: &Calls) -> Vec<String> {
    calls
        .iter()
        .map(|call| {
            format!(
                "{:?} {:?} {:?}",
                (
                    &calls.id[call.row()],
                    call.at(),
                    call.hook(),
                    call.agent(),
                    call.event(),
                    call.tool(),
                    call.distro(),
                ),
                (
                    call.version(),
                    call.outcome(),
                    call.code(),
                    call.took_ms(),
                    call.timeout_s(),
                    call.published(),
                ),
                (call.acted(), call.spoke()),
            )
        })
        .collect()
}

#[derive(Debug, Clone)]
struct Sample {
    names: [usize; 6],
    tool: bool,
    distro: bool,
    version: bool,
    seconds: i64,
    nanos: i64,
    outcome: usize,
    code: Option<i32>,
    took: Option<u64>,
    timeout: u32,
    flags: [Option<bool>; 3],
}

fn sample() -> impl Strategy<Value = Sample> {
    (
        (
            prop::array::uniform6(0..NAMES.len()),
            any::<bool>(),
            any::<bool>(),
            any::<bool>(),
            -2_000_000_000i64..2_000_000_000,
            0i64..1_000_000_000,
            0usize..OUTCOMES.len(),
        ),
        (
            prop::option::of(any::<i32>()),
            prop::option::of(any::<u64>()),
            any::<u32>(),
            prop::array::uniform3(prop::option::of(any::<bool>())),
        ),
    )
        .prop_map(
            |(
                (names, tool, distro, version, seconds, nanos, outcome),
                (code, took, timeout, flags),
            )| {
                Sample {
                    names,
                    tool,
                    distro,
                    version,
                    seconds,
                    nanos,
                    outcome,
                    code,
                    took,
                    timeout,
                    flags,
                }
            },
        )
}

fn run_of(sample: &Sample) -> Run {
    let name = |index: usize| NAMES[sample.names[index]];
    let at = jiff::Timestamp::from_nanosecond(
        i128::from(sample.seconds) * 1_000_000_000 + i128::from(sample.nanos),
    )
    .unwrap();
    let mut run = Run::asked(at, name(0), name(1), name(2));
    run.tool = sample.tool.then(|| name(3).to_string());
    run.distro = sample.distro.then(|| name(4).to_string());
    run.version = sample.version.then(|| name(5).to_string());
    run.outcome = outcome_of(sample.outcome);
    run.code = sample.code;
    run.took_ms = sample.took;
    run.timeout_s = sample.timeout;
    run.published = sample.flags[0];
    run.acted = sample.flags[1];
    run.spoke = sample.flags[2];
    run
}

fn calls_of(samples: &[Sample]) -> Calls {
    let runs: Vec<Run> = samples.iter().map(run_of).collect();
    Calls::of(&runs)
}

fn small() -> (Calls, Vec<u8>) {
    let mut first = Run::asked(jiff::Timestamp::UNIX_EPOCH, "h", "h", "h");
    first.outcome = Outcome::Ran;
    let mut second = Run::asked(
        "2026-03-01T10:00:00.5Z".parse().unwrap(),
        "guard.sh",
        "codex",
        "before-tool",
    )
    .with_tool(Some("Bash"));
    second.distro = Some("Ubuntu".to_string());
    second.version = Some("abc".to_string());
    second.code = Some(-3);
    second.took_ms = Some(12);
    second.published = Some(true);
    second.acted = Some(false);
    second.spoke = Some(true);
    let calls = Calls::of(&[first, second]);
    let bytes = written(&calls, 99).unwrap();
    (calls, bytes)
}

fn one_row() -> (Calls, Vec<u8>) {
    let mut run = Run::asked(jiff::Timestamp::UNIX_EPOCH, "h", "h", "h");
    run.outcome = Outcome::Ran;
    run.published = Some(false);
    let calls = Calls::of(&[run]);
    let bytes = written(&calls, 7).unwrap();
    (calls, bytes)
}

fn one_row_offsets(bytes: &[u8]) -> (usize, usize) {
    let hook = 24 + 4 + 1 + 16 + 8 + 4;
    let outcome = hook + 7 * 4;
    let flags = outcome + 1;
    assert_eq!(bytes.len(), flags + 1 + 4 + 8);
    (hook, flags)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn what_is_written_is_read_back_the_same(
        samples in prop::collection::vec(sample(), 0..40),
        covered in any::<u64>(),
    ) {
        let calls = calls_of(&samples);
        let bytes = written(&calls, covered).unwrap();
        let back = read(&bytes, covered).unwrap();
        prop_assert_eq!(back.len(), calls.len());
        prop_assert_eq!(rows(&back), rows(&calls));
    }

    #[test]
    fn a_different_covered_length_reads_nothing(
        samples in prop::collection::vec(sample(), 0..10),
        covered in any::<u64>(),
        other in any::<u64>(),
    ) {
        prop_assume!(covered != other);
        let bytes = written(&calls_of(&samples), covered).unwrap();
        prop_assert!(read(&bytes, other).is_none());
    }
}

#[test]
fn a_small_file_is_read_back_the_same() {
    let (calls, bytes) = small();
    let back = read(&bytes, 99).unwrap();
    assert_eq!(rows(&back), rows(&calls));
    assert_eq!(back.len(), 2);
}

#[test]
fn a_file_with_no_calls_is_read_back_empty() {
    let bytes = written(&Calls::default(), 0).unwrap();
    assert!(read(&bytes, 0).unwrap().is_empty());
    assert!(read(&bytes, 1).is_none());
}

#[test]
fn every_single_byte_truncation_reads_nothing() {
    let (_, bytes) = small();
    for length in 0..bytes.len() {
        assert!(read(&bytes[..length], 99).is_none(), "{length}");
    }
}

#[test]
fn a_byte_more_than_the_file_has_reads_nothing() {
    let (_, mut bytes) = small();
    bytes.push(0);
    assert!(read(&bytes, 99).is_none());
}

#[test]
fn a_wrong_magic_or_format_number_reads_nothing() {
    let (_, bytes) = small();
    let mut magic = bytes.clone();
    magic[0] = b'X';
    assert!(read(&magic, 99).is_none());
    let mut format = bytes.clone();
    format[4] = 2;
    assert!(read(&format, 99).is_none());
}

#[test]
fn a_name_index_out_of_range_reads_nothing() {
    let (_, bytes) = one_row();
    let (hook, _) = one_row_offsets(&bytes);
    assert!(read(&bytes, 7).is_some());
    let mut bad = bytes.clone();
    bad[hook..hook + 4].copy_from_slice(&1u32.to_le_bytes());
    assert!(read(&bad, 7).is_none());
    let mut none_for_a_required_name = bytes.clone();
    none_for_a_required_name[hook..hook + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(read(&none_for_a_required_name, 7).is_none());
    let mut far_tool = bytes.clone();
    let tool = hook + 3 * 4;
    far_tool[tool..tool + 4].copy_from_slice(&9u32.to_le_bytes());
    assert!(read(&far_tool, 7).is_none());
}

#[test]
fn an_outcome_byte_of_eleven_reads_nothing() {
    let (_, bytes) = one_row();
    let (hook, _) = one_row_offsets(&bytes);
    let outcome = hook + 7 * 4;
    let mut last = bytes.clone();
    last[outcome] = 10;
    assert!(read(&last, 7).is_some());
    last[outcome] = 11;
    assert!(read(&last, 7).is_none());
}

#[test]
fn a_flag_pair_of_three_reads_nothing() {
    let (_, bytes) = one_row();
    let (_, flags) = one_row_offsets(&bytes);
    for shift in [2, 4, 6] {
        let mut bad = bytes.clone();
        bad[flags] = bad[flags] & !(3 << shift) | 3 << shift;
        assert!(read(&bad, 7).is_none(), "{shift}");
    }
}

#[test]
fn a_timestamp_out_of_range_reads_nothing() {
    let (_, bytes) = one_row();
    let seconds = 24 + 4 + 1 + 16;
    let mut bad = bytes.clone();
    bad[seconds..seconds + 8].copy_from_slice(&i64::MAX.to_le_bytes());
    assert!(read(&bad, 7).is_none());
}

#[test]
fn an_id_that_is_not_a_canonical_ulid_writes_nothing() {
    let mut run = Run::asked(jiff::Timestamp::UNIX_EPOCH, "h", "h", "h");
    run.id = "x-1".to_string();
    assert!(written(&Calls::of(&[run.clone()]), 1).is_none());
    run.id = ulid::Ulid::generate().to_string().to_lowercase();
    assert!(written(&Calls::of(&[run]), 1).is_none());
}
