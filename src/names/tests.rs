//! Every constant's number against the two binding headers kept under `bindings/`.
//!
//! The copies are the upstream files, unmodified, so a number here that the header does not carry
//! fails the build rather than surprising a plan's reader. Each table is in the header's order.

use super::{
    ALWAYS_ON_CLOCKS, ALWAYS_ON_RESETS, IMAGE_SIGNAL_PROCESSOR_CLOCKS,
    IMAGE_SIGNAL_PROCESSOR_RESETS, SYSTEM_CLOCKS, SYSTEM_RESETS, SYSTEM_TOP_GROUP_CLOCKS,
    SYSTEM_TOP_GROUP_RESETS, VIDEO_OUTPUT_CLOCKS, VIDEO_OUTPUT_RESETS,
};
use crate::{
    ALWAYS_ON, ClockId, Domain, IMAGE_SIGNAL_PROCESSOR, ResetId, SYSTEM, SYSTEM_TOP_GROUP,
    VIDEO_OUTPUT,
};

const CLOCK_HEADER: &str = include_str!("../../bindings/clock/starfive,jh7110-crg.h");
const RESET_HEADER: &str = include_str!("../../bindings/reset/starfive,jh7110-crg.h");

/// The `#define` lines of a binding header, in file order.
fn definitions(header: &str) -> impl Iterator<Item = (&str, u32)> {
    header.lines().filter_map(|line| {
        let rest = line.trim().strip_prefix("#define ")?;
        let mut fields = rest.split_whitespace();
        let name = fields.next()?;
        let value = fields.next()?.parse().ok()?;
        Some((name, value))
    })
}

/// One domain's clocks: the table is exactly the header's entries for `prefix`, in order, and
/// every number is a clock [`Domain::clock_offset`] answers.
fn check_clocks<D>(domain: &Domain<D>, prefix: &str, table: &[(&str, ClockId<D>)]) {
    let expected: Vec<_> = definitions(CLOCK_HEADER)
        .filter(|(name, _)| name.starts_with(prefix) && !name.ends_with("_END"))
        .collect();
    assert_eq!(
        table.len(),
        expected.len(),
        "{prefix}: the table and the header name a different count"
    );
    for ((name, id), (expected_name, expected_value)) in table.iter().zip(&expected) {
        assert_eq!(
            name, expected_name,
            "{prefix}: the table is out of header order"
        );
        assert_eq!(
            id.index(),
            *expected_value,
            "`{expected_name}` is not the number the header gives"
        );
        assert_eq!(
            domain.clock_offset(*id),
            Some(expected_value * 4),
            "`{expected_name}` does not pass `Domain::clock_offset`"
        );
    }
}

/// One domain's resets: the table is exactly the header's entries for `prefix`, in order, and
/// every number is a reset [`Domain::reset_bit`] answers.
fn check_resets<D>(domain: &Domain<D>, prefix: &str, table: &[(&str, ResetId<D>)]) {
    let expected: Vec<_> = definitions(RESET_HEADER)
        .filter(|(name, _)| name.starts_with(prefix) && !name.ends_with("_END"))
        .collect();
    assert_eq!(
        table.len(),
        expected.len(),
        "{prefix}: the table and the header name a different count"
    );
    for ((name, id), (expected_name, expected_value)) in table.iter().zip(&expected) {
        assert_eq!(
            name, expected_name,
            "{prefix}: the table is out of header order"
        );
        assert_eq!(
            id.index(),
            *expected_value,
            "`{expected_name}` is not the number the header gives"
        );
        let word = (expected_value / 32) * 4;
        let bit = domain
            .reset_bit(*id)
            .unwrap_or_else(|| panic!("`{expected_name}` does not pass `Domain::reset_bit`"));
        assert_eq!(bit.assert_offset, domain.reset_assert_offset() + word);
        assert_eq!(bit.status_offset, domain.reset_status_offset() + word);
        assert_eq!(bit.mask, 1 << (expected_value % 32));
    }
}

#[test]
fn every_named_clock_matches_the_clock_binding() {
    check_clocks(&SYSTEM, "JH7110_SYSCLK_", SYSTEM_CLOCKS);
    check_clocks(&SYSTEM_TOP_GROUP, "JH7110_STGCLK_", SYSTEM_TOP_GROUP_CLOCKS);
    check_clocks(&ALWAYS_ON, "JH7110_AONCLK_", ALWAYS_ON_CLOCKS);
    check_clocks(
        &IMAGE_SIGNAL_PROCESSOR,
        "JH7110_ISPCLK_",
        IMAGE_SIGNAL_PROCESSOR_CLOCKS,
    );
    check_clocks(&VIDEO_OUTPUT, "JH7110_VOUTCLK_", VIDEO_OUTPUT_CLOCKS);
}

#[test]
fn every_named_reset_matches_the_reset_binding() {
    check_resets(&SYSTEM, "JH7110_SYSRST_", SYSTEM_RESETS);
    check_resets(&SYSTEM_TOP_GROUP, "JH7110_STGRST_", SYSTEM_TOP_GROUP_RESETS);
    check_resets(&ALWAYS_ON, "JH7110_AONRST_", ALWAYS_ON_RESETS);
    check_resets(
        &IMAGE_SIGNAL_PROCESSOR,
        "JH7110_ISPRST_",
        IMAGE_SIGNAL_PROCESSOR_RESETS,
    );
    check_resets(&VIDEO_OUTPUT, "JH7110_VOUTRST_", VIDEO_OUTPUT_RESETS);
}
