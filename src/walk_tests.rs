//! The walks' host tests: each named plan over register files in memory, each refusal at the step
//! it names, and a second walk after a fault is fixed.

use std::vec::Vec;

use super::*;

/// One access to a window, in the order the walk made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    Read(u32),
    Write(u32, u32),
}

use Access::{Read, Write};

/// How many words each mock window holds: past the SYS domain's last status word, `0x314`.
const WINDOW_WORDS: usize = 256;

/// **A register file for one domain's window**, `[u32; 256]`, that records every access and
/// answers a reset's status the way the silicon does: a line whose assert bit is clear reads
/// released on the `release_after_reads`-th read of its status word, or never.
struct Window {
    words: [u32; WINDOW_WORDS],
    log: Vec<Access>,
    reset_assert: u32,
    reset_status: u32,
    reset_words: u32,
    /// Status reads, with the line's assert bit clear, until it reads released; `None` for a line
    /// that never does, as one whose clock is off.
    release_after_reads: Option<u32>,
    /// Clock words whose writes the window drops, as a word with no gate does.
    dropped_offsets: Vec<u32>,
    /// Lines out of reset and not yet reading released: status offset, mask and reads so far.
    pending: Vec<(u32, u32, u32)>,
}

impl Window {
    /// A window of `domain` with every word zero: every clock off, no line held, and every status
    /// bit clear.
    fn new<D>(domain: &Domain<D>) -> Self {
        Window {
            words: [0; WINDOW_WORDS],
            log: Vec::new(),
            reset_assert: domain.reset_assert_offset(),
            reset_status: domain.reset_status_offset(),
            reset_words: domain.reset_count().div_ceil(32),
            release_after_reads: Some(1),
            dropped_offsets: Vec::new(),
            pending: Vec::new(),
        }
    }

    /// The same window with every assert bit set, as the chip leaves a held line.
    fn held<D>(domain: &Domain<D>) -> Self {
        let mut window = Window::new(domain);
        for word in 0..window.reset_words {
            window.words[((window.reset_assert + 4 * word) / 4) as usize] = u32::MAX;
        }
        window
    }

    fn word(&self, offset: u32) -> u32 {
        self.words[(offset / 4) as usize]
    }

    fn set(&mut self, offset: u32, value: u32) {
        self.words[(offset / 4) as usize] = value;
    }

    /// The writes in the log, in order.
    fn writes(&self) -> Vec<(u32, u32)> {
        self.log
            .iter()
            .filter_map(|access| match *access {
                Write(offset, value) => Some((offset, value)),
                Read(_) => None,
            })
            .collect()
    }

    /// How many reads of `offset` the log holds after its last write to any word.
    fn reads_after_last_write(&self, offset: u32) -> usize {
        let last_write = self
            .log
            .iter()
            .rposition(|access| matches!(access, Write(..)))
            .map_or(0, |position| position + 1);
        self.log[last_write..]
            .iter()
            .filter(|&&access| access == Read(offset))
            .count()
    }

    /// Count one read of the status word at `offset` against each line out of reset in it, and
    /// set the status bit of each that has had its reads.
    fn answer_status(&mut self, offset: u32) {
        let Some(word) = offset
            .checked_sub(self.reset_status)
            .map(|bytes| bytes / 4)
            .filter(|&word| word < self.reset_words)
        else {
            return;
        };
        let Some(needed) = self.release_after_reads else {
            return;
        };
        let assert_word = self.word(self.reset_assert + 4 * word);
        for bit in 0..32 {
            let mask = 1 << bit;
            if assert_word & mask != 0 || self.word(offset) & mask != 0 {
                continue;
            }
            let reads = match self
                .pending
                .iter_mut()
                .find(|(status, line, _)| (*status, *line) == (offset, mask))
            {
                Some(entry) => {
                    entry.2 += 1;
                    entry.2
                }
                None => {
                    self.pending.push((offset, mask, 1));
                    1
                }
            };
            if reads >= needed {
                self.set(offset, self.word(offset) | mask);
            }
        }
    }
}

impl<D> RegisterAccess<D> for Window {
    fn read(&mut self, offset: u32) -> u32 {
        self.log.push(Read(offset));
        self.answer_status(offset);
        self.word(offset)
    }

    fn write(&mut self, offset: u32, value: u32) {
        self.log.push(Write(offset, value));
        if !self.dropped_offsets.contains(&offset) {
            self.set(offset, value);
            // A line whose assert bit is set reads asserted: clear its status bit. A line whose
            // bit is clear is released, and `answer_status` sets its status bit after its reads.
            if let Some(word) = offset
                .checked_sub(self.reset_assert)
                .map(|bytes| bytes / 4)
                .filter(|&word| word < self.reset_words)
            {
                let status_offset = self.reset_status + 4 * word;
                self.set(status_offset, self.word(status_offset) & !value);
            }
        }
    }
}

/// **The three windows of the chip**, one register file each, for the walks that span domains.
struct Windows {
    system: Window,
    system_top_group: Window,
    always_on: Window,
}

impl Windows {
    fn held() -> Self {
        Windows {
            system: Window::held(&SYSTEM),
            system_top_group: Window::held(&SYSTEM_TOP_GROUP),
            always_on: Window::held(&ALWAYS_ON),
        }
    }
}

impl RegisterAccess<System> for Windows {
    fn read(&mut self, offset: u32) -> u32 {
        RegisterAccess::<System>::read(&mut self.system, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        RegisterAccess::<System>::write(&mut self.system, offset, value);
    }
}

impl RegisterAccess<SystemTopGroup> for Windows {
    fn read(&mut self, offset: u32) -> u32 {
        RegisterAccess::<SystemTopGroup>::read(&mut self.system_top_group, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        RegisterAccess::<SystemTopGroup>::write(&mut self.system_top_group, offset, value);
    }
}

impl RegisterAccess<AlwaysOn> for Windows {
    fn read(&mut self, offset: u32) -> u32 {
        RegisterAccess::<AlwaysOn>::read(&mut self.always_on, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        RegisterAccess::<AlwaysOn>::write(&mut self.always_on, offset, value);
    }
}

/// The STG window's accesses for one clock at `offset` found off: read, enable, read back.
fn enable_accesses(offset: u32) -> [Access; 3] {
    [Read(offset), Write(offset, CLOCK_ENABLE), Read(offset)]
}

#[test]
fn the_trng_walk_enables_both_clocks_then_releases_its_reset_in_that_order() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    assert_eq!(done.steps_taken(), 3);
    assert!(!done.was_already_up());
    let mut expected = Vec::new();
    expected.extend(enable_accesses(0x3c));
    expected.extend(enable_accesses(0x40));
    expected.extend([Read(0x78), Read(0x74), Write(0x74, !(1 << 3)), Read(0x78)]);
    assert_eq!(window.log, expected);
    assert!(is_deasserted(window.word(0x78), 1 << 3));
}

#[test]
fn the_inter_integrated_circuit_5_walk_touches_its_one_clock_and_its_one_reset_bit() {
    let mut window = Window::held(&SYSTEM);
    let done = bring_up(
        &SYSTEM,
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP,
        &mut window,
        1000,
    )
    .unwrap();
    assert_eq!(done.steps_taken(), 2);
    let mut expected = Vec::from(enable_accesses(0x23c));
    expected.extend([
        Read(0x310),
        Read(0x300),
        Write(0x300, !(1 << 17)),
        Read(0x310),
    ]);
    assert_eq!(window.log, expected);
}

#[test]
fn every_fixed_single_domain_plan_walks_to_its_end_and_leaves_every_step_up() {
    fn walk_all<D>(domain: &Domain<D>, plan: Plan<'_, D>) {
        let mut window = Window::held(domain);
        let done = bring_up(domain, plan, &mut window, 4).unwrap();
        assert_eq!(done.steps_taken(), plan.steps().len());
        for step in plan.steps() {
            match *step {
                Step::EnableClock(clock) => {
                    let word = window.word(domain.clock_offset(clock).unwrap());
                    assert!(ClockWord::from_bits(word).is_enabled());
                }
                Step::DeassertReset(reset) => {
                    let bit = domain.reset_bit(reset).unwrap();
                    assert_eq!(window.word(bit.assert_offset) & bit.mask, 0);
                    assert!(is_deasserted(window.word(bit.status_offset), bit.mask));
                }
                Step::SelectParent { .. } => unreachable!("no fixed plan selects a parent"),
            }
        }
        // Walked again, the device is found up.
        let again = bring_up(domain, plan, &mut window, 4).unwrap();
        assert!(again.was_already_up());
    }
    walk_all(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP);
    walk_all(&SYSTEM, POWER_MANAGEMENT_CHIP_BUS_BRING_UP);
    walk_all(&SYSTEM, SD_IO_BRING_UP[0]);
    walk_all(&SYSTEM, SD_IO_BRING_UP[1]);
    walk_all(&SYSTEM, PCI_EXPRESS_SYSTEM_BRING_UP);
    walk_all(&SYSTEM_TOP_GROUP, PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0]);
    walk_all(&SYSTEM_TOP_GROUP, PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[1]);
    walk_all(&SYSTEM, IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP);
    walk_all(
        &IMAGE_SIGNAL_PROCESSOR,
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP,
    );
    walk_all(&SYSTEM, VIDEO_OUTPUT_SYSTEM_BRING_UP);
    walk_all(&VIDEO_OUTPUT, DISPLAY_CONTROLLER_BRING_UP);
}

/// The reverse of a bring-up plan: each clock gated, each reset asserted, and any parent step
/// dropped, since a teardown leaves a multiplexer as it found it.
fn reverse_of<D>(plan: Plan<'_, D>) -> Vec<TearDownStep<D>> {
    plan.steps()
        .iter()
        .rev()
        .filter_map(|step| match *step {
            Step::EnableClock(clock) => Some(TearDownStep::DisableClock(clock)),
            Step::DeassertReset(reset) => Some(TearDownStep::AssertReset(reset)),
            _ => None,
        })
        .collect()
}

/// One teardown step of each kind, the clock and the reset with the same number.
const EVERY_TEAR_DOWN_KIND: [TearDownStep<System>; 3] = [
    TearDownStep::DisableClock(ClockId::new(3)),
    TearDownStep::AssertReset(ResetId::new(3)),
    TearDownStep::AssertReset(ResetId::new(4)),
];

/// What [`core::hash::Hash`] feeds a hasher.
fn hashed(value: &impl core::hash::Hash) -> u64 {
    use core::hash::Hasher as _;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A clone through [`Clone`] rather than a copy.
fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

#[test]
fn tear_down_steps_and_plans_are_equal_and_hash_alike_only_when_they_agree() {
    for (i, a) in EVERY_TEAR_DOWN_KIND.iter().enumerate() {
        for (j, b) in EVERY_TEAR_DOWN_KIND.iter().enumerate() {
            assert_eq!(cloned(a) == *b, i == j, "{a:?} {b:?}");
            assert_eq!(hashed(a) == hashed(b), i == j, "{a:?} {b:?}");
        }
    }
    assert_eq!(
        std::format!("{:?}", EVERY_TEAR_DOWN_KIND[0]),
        "DisableClock(ClockId(3))"
    );
    assert_eq!(
        std::format!("{:?}", EVERY_TEAR_DOWN_KIND[1]),
        "AssertReset(ResetId(3))"
    );

    let short = TearDownPlan::new(&EVERY_TEAR_DOWN_KIND[..1]);
    let long = TearDownPlan::new(&EVERY_TEAR_DOWN_KIND[..2]);
    let copy = cloned(&short);
    assert!(short == copy && short != long);
    assert_eq!(hashed(&short), hashed(&copy));
    assert_ne!(hashed(&short), hashed(&long));
    assert_eq!(
        std::format!("{short:?}"),
        "TearDownPlan([DisableClock(ClockId(3))])"
    );
    assert_eq!(GMAC0_TEAR_DOWN, cloned(&GMAC0_TEAR_DOWN));
}

#[test]
fn every_fixed_single_domain_tear_down_is_the_reverse_of_its_bring_up() {
    fn assert_reverse<D>(bring_up: Plan<'_, D>, tear_down: TearDownPlan<'_, D>) {
        assert_eq!(reverse_of(bring_up).as_slice(), tear_down.steps());
    }
    assert_reverse(ENTROPY_BRING_UP, ENTROPY_TEAR_DOWN);
    assert_reverse(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP,
        POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN,
    );
    assert_reverse(SD_IO_BRING_UP[0], SD_IO_TEAR_DOWN[0]);
    assert_reverse(SD_IO_BRING_UP[1], SD_IO_TEAR_DOWN[1]);
    assert_reverse(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0],
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[0],
    );
    assert_reverse(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[1],
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[1],
    );
    // The ISP's plan leaves out one step, the network-on-chip reset, which stalls a VisionFive 2.
    let mut isp = reverse_of(IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP);
    isp.retain(|step| {
        *step
            != TearDownStep::AssertReset(
                SYSTEM_RESET_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE,
            )
    });
    assert_eq!(
        isp.as_slice(),
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN.steps()
    );
    assert_reverse(
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP,
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN,
    );
    assert_reverse(VIDEO_OUTPUT_SYSTEM_BRING_UP, VIDEO_OUTPUT_SYSTEM_TEAR_DOWN);
    assert_reverse(DISPLAY_CONTROLLER_BRING_UP, DISPLAY_CONTROLLER_TEAR_DOWN);
    assert_reverse(
        PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP,
        PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_TEAR_DOWN,
    );
    assert_reverse(
        AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP,
        AUDIO_DIRECT_MEMORY_ACCESS_TEAR_DOWN,
    );
    // `gmac1`'s bring-up is its own type; a transmit parent is not undone.
    let gmac1: Vec<Step<System>> = GMAC1_BRING_UP.steps().collect();
    assert_reverse(Plan::new(&gmac1), GMAC1_TEAR_DOWN);
}

#[test]
fn gmac0s_tear_down_is_the_reverse_of_its_bring_up() {
    // The bring-up takes the SYS half first and the always-on half second, so its reverse is the
    // always-on half's reverse followed by the SYS half's.
    let mut always_on = Vec::new();
    let mut system = Vec::new();
    for step in GMAC0_BRING_UP.steps().collect::<Vec<_>>().into_iter().rev() {
        match step {
            Gmac0Step::System(Step::EnableClock(clock)) => {
                system.push(TearDownStep::DisableClock(clock));
            }
            Gmac0Step::AlwaysOn(Step::EnableClock(clock)) => {
                always_on.push(TearDownStep::DisableClock(clock));
            }
            Gmac0Step::AlwaysOn(Step::DeassertReset(reset)) => {
                always_on.push(TearDownStep::AssertReset(reset));
            }
            Gmac0Step::System(Step::DeassertReset(_)) => {
                unreachable!("gmac0 has no SYS reset")
            }
            _ => {}
        }
    }
    assert_eq!(GMAC0_TEAR_DOWN.always_on().steps(), always_on.as_slice());
    assert_eq!(GMAC0_TEAR_DOWN.system().steps(), system.as_slice());
}

#[test]
fn the_trng_walk_brings_up_then_takes_down_in_that_order() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    assert!(is_deasserted(window.word(0x78), 1 << 3));
    let writes_before = window.writes().len();

    let down = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1000).unwrap();
    assert_eq!(down.steps_taken(), 3);
    assert!(!down.was_already_down());
    assert!(!ClockWord::from_bits(window.word(0x3c)).is_enabled());
    assert!(!ClockWord::from_bits(window.word(0x40)).is_enabled());
    assert!(!is_deasserted(window.word(0x78), 1 << 3));
    assert_eq!(
        &window.writes()[writes_before..],
        &[(0x74, u32::MAX), (0x40, 0), (0x3c, 0)]
    );
}

#[test]
fn every_fixed_single_domain_tear_down_walks_to_its_end_and_leaves_every_step_down() {
    fn walk_down<D>(
        domain: &Domain<D>,
        bring_up_plan: Plan<'_, D>,
        tear_down_plan: TearDownPlan<'_, D>,
    ) {
        let mut window = Window::held(domain);
        bring_up(domain, bring_up_plan, &mut window, 4).unwrap();
        let down = tear_down(domain, tear_down_plan, &mut window, 4).unwrap();
        assert_eq!(down.steps_taken(), tear_down_plan.steps().len());
        for step in tear_down_plan.steps() {
            match *step {
                TearDownStep::DisableClock(clock) => {
                    let word = window.word(domain.clock_offset(clock).unwrap());
                    assert!(!ClockWord::from_bits(word).is_enabled());
                }
                TearDownStep::AssertReset(reset) => {
                    let bit = domain.reset_bit(reset).unwrap();
                    assert_eq!(window.word(bit.assert_offset) & bit.mask, bit.mask);
                    assert!(!is_deasserted(window.word(bit.status_offset), bit.mask));
                }
            }
        }
        // Walked again, the device is found down.
        let again = tear_down(domain, tear_down_plan, &mut window, 4).unwrap();
        assert!(again.was_already_down());
    }
    walk_down(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, ENTROPY_TEAR_DOWN);
    walk_down(
        &SYSTEM,
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP,
        POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN,
    );
    walk_down(&SYSTEM, SD_IO_BRING_UP[0], SD_IO_TEAR_DOWN[0]);
    walk_down(&SYSTEM, SD_IO_BRING_UP[1], SD_IO_TEAR_DOWN[1]);
    walk_down(
        &SYSTEM_TOP_GROUP,
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0],
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[0],
    );
    walk_down(
        &SYSTEM_TOP_GROUP,
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[1],
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[1],
    );
    walk_down(
        &SYSTEM,
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP,
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN,
    );
    walk_down(
        &IMAGE_SIGNAL_PROCESSOR,
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP,
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN,
    );
    walk_down(
        &SYSTEM,
        VIDEO_OUTPUT_SYSTEM_BRING_UP,
        VIDEO_OUTPUT_SYSTEM_TEAR_DOWN,
    );
    walk_down(
        &VIDEO_OUTPUT,
        DISPLAY_CONTROLLER_BRING_UP,
        DISPLAY_CONTROLLER_TEAR_DOWN,
    );
    let gmac1: Vec<Step<System>> = GMAC1_BRING_UP.steps().collect();
    walk_down(&SYSTEM, Plan::new(&gmac1), GMAC1_TEAR_DOWN);
    walk_down(
        &SYSTEM,
        PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP,
        PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_TEAR_DOWN,
    );
    walk_down(
        &SYSTEM_TOP_GROUP,
        AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP,
        AUDIO_DIRECT_MEMORY_ACCESS_TEAR_DOWN,
    );
}

#[test]
fn gmac0s_walk_brings_up_then_takes_down_with_every_reset_before_any_gate() {
    let mut windows = Windows::held();
    bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 1000).unwrap();
    let down = tear_down_gmac0(&GMAC0_TEAR_DOWN, &mut windows, 1000).unwrap();
    assert_eq!(down.steps_taken(), 8);
    assert!(!down.was_already_down());
    assert_eq!(
        &windows.always_on.writes()[5..],
        &[
            (0x38, 0xffff_fffe),
            (0x38, u32::MAX),
            (0x14, 0),
            (0x08, 0),
            (0x0c, 0),
        ]
    );
    assert_eq!(
        &windows.system.writes()[3..],
        &[(0x1b4, 0), (0x1bc, 0), (0x1b0, 0)]
    );
    for offset in [0x08, 0x0c, 0x14] {
        assert!(!ClockWord::from_bits(windows.always_on.word(offset)).is_enabled());
    }
    for offset in [0x1b0, 0x1b4, 0x1bc] {
        assert!(!ClockWord::from_bits(windows.system.word(offset)).is_enabled());
    }
    assert_eq!(windows.always_on.word(0x38) & 0b11, 0b11);
    assert!(!is_deasserted(windows.always_on.word(0x3c), 0b11));
    assert!(windows.system_top_group.log.is_empty());
}

#[test]
fn a_device_found_down_is_reported_down() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    let down = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1).unwrap();
    assert_eq!(down.steps_taken(), 3);
    assert!(down.was_already_down());
}

#[test]
fn a_reset_that_never_asserts_stops_the_tear_down_at_its_step() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    window.dropped_offsets.push(0x74);
    let refused = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 3).unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(
        refused.error(),
        &Error::ResetNotAsserted {
            status_word: 1 << 3
        }
    );
    // The reset did not assert, so neither clock was gated.
    assert!(ClockWord::from_bits(window.word(0x3c)).is_enabled());
    assert!(ClockWord::from_bits(window.word(0x40)).is_enabled());
}

#[test]
fn a_gate_that_drops_its_write_stops_the_tear_down_at_its_step() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    window.dropped_offsets.push(0x40);
    let refused = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1000).unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(
        refused.error(),
        &Error::ClockNotDisabled {
            clock_word: CLOCK_ENABLE
        }
    );
    // The reset was asserted, clock 16 kept its write, and clock 15 was not touched.
    assert!(!is_deasserted(window.word(0x78), 1 << 3));
    assert!(ClockWord::from_bits(window.word(0x40)).is_enabled());
    assert!(ClockWord::from_bits(window.word(0x3c)).is_enabled());
}

#[test]
fn a_bound_of_zero_reads_no_status_after_the_assert_and_reports_the_reset_not_asserted() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    let refused = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 0).unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(
        refused.error(),
        &Error::ResetNotAsserted {
            status_word: 1 << 3
        }
    );
    assert_eq!(window.log.last(), Some(&Write(0x74, u32::MAX)));
}

#[test]
fn an_identifier_outside_its_domain_stops_the_tear_down_before_any_access_for_it() {
    let past_reset = [TearDownStep::AssertReset(ResetId::new(
        SYSTEM_TOP_GROUP.reset_count(),
    ))];
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    let refused = tear_down(
        &SYSTEM_TOP_GROUP,
        TearDownPlan::new(&past_reset),
        &mut window,
        1,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(refused.error(), &Error::ResetOutsideDomain { reset: 23 });
    assert!(window.log.is_empty());

    let past_clock = [TearDownStep::DisableClock(ClockId::new(
        SYSTEM_TOP_GROUP.clock_count(),
    ))];
    let refused = tear_down(
        &SYSTEM_TOP_GROUP,
        TearDownPlan::new(&past_clock),
        &mut window,
        1,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(refused.error(), &Error::ClockOutsideDomain { clock: 29 });
    assert!(window.log.is_empty());
}

#[test]
fn a_walk_keeps_every_other_bit_of_the_words_it_writes() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    // Clock 15 carries a divider, and another line of the reset word is already out of reset.
    window.set(0x3c, 0x0000_0005);
    window.set(0x74, !(1 << 9));
    window.set(0x78, 1 << 9);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    assert_eq!(window.word(0x3c), CLOCK_ENABLE | 5);
    assert_eq!(window.word(0x74), !(1 << 9) & !(1 << 3));
    assert_eq!(window.word(0x78), (1 << 9) | (1 << 3));
}

#[test]
fn a_device_found_up_is_reported_up_and_one_found_part_way_is_not() {
    let mut window = Window::new(&SYSTEM_TOP_GROUP);
    window.set(0x3c, CLOCK_ENABLE);
    window.set(0x40, CLOCK_ENABLE);
    window.set(0x78, 1 << 3);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap();
    assert!(done.was_already_up());

    // One clock on and the other off.
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.set(0x3c, CLOCK_ENABLE);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap();
    assert!(!done.was_already_up());

    // Both clocks on and the reset held.
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.set(0x3c, CLOCK_ENABLE);
    window.set(0x40, CLOCK_ENABLE);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap();
    assert!(!done.was_already_up());

    // Both clocks off and the reset released.
    let mut window = Window::new(&SYSTEM_TOP_GROUP);
    window.set(0x78, 1 << 3);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap();
    assert!(!done.was_already_up());
}

#[test]
fn a_plan_of_no_steps_takes_none_and_touches_nothing() {
    let mut window = Window::held(&SYSTEM);
    let done = bring_up(&SYSTEM, Plan::new(&[]), &mut window, 10).unwrap();
    assert_eq!(done.steps_taken(), 0);
    assert!(done.was_already_up());
    assert!(window.log.is_empty());
}

#[test]
fn a_reset_that_releases_on_the_first_read_takes_one_status_read() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.release_after_reads = Some(1);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    assert_eq!(window.reads_after_last_write(0x78), 1);
}

#[test]
fn a_reset_that_releases_on_the_last_read_the_bound_allows_finishes() {
    for maximum_status_reads in [1, 2, 7] {
        let mut window = Window::held(&SYSTEM_TOP_GROUP);
        window.release_after_reads = Some(maximum_status_reads);
        let done = bring_up(
            &SYSTEM_TOP_GROUP,
            ENTROPY_BRING_UP,
            &mut window,
            maximum_status_reads,
        )
        .unwrap();
        assert_eq!(done.steps_taken(), 3);
        assert_eq!(
            window.reads_after_last_write(0x78),
            maximum_status_reads as usize
        );
    }
}

#[test]
fn a_reset_one_read_past_the_bound_stops_the_walk_at_its_step() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.release_after_reads = Some(4);
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 3).unwrap_err();
    assert_eq!(refused.step_index(), 2);
    assert_eq!(
        refused.error(),
        &Error::ResetNotDeasserted { status_word: 0 }
    );
    assert_eq!(window.reads_after_last_write(0x78), 3);
}

#[test]
fn a_reset_that_never_releases_stops_the_trng_walk_at_step_2_after_its_two_clocks() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.release_after_reads = None;
    // Another line of the same status word reads released, and the error carries that word.
    window.set(0x74, !(1 << 5));
    window.set(0x78, 1 << 5);
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap_err();
    assert_eq!(refused.step_index(), 2);
    assert_eq!(
        refused.into_error(),
        Error::ResetNotDeasserted {
            status_word: 1 << 5
        }
    );
    assert_eq!(window.reads_after_last_write(0x78), 1000);
    assert!(ClockWord::from_bits(window.word(0x3c)).is_enabled());
    assert!(ClockWord::from_bits(window.word(0x40)).is_enabled());
}

#[test]
fn a_bound_of_zero_reads_no_status_after_the_write_and_reports_the_reset_not_released() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 0).unwrap_err();
    assert_eq!(refused.step_index(), 2);
    assert_eq!(
        refused.error(),
        &Error::ResetNotDeasserted { status_word: 0 }
    );
    assert_eq!(window.log.last(), Some(&Write(0x74, !(1 << 3))));
}

#[test]
fn a_clock_that_drops_its_write_stops_the_walk_before_the_reset() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.dropped_offsets.push(0x40);
    window.set(0x40, 0x0000_0002);
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(refused.error(), &Error::ClockNotEnabled { clock_word: 2 });
    // The walk wrote clock 15 and clock 16, read clock 16 back, and touched the reset not at all.
    assert_eq!(
        window.writes(),
        [(0x3c, CLOCK_ENABLE), (0x40, CLOCK_ENABLE | 2)]
    );
    assert_eq!(window.log.last(), Some(&Read(0x40)));
}

#[test]
fn another_walk_after_the_fault_is_fixed_takes_the_same_steps_and_finishes() {
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.dropped_offsets.push(0x40);
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap_err();
    assert_eq!(refused.step_index(), 1);

    // The gate starts taking writes. The walk did not gate clock 15 on its way out, and the
    // second walk finds it running and writes it again, which changes nothing.
    window.dropped_offsets.clear();
    window.log.clear();
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000).unwrap();
    assert_eq!(done.steps_taken(), 3);
    assert!(!done.was_already_up());
    assert_eq!(
        window.writes(),
        [
            (0x3c, CLOCK_ENABLE),
            (0x40, CLOCK_ENABLE),
            (0x74, !(1 << 3))
        ]
    );

    // A reset that did not release, once its clock runs, releases on the next walk.
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.release_after_reads = None;
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 5).unwrap_err();
    assert_eq!(refused.step_index(), 2);
    window.release_after_reads = Some(1);
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 5).unwrap();
    assert_eq!(done.steps_taken(), 3);
}

#[test]
fn a_parent_too_wide_stops_the_walk_after_its_read_and_before_any_write() {
    const PLAN: Plan<'static, AlwaysOn> = Plan::new(&[
        Step::EnableClock(ClockId::new(2)),
        Step::SelectParent {
            clock: ClockId::new(5),
            parent: 64,
        },
        Step::EnableClock(ClockId::new(5)),
    ]);
    let mut window = Window::held(&ALWAYS_ON);
    let refused = bring_up(&ALWAYS_ON, PLAN, &mut window, 10).unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(refused.error(), &Error::ParentTooWide { parent: 64 });
    assert_eq!(window.writes(), [(0x08, CLOCK_ENABLE)]);
    assert_eq!(window.log.last(), Some(&Read(0x14)));
}

#[test]
fn a_parent_in_range_replaces_the_field_and_keeps_the_rest() {
    const PLAN: Plan<'static, AlwaysOn> = Plan::new(&[Step::SelectParent {
        clock: ClockId::new(5),
        parent: 63,
    }]);
    let mut window = Window::held(&ALWAYS_ON);
    window.set(0x14, CLOCK_ENABLE | (1 << 24) | 7);
    let done = bring_up(&ALWAYS_ON, PLAN, &mut window, 10).unwrap();
    assert_eq!(done.steps_taken(), 1);
    assert!(!done.was_already_up());
    assert_eq!(window.word(0x14), CLOCK_ENABLE | (63 << 24) | 7);
    assert_eq!(window.log, [Read(0x14), Write(0x14, window.word(0x14))]);
}

#[test]
fn a_parent_already_selected_is_reported_up_and_a_switched_one_is_not() {
    const PLAN: Plan<'static, AlwaysOn> = Plan::new(&[Step::SelectParent {
        clock: ClockId::new(5),
        parent: 1,
    }]);
    let mut window = Window::held(&ALWAYS_ON);
    window.set(0x14, CLOCK_ENABLE | (1 << 24));
    let kept = bring_up(&ALWAYS_ON, PLAN, &mut window, 10).unwrap();
    assert!(kept.was_already_up());
    assert_eq!(window.word(0x14), CLOCK_ENABLE | (1 << 24));

    window.set(0x14, CLOCK_ENABLE);
    let switched = bring_up(&ALWAYS_ON, PLAN, &mut window, 10).unwrap();
    assert!(!switched.was_already_up());
    assert_eq!(window.word(0x14), CLOCK_ENABLE | (1 << 24));
}

#[test]
fn an_identifier_outside_its_domain_stops_the_walk_before_any_access_for_it() {
    let past_clock = [
        Step::EnableClock(ClockId::new(15)),
        Step::EnableClock(ClockId::new(SYSTEM_TOP_GROUP.clock_count())),
    ];
    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    let refused = bring_up(&SYSTEM_TOP_GROUP, Plan::new(&past_clock), &mut window, 1).unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(refused.error(), &Error::ClockOutsideDomain { clock: 29 });
    assert_eq!(window.log.len(), 3);

    let past_parent = [Step::SelectParent {
        clock: ClockId::new(14),
        parent: 0,
    }];
    let mut window = Window::held(&ALWAYS_ON);
    let refused = bring_up(&ALWAYS_ON, Plan::new(&past_parent), &mut window, 1).unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(refused.error(), &Error::ClockOutsideDomain { clock: 14 });
    assert!(window.log.is_empty());

    let past_reset = [Step::DeassertReset(ResetId::new(126))];
    let mut window = Window::held(&SYSTEM);
    let refused = bring_up(&SYSTEM, Plan::new(&past_reset), &mut window, 1).unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(refused.error(), &Error::ResetOutsideDomain { reset: 126 });
    assert!(window.log.is_empty());
}

#[test]
fn gmac0s_walk_takes_its_system_clocks_then_its_always_on_steps() {
    let mut windows = Windows::held();
    let done = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 1000).unwrap();
    assert_eq!(done.steps_taken(), 8);
    assert!(!done.was_already_up());
    assert_eq!(
        windows.system.writes(),
        [
            (0x1b0, CLOCK_ENABLE),
            (0x1bc, CLOCK_ENABLE),
            (0x1b4, CLOCK_ENABLE)
        ]
    );
    assert_eq!(
        windows.always_on.writes(),
        [
            (0x0c, CLOCK_ENABLE),
            (0x08, CLOCK_ENABLE),
            (0x14, CLOCK_ENABLE),
            (0x38, !1),
            (0x38, !0b11)
        ]
    );
    assert!(windows.system_top_group.log.is_empty());
}

#[test]
fn gmac0s_walk_selects_the_transmit_parent_before_it_enables_the_transmit_clock() {
    for (parent, field) in [
        (TransmitParent::ReducedMediaIndependentInterfaceRtx, 1 << 24),
        (TransmitParent::GigabitTransmitSource, 0),
    ] {
        let mut windows = Windows::held();
        windows.always_on.set(0x14, 0x3f << 24);
        let plan = GMAC0_BRING_UP.with_transmit_parent(parent);
        let done = bring_up_gmac0(&plan, &mut windows, 1000).unwrap();
        assert_eq!(done.steps_taken(), 9);
        let writes = windows.always_on.writes();
        assert_eq!(writes[0], (0x14, field));
        assert_eq!(writes[3], (0x14, CLOCK_ENABLE | field));
        assert_eq!(windows.always_on.word(0x14), CLOCK_ENABLE | field);
    }
}

#[test]
fn gmac0s_step_index_counts_across_both_domains() {
    let mut windows = Windows::held();
    windows.always_on.release_after_reads = None;
    let refused = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 3).unwrap_err();
    assert_eq!(refused.step_index(), 6);
    assert!(matches!(refused.error(), Error::ResetNotDeasserted { .. }));

    let mut windows = Windows::held();
    windows.always_on.release_after_reads = None;
    let plan =
        GMAC0_BRING_UP.with_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx);
    let refused = bring_up_gmac0(&plan, &mut windows, 3).unwrap_err();
    assert_eq!(refused.step_index(), 7);

    let mut windows = Windows::held();
    windows.system.dropped_offsets.push(0x1b4);
    let refused = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 3).unwrap_err();
    assert_eq!(refused.step_index(), 2);
    assert_eq!(refused.error(), &Error::ClockNotEnabled { clock_word: 0 });
    assert!(windows.always_on.log.is_empty());

    let mut windows = Windows::held();
    windows.always_on.set(0x3c, 1);
    windows.always_on.release_after_reads = None;
    let refused = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 3).unwrap_err();
    assert_eq!(refused.step_index(), 7);
}

#[test]
fn gmac0_found_up_is_reported_up() {
    let mut windows = Windows::held();
    bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 1).unwrap();
    let again = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 1).unwrap();
    assert!(again.was_already_up());
}

/// `<phandle id>` pairs as a property's bytes.
fn specifiers(pairs: &[(u32, u32)]) -> Vec<u8> {
    pairs
        .iter()
        .flat_map(|&(pointer_handle, id)| {
            let mut bytes = [0; 8];
            bytes[..4].copy_from_slice(&pointer_handle.to_be_bytes());
            bytes[4..].copy_from_slice(&id.to_be_bytes());
            bytes
        })
        .collect()
}

/// The upstream tree's providers: `syscrg` at phandle 1, `stgcrg` at 2, `aoncrg` at 3, the vendor
/// `clkgen` at 4 and `rstgen` at 5, each of one cell; phandle 9 is another provider of one cell,
/// and phandle 13 fails to look up.
fn provider(pointer_handle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, &'static str> {
    if pointer_handle == 13 {
        return Err("pointer_handle 13 is not in the tree");
    }
    if name != b"compatible" {
        return Ok(Some(&[0, 0, 0, 1]));
    }
    Ok(Some(match pointer_handle {
        1 => b"starfive,jh7110-syscrg\0",
        2 => b"starfive,jh7110-stgcrg\0",
        3 => b"starfive,jh7110-aoncrg\0",
        4 => b"starfive,jh7110-clkgen\0",
        5 => b"starfive,jh7110-reset\0",
        _ => b"vendor,another-clock\0",
    }))
}

fn node<'a>(clocks: &'a [u8], resets: &'a [u8]) -> DeviceProperties<'a> {
    DeviceProperties::new()
        .with_clocks(clocks)
        .with_resets(resets)
}

#[test]
fn the_upstream_inter_integrated_circuit_5_node_walks_its_clock_then_its_reset() {
    let (clocks, resets) = (specifiers(&[(1, 143)]), specifiers(&[(1, 81)]));
    let mut windows = Windows::held();
    let done = bring_up_specifiers(
        DeviceSpecifiers::new(node(&clocks, &resets), provider),
        &mut windows,
        10,
    )
    .unwrap();
    assert_eq!(done.steps_taken(), 2);
    assert_eq!(
        windows.system.writes(),
        [(0x23c, CLOCK_ENABLE), (0x300, !(1 << 17))]
    );
}

#[test]
fn the_vendor_trng_node_walks_into_the_system_top_group_window() {
    // The vendor tree's TRNG: `clkgen` clocks 205 and 206, `rstgen` reset 131.
    let (clocks, resets) = (specifiers(&[(4, 205), (4, 206)]), specifiers(&[(5, 131)]));
    let mut windows = Windows::held();
    let done = bring_up_specifiers(
        DeviceSpecifiers::new(node(&clocks, &resets), provider),
        &mut windows,
        10,
    )
    .unwrap();
    assert_eq!(done.steps_taken(), 3);
    assert_eq!(
        windows.system_top_group.writes(),
        [
            (0x3c, CLOCK_ENABLE),
            (0x40, CLOCK_ENABLE),
            (0x74, !(1 << 3))
        ]
    );
    assert!(windows.system.log.is_empty());
    assert!(windows.always_on.log.is_empty());
}

#[test]
fn a_node_spanning_all_three_domains_walks_each_step_in_its_own_window() {
    let clocks = specifiers(&[(3, 2), (1, 143), (2, 15)]);
    let resets = specifiers(&[(3, 1), (2, 3), (1, 81)]);
    let mut windows = Windows::held();
    let done = bring_up_specifiers(
        DeviceSpecifiers::new(node(&clocks, &resets), provider),
        &mut windows,
        10,
    )
    .unwrap();
    assert_eq!(done.steps_taken(), 6);
    assert_eq!(
        windows.always_on.writes(),
        [(0x08, CLOCK_ENABLE), (0x38, !(1 << 1))]
    );
    assert_eq!(
        windows.system.writes(),
        [(0x23c, CLOCK_ENABLE), (0x300, !(1 << 17))]
    );
    assert_eq!(
        windows.system_top_group.writes(),
        [(0x3c, CLOCK_ENABLE), (0x74, !(1 << 3))]
    );
}

#[test]
fn a_specifier_of_another_provider_stops_the_node_walk_at_its_index() {
    let clocks = specifiers(&[(1, 143), (9, 7)]);
    let resets = specifiers(&[(1, 81)]);
    let mut windows = Windows::held();
    let refused = bring_up_specifiers(
        DeviceSpecifiers::new(node(&clocks, &resets), provider),
        &mut windows,
        10,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(
        refused.error(),
        &Error::SpecifierNotAStep { pointer_handle: 9 }
    );
    assert_eq!(windows.system.writes(), [(0x23c, CLOCK_ENABLE)]);

    // A JH7110 number with no register word, the vendor tree's virtual clock 298, is refused the same way.
    let clocks = specifiers(&[(4, 298)]);
    let refused = bring_up_specifiers(
        DeviceSpecifiers::new(DeviceProperties::new().with_clocks(&clocks), provider),
        &mut Windows::held(),
        10,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(
        refused.error(),
        &Error::SpecifierNotAStep { pointer_handle: 4 }
    );
}

#[test]
fn a_failed_lookup_or_a_cut_property_stops_the_node_walk_at_its_index() {
    let clocks = specifiers(&[(1, 143), (13, 0)]);
    let refused = bring_up_specifiers(
        DeviceSpecifiers::new(DeviceProperties::new().with_clocks(&clocks), provider),
        &mut Windows::held(),
        10,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert_eq!(
        refused.error(),
        &Error::Lookup {
            source: "pointer_handle 13 is not in the tree"
        }
    );

    let mut resets = specifiers(&[(1, 81)]);
    resets.truncate(6);
    let clocks = specifiers(&[(1, 143)]);
    let mut windows = Windows::held();
    let refused = bring_up_specifiers(
        DeviceSpecifiers::new(node(&clocks, &resets), provider),
        &mut windows,
        10,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 1);
    assert!(matches!(
        refused.error(),
        Error::PartialSpecifier {
            property: "resets",
            length_bytes: 6,
            ..
        }
    ));
    assert_eq!(windows.system.writes(), [(0x23c, CLOCK_ENABLE)]);
}

#[test]
fn a_node_with_no_specifiers_takes_no_step() {
    let mut windows = Windows::held();
    let done = bring_up_specifiers(
        DeviceSpecifiers::new(DeviceProperties::new(), provider),
        &mut windows,
        10,
    )
    .unwrap();
    assert_eq!(done.steps_taken(), 0);
    assert!(done.was_already_up());
}

#[test]
fn a_node_walk_names_a_clock_without_a_gate_as_not_enabled() {
    // The upstream `gmac0` node names the transmit inverter, always-on clock 6, whose word has no
    // gate; the walk stops there and names the word.
    let clocks = specifiers(&[(3, 6)]);
    let mut windows = Windows::held();
    windows.always_on.dropped_offsets.push(0x18);
    let refused = bring_up_specifiers(
        DeviceSpecifiers::new(DeviceProperties::new().with_clocks(&clocks), provider),
        &mut windows,
        10,
    )
    .unwrap_err();
    assert_eq!(refused.step_index(), 0);
    assert_eq!(refused.error(), &Error::ClockNotEnabled { clock_word: 0 });
}

#[test]
fn each_walk_cause_says_what_held_and_a_walk_error_names_its_step_and_source() {
    use std::error::Error as _;
    use std::string::ToString;

    let cases: [(Error<core::convert::Infallible>, &str); 7] = [
        (
            Error::ClockNotEnabled { clock_word: 2 },
            "the clock word reads 0x00000002 after its enable, with bit 31 clear",
        ),
        (
            Error::ClockNotDisabled {
                clock_word: CLOCK_ENABLE,
            },
            "the clock word reads 0x80000000 after its gate, with bit 31 set",
        ),
        (
            Error::ResetNotDeasserted { status_word: 0x20 },
            "the reset did not read released; its status word last read 0x00000020",
        ),
        (
            Error::ResetNotAsserted { status_word: 0x20 },
            "the reset did not read asserted; its status word last read 0x00000020",
        ),
        (
            Error::ClockOutsideDomain { clock: 29 },
            "clock 29 is past its domain's clocks",
        ),
        (
            Error::ResetOutsideDomain { reset: 23 },
            "reset 23 is past its domain's resets",
        ),
        (
            Error::SpecifierNotAStep { pointer_handle: 9 },
            "the specifier of provider 0x9 names no clock or reset this crate can take",
        ),
    ];
    for (cause, text) in cases {
        assert_eq!(cause.to_string(), text);
    }

    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    window.release_after_reads = None;
    let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the bring-up failed at step 2: the reset did not read released; its status word last \
         read 0x00000000"
    );
    assert_eq!(
        refused.source().map(ToString::to_string),
        Some(refused.error().to_string())
    );

    let mut window = Window::held(&SYSTEM_TOP_GROUP);
    bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1).unwrap();
    window.dropped_offsets.push(0x74);
    let refused = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the teardown stopped at step 0: the reset did not read asserted; its status word last \
         read 0x00000008"
    );
    assert_eq!(
        refused.source().map(ToString::to_string),
        Some(refused.error().to_string())
    );
    assert_eq!(
        refused.into_error(),
        Error::ResetNotAsserted { status_word: 0x08 }
    );
}

/// **Every clock the bindings name that has no gate**, by its binding name: Linux builds each with
/// `JH71X0__DIV`, `__MUX`, `__INV`, `MDIV` or `FDIV` (\[linux-jh7110-isp\], \[linux-jh7110-vout\],
/// and the same macros in its SYS, STG and always-on drivers at that commit). A write to bit 31 of
/// such a word is dropped, so it reads back clear.
const NO_GATE_CLOCKS: &[(&str, &[&str])] = &[
    (
        "JH7110_SYSCLK_",
        &[
            "CPU_ROOT",
            "CPU_CORE",
            "CPU_BUS",
            "GPU_ROOT",
            "PERH_ROOT",
            "BUS_ROOT",
            "NOCSTG_BUS",
            "AXI_CFG0",
            "STG_AXIAHB",
            "APB_BUS",
            "PLL0_DIV2",
            "PLL1_DIV2",
            "PLL2_DIV2",
            "AUDIO_ROOT",
            "MCLK_INNER",
            "MCLK",
            "ISP_2X",
            "ISP_AXI",
            "RTC_TOGGLE",
            "OSC_DIV2",
            "PLL1_DIV4",
            "PLL1_DIV8",
            "DDR_BUS",
            "GPU_CORE",
            "HIFI4_CORE",
            "HIFI4_AXI",
            "VOUT_AXI",
            "VOUT_TOP_MIPIPHY_REF",
            "JPEGC_AXI",
            "VDEC_AXI",
            "VENC_AXI",
            "QSPI_REF_SRC",
            "USB_125M",
            "GMAC_SRC",
            "GMAC1_GTXCLK",
            "GMAC1_RMII_RTX",
            "GMAC1_RX",
            "GMAC1_RX_INV",
            "GMAC1_TX_INV",
            "I2STX0_BCLK_MST_INV",
            "I2STX0_LRCK_MST",
            "I2STX0_BCLK",
            "I2STX0_BCLK_INV",
            "I2STX0_LRCK",
            "I2STX1_BCLK_MST_INV",
            "I2STX1_LRCK_MST",
            "I2STX1_BCLK",
            "I2STX1_BCLK_INV",
            "I2STX1_LRCK",
            "I2SRX_BCLK_MST_INV",
            "I2SRX_LRCK_MST",
            "I2SRX_BCLK",
            "I2SRX_BCLK_INV",
            "I2SRX_LRCK",
            "TDM_TDM",
            "TDM_TDM_INV",
            "JTAG_CERTIFICATION_TRNG",
        ],
    ),
    ("JH7110_STGCLK_", &["USB0_REFCLK"]),
    (
        "JH7110_AONCLK_",
        &[
            "OSC_DIV4",
            "APB_FUNC",
            "GMAC0_RMII_RTX",
            "GMAC0_TX_INV",
            "GMAC0_RX",
            "GMAC0_RX_INV",
            "RTC_INTERNAL",
            "RTC_32K",
        ],
    ),
    (
        "JH7110_ISPCLK_",
        &[
            "DOM4_APB_FUNC",
            "MIPI_RX0_PXL",
            "DVP_INV",
            "M31DPHY_CFG_IN",
            "M31DPHY_REF_IN",
            "M31DPHY_TX_ESC_LAN0",
            "VIN_SYS",
            "VIN_P_AXI_WR",
        ],
    ),
    (
        "JH7110_VOUTCLK_",
        &["APB", "DC8200_PIX", "DSI_SYS", "TX_ESC"],
    ),
];

/// The word offsets of the clocks with no gate under `prefix`, each number read from the vendored
/// binding header so a misspelled name fails rather than drops nothing.
fn no_gate_offsets(prefix: &str) -> Vec<u32> {
    let header = include_str!("../bindings/clock/starfive,jh7110-crg.h");
    let (_, names) = NO_GATE_CLOCKS
        .iter()
        .find(|(domain, _)| *domain == prefix)
        .expect("a domain the table lists");
    names
        .iter()
        .map(|name| {
            let wanted = std::format!("{prefix}{name}");
            let number: u32 = header
                .lines()
                .filter_map(|line| line.trim().strip_prefix("#define "))
                .find_map(|rest| {
                    let mut fields = rest.split_whitespace();
                    (fields.next() == Some(wanted.as_str())).then(|| fields.next())?
                })
                .and_then(|value| value.parse().ok())
                .unwrap_or_else(|| panic!("`{wanted}` is not in the clock header"));
            number * 4
        })
        .collect()
}

/// A held window of `domain` that drops every write to a clock word with no gate.
fn held_without_gates<D>(domain: &Domain<D>, prefix: &str) -> Window {
    let mut window = Window::held(domain);
    window.dropped_offsets = no_gate_offsets(prefix);
    window
}

/// Walks `plan` over a window where every clock with no gate reads back clear, and expects it to
/// finish.
fn walks_without_gates<D>(domain: &Domain<D>, prefix: &str, plan: Plan<'_, D>) {
    let mut window = held_without_gates(domain, prefix);
    if let Err(error) = bring_up(domain, plan, &mut window, 1000) {
        panic!("a {prefix} plan enables a clock with no gate: {error:?}");
    }
}

#[test]
fn no_fixed_plan_enables_a_clock_that_has_no_gate() {
    walks_without_gates(&SYSTEM_TOP_GROUP, "JH7110_STGCLK_", ENTROPY_BRING_UP);
    for plan in PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP {
        walks_without_gates(&SYSTEM_TOP_GROUP, "JH7110_STGCLK_", plan);
    }
    let system = [
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP,
        SD_IO_BRING_UP[0],
        SD_IO_BRING_UP[1],
        PCI_EXPRESS_SYSTEM_BRING_UP,
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP,
        VIDEO_OUTPUT_SYSTEM_BRING_UP,
    ];
    for plan in system {
        walks_without_gates(&SYSTEM, "JH7110_SYSCLK_", plan);
    }
    walks_without_gates(
        &IMAGE_SIGNAL_PROCESSOR,
        "JH7110_ISPCLK_",
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP,
    );
    walks_without_gates(
        &VIDEO_OUTPUT,
        "JH7110_VOUTCLK_",
        DISPLAY_CONTROLLER_BRING_UP,
    );
    let mut windows = Windows {
        system: held_without_gates(&SYSTEM, "JH7110_SYSCLK_"),
        system_top_group: held_without_gates(&SYSTEM_TOP_GROUP, "JH7110_STGCLK_"),
        always_on: held_without_gates(&ALWAYS_ON, "JH7110_AONCLK_"),
    };
    if let Err(error) = bring_up_gmac0(&GMAC0_BRING_UP, &mut windows, 1000) {
        panic!("GMAC0's plan enables a clock with no gate: {error:?}");
    }
}
