//! The crate's host tests: the arithmetic, the plans, the clock word, the device-tree decoders on
//! hand-built property values, and each refusal.

use super::*;

#[test]
fn inter_integrated_circuit_5s_clock_and_reset_land_where_the_manual_puts_them() {
    // The manual's "U5 Clock I2C APB" word at 0x23c (SYS CRG table 144), and the OpenSBI of a
    // VisionFive 2, `0x13020228 + 5 * 4`, for the same gate: two derivations of 0x23c. The reset is
    // the manual's `rstn_u5_i2c_rstn_apb`, bit 17 of the selector at 0x300 (table 193).
    assert_eq!(
        SYSTEM.clock_offset(SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
        Some(0x23c)
    );
    assert_eq!(0x228 + 5 * 4, 0x23c);
    let r = SYSTEM
        .reset_bit(SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS)
        .unwrap();
    assert_eq!(
        (r.assert_offset, r.status_offset, r.mask),
        (0x300, 0x310, 1 << 17)
    );
    // That OpenSBI reads the index from the node name; `i2c@...` gives '@' - '0' = 16,
    // which is clock 138 + 16 = 154, JH7110_SYSCLK_UART4_CORE. Written down because it is
    // why the firmware's own re-enable cannot be relied on.
    assert_eq!(0x228 + (u64::from(b'@' - b'0')) * 4, 4 * 154);
}

#[test]
fn the_system_domains_last_clock_word_does_not_reach_its_reset_words() {
    let last = SYSTEM
        .clock_offset(ClockId::new(SYSTEM.clock_count() - 1))
        .unwrap();
    assert_eq!(last, 0x2f4);
    assert!(last + 4 <= SYSTEM.reset_assert_offset());
    assert_eq!(
        SYSTEM.clock_offset(ClockId::new(SYSTEM.clock_count())),
        None
    );
    assert_eq!(
        SYSTEM.clock_offset(ClockId::new(298)),
        None,
        "the vendor tree's virtual core clock"
    );
    assert_eq!(
        SYSTEM.reset_bit(ResetId::new(125)).unwrap().assert_offset,
        0x2f8 + 12
    );
    assert_eq!(SYSTEM.reset_bit(ResetId::new(126)), None);
}

#[test]
fn the_power_management_chip_plan_ungates_before_it_releases() {
    assert!(matches!(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps()[0],
        Step::EnableClock(_)
    ));
    assert!(matches!(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps()
            [POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps().len() - 1],
        Step::DeassertReset(_)
    ));
}

#[test]
fn a_reset_word_past_the_first_multiplies_the_word_index_by_four() {
    // STG has only 23 resets, so every id this crate ever asks for lands in word 0 and
    // `* 4`/`/ 4` are indistinguishable there. A larger domain (SYS has 126, per this
    // module's own doc comment) is the shape `reset_bit`'s arithmetic is written for, so
    // construct one and ask for id 35, which is word 1.
    let big: Domain<System> = Domain::new(0x10, 0x20, 128, 0);
    assert_eq!(
        (
            big.reset_assert_offset(),
            big.reset_status_offset(),
            big.reset_count(),
            big.clock_count()
        ),
        (0x10, 0x20, 128, 0)
    );
    let r = big.reset_bit(ResetId::new(35)).unwrap();
    assert_eq!(r.assert_offset, 0x10 + 4, "word 1: (35 / 32) * 4 == 4");
    assert_eq!(r.status_offset, 0x20 + 4);
    assert_eq!(r.mask, 1 << 3, "35 % 32 == 3");
}

#[test]
fn the_trng_plan_enables_both_clocks_before_it_touches_the_reset() {
    // OpenBSD's `stfrng_attach` enables both clocks before it deasserts the reset, and this order
    // is a test rather than a comment because a plan that deasserted first would still pass
    // every other host test.
    let reset_at = ENTROPY_BRING_UP
        .steps()
        .iter()
        .position(|s| matches!(s, Step::DeassertReset(_)))
        .expect("the plan must deassert something");
    let clocks = ENTROPY_BRING_UP
        .steps()
        .iter()
        .filter(|s| matches!(s, Step::EnableClock(_)))
        .count();
    assert_eq!(clocks, 2, "hclk and ahb, per OpenBSD's `stfrng_attach`");
    assert_eq!(reset_at, 2, "the reset comes last");
}

#[test]
fn the_two_trees_agree_on_the_identifiers() {
    // The rebase arithmetic from [vendor-ids], written out so a reader can check it rather
    // than take the module header's word for it. If StarFive ever renumbers a group, this is
    // the test that fails.
    const VENDOR_SYSTEM_TOP_GROUP_CLOCK_BASE: u32 = 190; // JH7110_HIFI4_CLK_CORE
    const VENDOR_SECURITY_HCLK: u32 = 205;
    const VENDOR_SECURITY_MISCAHB_CLK: u32 = 206;
    const VENDOR_SYSTEM_TOP_GROUP_RESET_BASE: u32 = 128; // RSTN_U0_STG_SYSCON_PRESETN
    const VENDOR_SECURITY_TOP_HRESETN: u32 = 131;

    assert_eq!(
        VENDOR_SECURITY_HCLK - VENDOR_SYSTEM_TOP_GROUP_CLOCK_BASE,
        SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS.index()
    );
    assert_eq!(
        VENDOR_SECURITY_MISCAHB_CLK - VENDOR_SYSTEM_TOP_GROUP_CLOCK_BASE,
        SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS.index()
    );
    assert_eq!(
        VENDOR_SECURITY_TOP_HRESETN - VENDOR_SYSTEM_TOP_GROUP_RESET_BASE,
        SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS.index()
    );
}

#[test]
fn clock_words_are_one_per_index_and_bounded() {
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(ClockId::new(0)), Some(0x00));
    assert_eq!(
        SYSTEM_TOP_GROUP
            .clock_offset(SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
        Some(0x3c)
    );
    assert_eq!(
        SYSTEM_TOP_GROUP.clock_offset(
            SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS
        ),
        Some(0x40)
    );
    // 29 clocks, so 28 is the last. An identifier from another domain gets nothing rather
    // than an offset that lands somewhere plausible.
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(ClockId::new(28)), Some(0x70));
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(ClockId::new(29)), None);
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(ClockId::new(205)), None); // the vendor number, un-rebased
}

#[test]
fn the_last_clock_word_does_not_reach_the_reset_words() {
    // 0x70 is the last clock word and 0x74 is the assert register. They abut, which means an
    // off-by-one in `clocks` would write an enable bit into a reset word: a stuck-on clock
    // would be the *good* outcome, and resetting the STG matrix mid-boot the bad one.
    let last = SYSTEM_TOP_GROUP
        .clock_offset(ClockId::new(SYSTEM_TOP_GROUP.clock_count() - 1))
        .unwrap();
    assert!(last + 4 <= SYSTEM_TOP_GROUP.reset_assert_offset());
}

#[test]
fn resets_are_thirty_two_to_a_word_and_bounded() {
    let r = SYSTEM_TOP_GROUP
        .reset_bit(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS)
        .unwrap();
    assert_eq!(r.assert_offset, 0x74);
    assert_eq!(r.status_offset, 0x78);
    assert_eq!(r.mask, 1 << 3);
    assert_eq!(
        SYSTEM_TOP_GROUP.reset_bit(ResetId::new(22)).unwrap().mask,
        1 << 22
    );
    assert_eq!(SYSTEM_TOP_GROUP.reset_bit(ResetId::new(23)), None);
    assert_eq!(SYSTEM_TOP_GROUP.reset_bit(ResetId::new(131)), None); // the vendor number, un-rebased
}

#[test]
fn a_set_status_bit_means_out_of_reset() {
    let mask = SYSTEM_TOP_GROUP
        .reset_bit(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS)
        .unwrap()
        .mask;
    assert!(is_deasserted(u32::MAX, mask));
    assert!(!is_deasserted(0, mask));
    assert!(
        !is_deasserted(!mask, mask),
        "every other bit must not count"
    );
}

#[test]
fn an_enabled_clock_reads_its_top_bit_back() {
    assert!(ClockWord::from_bits(CLOCK_ENABLE).is_enabled());
    assert!(ClockWord::from_bits(CLOCK_ENABLE | 0x1234).is_enabled());
    assert!(!ClockWord::from_bits(0x7fff_ffff).is_enabled());
    // Zero is what a gated clock reads: the same value a window with nothing behind it reads,
    // which is why a caller reports `from_tree` and the before and after words, not a verdict.
    assert!(!ClockWord::from_bits(0).is_enabled());
    assert!(!ClockWord::default().is_enabled());
}

#[test]
fn a_clock_word_round_trips_its_bits_and_reads_its_divider() {
    for bits in [0, CLOCK_ENABLE | 0x0300_0008, u32::MAX] {
        assert_eq!(ClockWord::from_bits(bits).to_bits(), bits);
    }
    assert_eq!(
        ClockWord::from_bits(CLOCK_ENABLE | 1 << 24 | 8).divider(),
        8
    );
    assert_eq!(ClockWord::from_bits(u32::MAX).divider(), 0x00ff_ffff);
}

#[test]
fn enabling_a_clock_changes_only_its_top_bit() {
    let word = ClockWord::from_bits(0x0300_0008);
    assert_eq!(word.with_enable(true).to_bits(), CLOCK_ENABLE | 0x0300_0008);
    assert_eq!(word.with_enable(true).with_enable(false), word);
    // Enabling a clock already running leaves it running rather than toggling it off.
    assert_eq!(
        ClockWord::from_bits(u32::MAX).with_enable(true).to_bits(),
        u32::MAX
    );
    assert_eq!(
        ClockWord::from_bits(u32::MAX).with_enable(false).to_bits(),
        !CLOCK_ENABLE
    );
}

#[test]
fn register_names_index_by_name_not_by_position() {
    assert_eq!(name_index(b"sys\0stg\0aon\0", b"stg"), Some(1));
    assert_eq!(
        name_index(b"syscrg\0stgcrg\0aoncrg\0ispcrg\0voutcrg\0", b"stgcrg"),
        Some(1)
    );
    assert_eq!(name_index(b"sys\0aon\0", b"stg"), None);
    // A trailing NUL must not invent an empty fourth entry.
    assert_eq!(name_index(b"sys\0stg\0aon\0", b"aon"), Some(2));
    assert_eq!(name_index(b"", b"stg"), None);
    // An empty entry in the middle still holds its place in the list.
    assert_eq!(name_index(b"sys\0\0stg\0", b"stg"), Some(2));
}

/// `gmac0`'s plan in the order [`Gmac0BringUp::steps`] exports.
fn gmac0_steps(plan: &Gmac0BringUp) -> Vec<Gmac0Step> {
    plan.steps().collect()
}

/// Whether a domain-tagged step releases a reset.
const fn is_reset(step: &Gmac0Step) -> bool {
    matches!(
        step,
        Gmac0Step::System(Step::DeassertReset(_)) | Gmac0Step::AlwaysOn(Step::DeassertReset(_))
    )
}

#[test]
fn gmac0s_plan_ungates_every_clock_before_either_reset_and_leaves_the_parent_to_the_tree() {
    let steps = gmac0_steps(&GMAC0_BRING_UP);
    assert_eq!(steps.len(), 8, "no parent: eight steps");
    // The three SYS clocks come first, then every always-on step.
    assert!(steps[..3].iter().all(|s| matches!(s, Gmac0Step::System(_))));
    assert!(
        steps[3..]
            .iter()
            .all(|s| matches!(s, Gmac0Step::AlwaysOn(_)))
    );
    assert_eq!(
        steps[..3],
        [
            Gmac0Step::System(Step::EnableClock(
                SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE
            )),
            Gmac0Step::System(Step::EnableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT)),
            Gmac0Step::System(Step::EnableClock(
                SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL
            )),
        ],
        "the parent of gtxc before gtxc"
    );
    let first_reset = steps.iter().position(is_reset).unwrap();
    assert_eq!(first_reset, 6);
    assert!(steps[first_reset..].iter().all(is_reset));
    // The board's parent is not the chip's plan: the tree assigns it.
    assert!(!steps.iter().any(|s| matches!(
        s,
        Gmac0Step::System(Step::SelectParent { .. })
            | Gmac0Step::AlwaysOn(Step::SelectParent { .. })
    )));
    assert_eq!(
        steps[5],
        Gmac0Step::AlwaysOn(Step::EnableClock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT))
    );
    let Step::SelectParent { clock, parent } =
        TransmitParent::ReducedMediaIndependentInterfaceRtx.step()
    else {
        panic!("the v1.3B parent is a parent step");
    };
    assert_eq!(clock, ALWAYS_ON_CLOCK_GMAC0_TRANSMIT);
    assert!(ALWAYS_ON.clock_offset(clock).is_some());
    assert_eq!(parent, 1);
    // With a parent, it is the fourth step: after the SYS clocks, before the always-on gates.
    let with_parent =
        GMAC0_BRING_UP.with_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx);
    let steps = gmac0_steps(&with_parent);
    assert_eq!(steps.len(), 9);
    assert_eq!(
        steps[3],
        Gmac0Step::AlwaysOn(TransmitParent::ReducedMediaIndependentInterfaceRtx.step())
    );
    // Every identifier is inside its domain, so no step can be rejected.
    for s in steps {
        match s {
            Gmac0Step::System(Step::EnableClock(i) | Step::SelectParent { clock: i, .. }) => {
                assert!(SYSTEM.clock_offset(i).is_some());
            }
            Gmac0Step::AlwaysOn(Step::EnableClock(i) | Step::SelectParent { clock: i, .. }) => {
                assert!(ALWAYS_ON.clock_offset(i).is_some());
            }
            Gmac0Step::AlwaysOn(Step::DeassertReset(i)) => {
                assert!(ALWAYS_ON.reset_bit(i).is_some());
            }
            other => panic!("gmac0 has no {other:?}"),
        }
    }
}

#[test]
fn the_word_offsets_match_the_vendor_u_boots_own_constants() {
    // The vendor U-Boot writes `AON_CRG_BASE + 0x14` for gmac0's transmit clock and `0x1c` for
    // its receive clock (`jh7110-regs.h`): indices 5 and 7, one word each.
    assert_eq!(
        ALWAYS_ON.clock_offset(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
        Some(0x14)
    );
    assert_eq!(ALWAYS_ON.clock_offset(ClockId::new(7)), Some(0x1c));
    assert_eq!(
        ALWAYS_ON
            .reset_bit(ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS)
            .unwrap()
            .mask,
        1 << 1
    );
    assert_eq!(
        SYSTEM.clock_offset(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT),
        Some(0x1bc)
    );
}

#[test]
fn selecting_a_parent_keeps_the_enable_bit_and_the_divider() {
    let running = ClockWord::from_bits(CLOCK_ENABLE | 0x0000_0008);
    assert_eq!(
        running.with_parent(1).map(ClockWord::to_bits),
        Ok(CLOCK_ENABLE | 1 << 24 | 8)
    );
    assert_eq!(
        ClockWord::from_bits(CLOCK_ENABLE | 1 << 24 | 8).with_parent(0),
        Ok(running)
    );
    assert_eq!(
        running.with_parent(0x3f).map(ClockWord::to_bits),
        Ok(CLOCK_ENABLE | 0x3f << 24 | 8)
    );
}

#[test]
fn the_parent_field_is_the_manuals_six_bits() {
    // The manual's `clk_mux_sel` is bits [24:29] in every multiplexed clock's table, as FreeBSD's
    // `JH7110_MUX_MASK` (0x3f000000). A four-bit mask would refuse parents 16 to 63, and would
    // leave bits 29:28 as found when it selects a lower parent.
    assert_eq!(CLOCK_MULTIPLEXER_MASK, 0x3f00_0000);
    assert_eq!(
        ClockWord::from_bits(0)
            .with_parent(0x20)
            .map(ClockWord::to_bits),
        Ok(1 << 29)
    );
    // Selecting parent 0 clears the whole field, bits 29:24, and leaves bit 30 and below 24 alone.
    assert_eq!(
        ClockWord::from_bits(1 << 30 | 0x3f << 24 | 5)
            .with_parent(0)
            .map(ClockWord::to_bits),
        Ok(1 << 30 | 5)
    );
}

#[test]
fn a_parent_too_wide_for_the_field_is_refused_not_reduced() {
    // Masking 0x41 to the field would give parent 1: a different parent, selected silently.
    for parent in [0x40, 0x41, 0xff, u32::MAX] {
        assert_eq!(
            ClockWord::from_bits(CLOCK_ENABLE).with_parent(parent),
            Err(Error::ParentTooWide { parent })
        );
    }
}

#[test]
fn a_divider_changes_only_the_divider_field_and_a_wider_one_is_refused() {
    let word = ClockWord::from_bits(CLOCK_ENABLE | 1 << 24 | 2);
    assert_eq!(
        word.with_divider(8).map(ClockWord::to_bits),
        Ok(CLOCK_ENABLE | 1 << 24 | 8)
    );
    assert_eq!(
        word.with_divider(0x00ff_ffff).map(ClockWord::divider),
        Ok(0x00ff_ffff)
    );
    for divider in [0x0100_0000, 0x0100_0008, u32::MAX] {
        assert_eq!(
            word.with_divider(divider),
            Err(Error::DividerTooWide { divider })
        );
    }
}

// ===== The rate chain =====

#[test]
fn a_one_based_divider_field_reading_zero_divides_by_one() {
    assert_eq!(one_based_divider(0, 2), 1);
    assert_eq!(one_based_divider(0, 4), 1);
    assert_eq!(one_based_divider(3, 2), 3);
    assert_eq!(one_based_divider(0x1f, 4), 15);
    assert_eq!(one_based_divider(u32::MAX, 31), (1u64 << 31) - 1);
}

#[test]
fn the_oscillator_root_chain_divides_and_the_phase_locked_loop_2_chain_multiplies() {
    // bus_root on osc, every divider at 1: the chain is transparent.
    let oscillator_words = InterIntegratedCircuitClockWords {
        bus_root: 0,
        advanced_extensible_interface_configuration_0: 1,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 1,
        advanced_peripheral_bus_function: 1,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: 0,
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 0,
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&oscillator_words),
        OSCILLATOR_HERTZ
    );

    // bus_root on pll2 in integer mode. The fields are the vendor PLL2 table's 1228.8 MHz row
    // (feedback_divider 768, pre_divider 15, post_divider_1 1, dacpd 1, dsmpd 1, from the pll.c this crate cites),
    // laid into the words at the syscon's offsets: 0x2c carries dsmpd<<16 | dacpd<<15 |
    // feedback_divider<<17, 0x30 carries post_divider_1<<28, 0x34 carries pre_divider. The dividers are field
    // values, not words: the 2-bit fields hold 2 and 2, the 4-bit field 12, so the chain is
    // 1_228_800_000 / 2 / 2 / 12.
    let phase_locked_loop_2_words = InterIntegratedCircuitClockWords {
        bus_root: 1 << 24,
        advanced_extensible_interface_configuration_0: 2,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 2,
        advanced_peripheral_bus_function: 12,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15)
            | (1 << 16)
            | (768 << 17),
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 15,
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&phase_locked_loop_2_words),
        1_228_800_000 / 2 / 2 / 12
    );

    // A zero divider field is treated as divide-by-one rather than a panic, because the words
    // belong to firmware and a print of the computed rate is the transcript's fact.
    let zeros = InterIntegratedCircuitClockWords {
        bus_root: 0,
        advanced_extensible_interface_configuration_0: 0,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 0,
        advanced_peripheral_bus_function: 0,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: 0,
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 0,
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&zeros),
        OSCILLATOR_HERTZ
    );

    // Fractional mode (dacpd 0, dsmpd 0) adds the 24-bit fraction in bits 23:0 of the post-divider
    // word. With a zero fraction it equals the integer rate; with half a unit (1 << 23) it adds half
    // of the oscillator rate before the divider chain: (12_000_000 + 24_000_000 * 768) / 15.
    let fractional_words = InterIntegratedCircuitClockWords {
        bus_root: 1 << 24,
        advanced_extensible_interface_configuration_0: 1,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 1,
        advanced_peripheral_bus_function: 1,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: 768 << 17,
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 15,
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&fractional_words),
        1_228_800_000
    );
    let half_unit = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_post_divider_1_word: 1 << 23,
        ..fractional_words
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&half_unit),
        (12_000_000 + 24_000_000 * 768) / 15
    );
    // A post divider of 2 (bits 29:28 of the same word) divides by the product of both dividers,
    // 15 * 2, so a swapped product or quotient shows here and not above, where it is 1.
    let post_divided = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_post_divider_1_word: (1 << 28) | (1 << 23),
        ..fractional_words
    };
    assert_eq!(
        advanced_extensible_interface_configuration_0_hertz(&post_divided),
        (12_000_000 + 24_000_000 * 768) / 30
    );
    // Fractional mode with a zero feedback divider is the vendor's default, as the integer mode is.
    let fractional_without_feedback = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: 0,
        phase_locked_loop_2_post_divider_1_word: 1 << 23,
        ..fractional_words
    };
    assert_eq!(
        advanced_extensible_interface_configuration_0_hertz(&fractional_without_feedback),
        PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
    );
}

/// **The PLL2 chain's guards and its post-divider**, each on its own. The vendor table's rows all
/// have `post_divider_1` at 0 (divide by one), so the field is exercised here with a 1 (divide by two);
/// and integer mode needs both of dacpd and dsmpd and a nonzero `feedback_divider`, not any one of them.
#[test]
fn the_phase_locked_loop_2_chain_needs_both_mode_bits_and_honors_its_post_divider() {
    let integer = InterIntegratedCircuitClockWords {
        bus_root: 1 << 24,
        advanced_extensible_interface_configuration_0: 1,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 1,
        advanced_peripheral_bus_function: 1,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15)
            | (1 << 16)
            | (768 << 17),
        phase_locked_loop_2_post_divider_1_word: 1 << 28,
        phase_locked_loop_2_pre_divider_word: 15,
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&integer),
        1_228_800_000 / 2
    );
    // dacpd alone is fractional mode, which is the vendor's default rate.
    let dacpd_only = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15) | (768 << 17),
        ..integer
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&dacpd_only),
        PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
    );
    // Integer mode with feedback_divider 0 would be a zero rate; it is the default instead.
    let no_fbdiv = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15) | (1 << 16),
        ..integer
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_hertz(&no_fbdiv),
        PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
    );
}

// The SD/MMC bring-up plans.

#[test]
fn each_sd_input_output_plan_ungates_both_clocks_before_its_reset_and_stays_in_the_system_domain() {
    for plan in SD_IO_BRING_UP {
        let plan = plan.steps();
        assert!(matches!(plan.last(), Some(Step::DeassertReset(_))));
        assert_eq!(plan.len(), 3);
        for s in plan {
            if let Step::EnableClock(i) = *s {
                assert!(SYSTEM.clock_offset(i).is_some());
            } else if let Step::DeassertReset(i) = *s {
                assert!(SYSTEM.reset_bit(i).is_some());
            }
        }
    }
    assert_eq!(
        SYSTEM.clock_offset(SYSTEM_CLOCK_SD_IO_1_SD_CARD),
        Some(0x178)
    );
    let r = SYSTEM
        .reset_bit(SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS)
        .unwrap();
    assert_eq!(
        (r.assert_offset, r.status_offset, r.mask),
        (0x300, 0x310, 1 << 1)
    );
    assert_eq!(ClockWord::from_bits(CLOCK_ENABLE | 8).divider(), 8);
}

/// Words read from a VisionFive 2 (PLL2 `feedback_divider 99 pre_divider 2 post_divider_1 1`, `axi_cfg0` divider 3): 396 MHz
/// into the card clock, so the tree's 50 MHz needs a divider of 8 (49.5 MHz), where the firmware's
/// 2 gives 198 MHz. A card driver that measured its transfer rates saw the 198 MHz clock, not 50.
#[test]
fn the_card_clock_of_a_visionfive_2_comes_to_the_trees_rate_from_below() {
    let words = InterIntegratedCircuitClockWords {
        bus_root: 1 << 24,
        advanced_extensible_interface_configuration_0: 3,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 2,
        advanced_peripheral_bus_function: 4,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15)
            | (1 << 16)
            | (99 << 17),
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 2,
    };
    let parent = advanced_extensible_interface_configuration_0_hertz(&words);
    assert_eq!(parent, 396_000_000);
    assert_eq!(inter_integrated_circuit_5_clock_hertz(&words), 49_500_000);
    let div = sd_card_divider_for(parent, 50_000_000);
    assert_eq!(div, 8);
    assert!(parent / u64::from(div) <= 50_000_000);
    assert_eq!(sd_card_divider_for(parent, 1), MAXIMUM_SD_CARD_DIVIDER);
    assert_eq!(sd_card_divider_for(parent, 1_000_000_000), 1);
    // A parent read as zero (a gated or unreadable chain) still gives a divider the field allows.
    assert_eq!(sd_card_divider_for(0, 50_000_000), 1);
    assert_eq!(
        ClockWord::from_bits(0x8000_0002)
            .with_divider(div)
            .map(ClockWord::to_bits),
        Ok(0x8000_0008)
    );
}

// ===== The device-tree decoders, on hand-built property values =====

/// A big-endian `<phandle id>` list, as a node's `clocks` or `resets` holds it.
fn specifiers(pairs: &[(u32, u32)]) -> Vec<u8> {
    pairs
        .iter()
        .flat_map(|&(pointer_handle, id)| [pointer_handle.to_be_bytes(), id.to_be_bytes()])
        .flatten()
        .collect()
}

/// A tree's providers by phandle: 1 is the upstream tree's `syscrg` (one cell for clocks and
/// resets), 2 the vendor `clkgen` (one clock cell), 3 the vendor `rstgen` (one reset cell), 4 the
/// upstream tree's `aoncrg`, 5 a two-cell provider naming no `compatible`, 6 a one-cell clock
/// provider naming no `compatible`, 7 the upstream tree's `stgcrg`, and 8 a `syscrg` that
/// declares two cells.
#[allow(clippy::unnecessary_wraps)]
fn provider(pointer_handle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, ()> {
    const ONE: &[u8] = &[0, 0, 0, 1];
    const TWO: &[u8] = &[0, 0, 0, 2];
    Ok(match (pointer_handle, name) {
        (1 | 4 | 6 | 7, b"#clock-cells") | (1 | 4 | 7, b"#reset-cells") => Some(ONE),
        (2, b"#clock-cells") | (3, b"#reset-cells") => Some(ONE),
        (5 | 8, b"#clock-cells" | b"#reset-cells") => Some(TWO),
        (1 | 8, b"compatible") => Some(b"starfive,jh7110-syscrg\0"),
        (2, b"compatible") => Some(b"starfive,jh7110-clkgen\0"),
        (3, b"compatible") => Some(b"starfive,jh7110-reset\0"),
        (4, b"compatible") => Some(b"starfive,jh7110-aoncrg\0"),
        (7, b"compatible") => Some(b"starfive,jh7110-stgcrg\0"),
        _ => None,
    })
}

/// A node's `clocks` and `resets`, as [`DeviceSpecifiers::new`] takes them.
fn properties<'a>(clocks: Option<&'a [u8]>, resets: Option<&'a [u8]>) -> DeviceProperties<'a> {
    let mut properties = DeviceProperties::new();
    if let Some(clocks) = clocks {
        properties = properties.with_clocks(clocks);
    }
    if let Some(resets) = resets {
        properties = properties.with_resets(resets);
    }
    properties
}

/// Every item of a node's specifiers, collected.
fn walk<'a, E>(
    clocks: &'a [u8],
    resets: &'a [u8],
    provider: impl FnMut(u32, &[u8]) -> Result<Option<&'static [u8]>, E>,
) -> Vec<Result<DeviceSpecifier<'a>, Error<E>>> {
    DeviceSpecifiers::new(properties(Some(clocks), Some(resets)), provider).collect()
}

/// A SYS step, tagged.
const fn sys(step: Step<System>) -> Result<DeviceSpecifier<'static>, Error<()>> {
    Ok(DeviceSpecifier::System(step))
}

#[test]
fn a_vendor_shaped_node_surfaces_the_virtual_clock_and_keeps_its_one_gate_and_one_reset() {
    // The vendor tree names clock 298 first, a divide-by-one child of 143 with no register:
    // writing "word 298" would be a store past every clock and reset word, so it is not a step.
    let clocks = specifiers(&[(2, 298), (2, 143)]);
    let resets = specifiers(&[(3, 81)]);
    assert_eq!(
        walk(&clocks, &resets, provider),
        [
            Ok(DeviceSpecifier::Other {
                pointer_handle: 2,
                cells: &298_u32.to_be_bytes(),
            }),
            sys(POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps()[0]),
            sys(POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps()[1]),
        ]
    );
}

#[test]
fn an_upstream_shaped_node_gives_the_same_steps_through_the_system_clock_and_reset_generator() {
    let clocks = specifiers(&[(1, 143)]);
    let resets = specifiers(&[(1, 81)]);
    assert_eq!(
        walk(&clocks, &resets, provider),
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP
            .steps()
            .iter()
            .map(|&s| sys(s))
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_vendor_numbering_splits_into_the_three_domains_at_their_group_starts() {
    // Clocks: SYS 0..190, STG 190..219 (`JH7110_HIFI4_CLK_CORE` first), always-on 219..233
    // (`JH7110_OSC_DIV4` first). Resets: SYS 0..126, STG 128..151
    // (`RSTN_U0_STG_SYSCON_PRESETN` first), always-on 160..168 (`RSTN_U0_DW_GMAC5_AXI64_AXI`
    // first). The gaps between the groups, and every number past them, are no step.
    let clocks = specifiers(&[
        (2, 189),
        (2, 190),
        (2, 205),
        (2, 218),
        (2, 219),
        (2, 224),
        (2, 232),
        (2, 233),
    ]);
    let resets = specifiers(&[
        (3, 125),
        (3, 126),
        (3, 128),
        (3, 131),
        (3, 150),
        (3, 151),
        (3, 160),
        (3, 167),
        (3, 168),
    ]);
    let other = |cells: &'static [u8]| {
        Ok(DeviceSpecifier::Other {
            pointer_handle: 2,
            cells,
        })
    };
    let other_reset = |cells: &'static [u8]| {
        Ok(DeviceSpecifier::Other {
            pointer_handle: 3,
            cells,
        })
    };
    let stg_clock = |i| {
        Ok(DeviceSpecifier::SystemTopGroup(Step::EnableClock(
            ClockId::new(i),
        )))
    };
    let aon_clock = |i| {
        Ok(DeviceSpecifier::AlwaysOn(Step::EnableClock(ClockId::new(
            i,
        ))))
    };
    let stg_reset = |i| {
        Ok(DeviceSpecifier::SystemTopGroup(Step::DeassertReset(
            ResetId::new(i),
        )))
    };
    let aon_reset = |i| {
        Ok(DeviceSpecifier::AlwaysOn(Step::DeassertReset(
            ResetId::new(i),
        )))
    };
    assert_eq!(
        walk(&clocks, &resets, provider),
        [
            sys(Step::EnableClock(ClockId::new(189))),
            stg_clock(0),
            stg_clock(SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS.index()),
            stg_clock(28),
            aon_clock(0),
            aon_clock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT.index()),
            aon_clock(13),
            other(&[0, 0, 0, 233]),
            sys(Step::DeassertReset(ResetId::new(125))),
            other_reset(&[0, 0, 0, 126]),
            stg_reset(0),
            stg_reset(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS.index()),
            stg_reset(22),
            other_reset(&[0, 0, 0, 151]),
            aon_reset(ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE.index()),
            aon_reset(7),
            other_reset(&[0, 0, 0, 168]),
        ]
    );
}

#[test]
fn foreign_specifiers_are_surfaced_with_their_cells_and_not_dropped() {
    // A two-cell provider of no known kind, a one-cell one, an always-on clock, and a SYS
    // number past the domain's bounds: each comes back, and the walk goes on past it.
    let mut clocks = specifiers(&[(5, 7)]);
    clocks.extend_from_slice(&9_u32.to_be_bytes());
    clocks.extend(specifiers(&[(6, 3), (4, 3), (1, 190), (1, 143)]));
    let resets = specifiers(&[(1, 126), (4, 1)]);
    assert_eq!(
        walk(&clocks, &resets, provider),
        [
            Ok(DeviceSpecifier::Other {
                pointer_handle: 5,
                cells: &[0, 0, 0, 7, 0, 0, 0, 9],
            }),
            Ok(DeviceSpecifier::Other {
                pointer_handle: 6,
                cells: &[0, 0, 0, 3],
            }),
            Ok(DeviceSpecifier::AlwaysOn(Step::EnableClock(
                ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE
            ))),
            Ok(DeviceSpecifier::Other {
                pointer_handle: 1,
                cells: &[0, 0, 0, 190],
            }),
            sys(Step::EnableClock(
                SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS
            )),
            Ok(DeviceSpecifier::Other {
                pointer_handle: 1,
                cells: &[0, 0, 0, 126],
            }),
            Ok(DeviceSpecifier::AlwaysOn(Step::DeassertReset(
                ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS
            ))),
        ]
    );
}

#[test]
fn the_upstream_gmac0_node_yields_what_it_names_and_not_the_plan() {
    // The upstream tree's `gmac0` (`jh7110.dtsi`): `stmmaceth`, `pclk`, `ptp_ref`, `tx` and `gtx`
    // are aoncrg 3, aoncrg 2, syscrg 109, aoncrg 6 (`JH7110_AONCLK_GMAC0_TX_INV`) and syscrg 111;
    // its resets are aoncrg 0 and 1.
    let clocks = specifiers(&[(4, 3), (4, 2), (1, 109), (4, 6), (1, 111)]);
    let resets = specifiers(&[(4, 0), (4, 1)]);
    let aon = |step| Ok(DeviceSpecifier::AlwaysOn(step));
    let items = walk(&clocks, &resets, provider);
    assert_eq!(
        items,
        [
            aon(Step::EnableClock(
                ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE
            )),
            aon(Step::EnableClock(
                ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS
            )),
            sys(Step::EnableClock(
                SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL
            )),
            // The inverter's word has no gate: a caller acting on this sets a bit that is not
            // one, and the transmit gate (5) and the parent of `gtxc` (108) are never named.
            aon(Step::EnableClock(ClockId::new(6))),
            sys(Step::EnableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT)),
            aon(Step::DeassertReset(
                ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE
            )),
            aon(Step::DeassertReset(
                ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS
            )),
        ]
    );
    let enables_transmit = Ok(DeviceSpecifier::AlwaysOn(Step::EnableClock(
        ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
    )));
    let enables_source = sys(Step::EnableClock(
        SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE,
    ));
    assert!(!items.contains(&enables_transmit) && !items.contains(&enables_source));
    // The fixed plan names both.
    let plan = gmac0_steps(&GMAC0_BRING_UP);
    assert!(plan.contains(&Gmac0Step::AlwaysOn(Step::EnableClock(
        ALWAYS_ON_CLOCK_GMAC0_TRANSMIT
    ))));
    assert!(plan.contains(&Gmac0Step::System(Step::EnableClock(
        SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE
    ))));
}

#[test]
fn a_foreign_provider_of_zero_cells_is_surfaced_with_no_cells() {
    let zero_cells = |pointer_handle: u32, name: &[u8]| -> Result<Option<&'static [u8]>, ()> {
        match (pointer_handle, name) {
            (9, b"#clock-cells") => Ok(Some(&[0, 0, 0, 0])),
            (9, _) => Ok(None),
            _ => provider(pointer_handle, name),
        }
    };
    let mut clocks = 9_u32.to_be_bytes().to_vec();
    clocks.extend(specifiers(&[(1, 143)]));
    assert_eq!(
        walk(&clocks, &[], zero_cells),
        [
            Ok(DeviceSpecifier::Other {
                pointer_handle: 9,
                cells: &[],
            }),
            sys(Step::EnableClock(
                SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS
            )),
        ]
    );
}

#[test]
fn a_cell_count_that_is_not_one_word_is_unreadable() {
    for answer in [&[0, 0, 1][..], &[0, 0, 0, 0, 1][..], &[][..]] {
        let short = |_: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
            Ok(match name {
                b"#clock-cells" => Some(answer),
                _ => None,
            })
        };
        let clocks = specifiers(&[(9, 1)]);
        assert_eq!(
            walk(&clocks, &[], short),
            [Err(Error::ProviderCellsUnreadable {
                property: "clocks",
                pointer_handle: 9,
            })],
            "{answer:?}"
        );
    }
}

#[test]
fn a_foreign_provider_declaring_more_cells_than_the_property_holds_is_a_partial_specifier() {
    let huge = |_: u32, name: &[u8]| -> Result<Option<&'static [u8]>, ()> {
        Ok(match name {
            b"#clock-cells" => Some(&[0xff, 0xff, 0xff, 0xff]),
            _ => None,
        })
    };
    let clocks = specifiers(&[(9, 1)]);
    assert_eq!(
        walk(&clocks, &[], huge),
        [Err(Error::PartialSpecifier {
            property: "clocks",
            length_bytes: 8,
        })]
    );
}

#[test]
fn a_lookup_error_on_the_compatible_reaches_the_caller() {
    let failing = |_: u32, name: &[u8]| -> Result<Option<&'static [u8]>, u8> {
        match name {
            b"compatible" => Err(3),
            _ => Ok(Some(&[0, 0, 0, 1])),
        }
    };
    let clocks = specifiers(&[(1, 143), (1, 144)]);
    assert_eq!(
        walk(&clocks, &[], failing),
        [Err(Error::Lookup { source: 3 })]
    );
}

#[test]
fn validate_finds_an_error_in_the_resets_after_clean_clocks() {
    let clocks = specifiers(&[(1, 143), (4, 3)]);
    let mut resets = specifiers(&[(1, 81)]);
    resets.extend_from_slice(&[0, 0]);
    let specifiers = DeviceSpecifiers::new(properties(Some(&clocks), Some(&resets)), provider);
    assert_eq!(
        specifiers.validate(),
        Err(Error::PartialSpecifier {
            property: "resets",
            length_bytes: 10,
        })
    );
    assert_eq!(specifiers.count(), 4, "two clocks, one reset, one error");
}

#[test]
fn the_size_hint_bounds_the_walk_and_the_iterator_stays_ended() {
    // Each specifier takes four bytes at least, and an error ends the walk.
    let mut clocks = specifiers(&[(1, 143)]);
    clocks.extend_from_slice(&[0, 0, 0, 1, 0]);
    let resets = specifiers(&[(1, 81)]);
    let mut specifiers = DeviceSpecifiers::new(properties(Some(&clocks), Some(&resets)), provider);
    assert_eq!(specifiers.size_hint(), (1, Some(6)));
    let mut items = 0;
    while let Some(item) = specifiers.next() {
        items += 1;
        let (lower, upper) = specifiers.size_hint();
        assert!(lower <= upper.unwrap());
        if item.is_err() {
            assert_eq!(specifiers.size_hint(), (0, Some(0)));
        }
    }
    assert_eq!(items, 2, "one clock, then the partial specifier");
    assert_eq!(specifiers.next(), None);
    assert_eq!(specifiers.next(), None);
    fn fused<I: core::iter::FusedIterator>(_: &I) {}
    fused(&specifiers);
    let empty = DeviceSpecifiers::new(DeviceProperties::default(), provider);
    assert_eq!(empty.size_hint(), (0, Some(0)));
}

#[test]
fn a_node_with_nine_steps_yields_all_nine() {
    // The PCI Express root port 0 of the upstream tree: three STG clocks and six STG resets,
    // more than any fixed array of four steps held.
    let clocks = specifiers(&[(7, 10), (7, 8), (7, 9)]);
    let resets = specifiers(&[(7, 11), (7, 12), (7, 13), (7, 14), (7, 15), (7, 16)]);
    let specifiers = DeviceSpecifiers::new(properties(Some(&clocks), Some(&resets)), provider);
    assert_eq!(specifiers.validate(), Ok(()));
    let steps: Vec<_> = specifiers
        .map(|item| match item {
            Ok(DeviceSpecifier::SystemTopGroup(step)) => step,
            other => panic!("not an STG step: {other:?}"),
        })
        .collect();
    assert_eq!(steps, PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0].steps());
}

#[test]
fn validate_refuses_a_malformed_trailing_specifier_before_any_step_is_acted_on() {
    // Four good clocks, then a fifth through a `syscrg` declaring two cells.
    let mut clocks = specifiers(&[(1, 1), (1, 2), (1, 3), (1, 4)]);
    clocks.extend(specifiers(&[(8, 5)]));
    clocks.extend_from_slice(&6_u32.to_be_bytes());
    let resets = specifiers(&[(1, 6)]);
    let specifiers = DeviceSpecifiers::new(properties(Some(&clocks), Some(&resets)), provider);
    let mut acted = 0;
    let refused = specifiers.validate().map(|()| {
        for item in specifiers.clone() {
            item.unwrap();
            acted += 1;
        }
    });
    assert_eq!(
        refused,
        Err(Error::ProviderNotOneCell {
            property: "clocks",
            pointer_handle: 8,
        })
    );
    assert_eq!(acted, 0, "nothing was acted on");
    // Walked directly, the four good steps come first and the iterator ends at the error.
    let items: Vec<_> = specifiers.collect();
    assert_eq!(items.len(), 5);
    assert!(items[..4].iter().all(Result::is_ok));
    assert!(items[4].is_err());
}

#[test]
fn a_partial_specifier_is_refused_and_ends_the_walk() {
    // A tail too short for a phandle, then one with a phandle and no cell.
    let mut short = specifiers(&[(1, 81)]);
    short.extend_from_slice(&[0, 0, 0]);
    let whole = specifiers(&[(1, 143)]);
    assert_eq!(
        walk(&whole, &short, provider),
        [
            sys(Step::EnableClock(
                SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS
            )),
            sys(Step::DeassertReset(
                SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS
            )),
            Err(Error::PartialSpecifier {
                property: "resets",
                length_bytes: 11,
            }),
        ]
    );
    let mut lookups = 0;
    let counting = |pointer_handle: u32, name: &[u8]| {
        lookups += 1;
        provider(pointer_handle, name)
    };
    assert_eq!(
        walk(&short[..4], &[], counting),
        [Err(Error::PartialSpecifier {
            property: "clocks",
            length_bytes: 4,
        })]
    );
    assert_eq!(
        lookups, 2,
        "only the cell count and the compatible were asked for"
    );
    assert_eq!(walk(&[], &[], provider), []);
    assert_eq!(
        DeviceSpecifiers::new(DeviceProperties::default(), provider).count(),
        0
    );
}

#[test]
fn a_provider_without_a_readable_cell_count_or_with_two_cells_is_refused() {
    // A provider without the property (the clock generator asked for `#reset-cells`) and one the
    // lookup does not know make the stride unknown; a JH7110 provider of two cells is refused
    // although its stride is known, since its numbers would not be this crate's.
    for (clocks, resets, error) in [
        (
            vec![],
            vec![(1, 81), (2, 81)],
            Error::ProviderCellsUnreadable {
                property: "resets",
                pointer_handle: 2,
            },
        ),
        (
            vec![],
            vec![(6, 81)],
            Error::ProviderCellsUnreadable {
                property: "resets",
                pointer_handle: 6,
            },
        ),
        (
            vec![(0x99, 1)],
            vec![],
            Error::ProviderCellsUnreadable {
                property: "clocks",
                pointer_handle: 0x99,
            },
        ),
        (
            vec![(8, 1), (0, 0)],
            vec![],
            Error::ProviderNotOneCell {
                property: "clocks",
                pointer_handle: 8,
            },
        ),
    ] {
        let clocks = specifiers(&clocks);
        let resets = specifiers(&resets);
        let items = walk(&clocks, &resets, provider);
        assert_eq!(items.last(), Some(&Err(error)), "{error:?}");
        assert_eq!(
            DeviceSpecifiers::new(properties(Some(&clocks), Some(&resets)), provider).validate(),
            Err(error)
        );
    }
}

#[test]
fn a_provider_error_stops_the_walk_and_reaches_the_caller() {
    let failing = |_: u32, _: &[u8]| -> Result<Option<&'static [u8]>, u8> { Err(7) };
    let clocks = specifiers(&[(1, 143), (1, 144)]);
    assert_eq!(
        walk(&clocks, &[], failing),
        [Err(Error::Lookup { source: 7 })]
    );
}

#[test]
fn clocks_come_before_resets_in_the_order_the_node_gives_them() {
    let clocks = specifiers(&[(2, 123), (1, 122)]);
    let resets = specifiers(&[(3, 110), (1, 109)]);
    assert_eq!(
        walk(&clocks, &resets, provider),
        [
            sys(Step::EnableClock(ClockId::new(123))),
            sys(Step::EnableClock(ClockId::new(122))),
            sys(Step::DeassertReset(ResetId::new(110))),
            sys(Step::DeassertReset(ResetId::new(109))),
        ]
    );
}

/// A `reg` entry.
const fn region(base_physical_address: u64, size_bytes: u64) -> PhysicalRegion {
    PhysicalRegion {
        base_physical_address,
        size_bytes,
    }
}

#[test]
fn a_single_window_node_answers_with_its_one_register_property() {
    let found = SYSTEM_TOP_GROUP_WINDOW
        .locate(
            &SYSTEM_TOP_GROUP_WINDOW.spellings()[0],
            &[region(0x1023_0000, 0x1_0000)],
            None,
        )
        .unwrap();
    assert_eq!(
        found,
        WindowLocation {
            base_physical_address: 0x1023_0000,
            size_bytes: 0x1_0000,
            from_tree: true,
            compatible: Some(COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR),
            domain: PhantomData,
        }
    );
    assert_eq!(
        SYSTEM_TOP_GROUP_WINDOW.locate(&SYSTEM_TOP_GROUP_WINDOW.spellings()[0], &[], None),
        Err(Error::RegisterEntriesAbsent)
    );
}

#[test]
fn a_vendor_node_window_is_found_by_name_not_position() {
    // `reg[0]` is the SYS window: a driver that took it would enable clock 15 of the wrong
    // controller.
    let regions = [
        region(SYSTEM_BASE_PHYSICAL_ADDRESS, SYSTEM_SIZE_BYTES),
        region(
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            SYSTEM_TOP_GROUP_SIZE_BYTES,
        ),
        region(ALWAYS_ON_BASE_PHYSICAL_ADDRESS, ALWAYS_ON_SIZE_BYTES),
    ];
    let names: &[u8] = b"sys\0stg\0aon\0";
    let system_top_group = SYSTEM_TOP_GROUP_WINDOW
        .locate(
            &SYSTEM_TOP_GROUP_WINDOW.spellings()[1],
            &regions,
            Some(names),
        )
        .unwrap();
    assert_eq!(
        (
            system_top_group.base_physical_address(),
            system_top_group.compatible()
        ),
        (
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_CLOCK_GENERATOR)
        )
    );
    let always_on = ALWAYS_ON_WINDOW
        .locate(&ALWAYS_ON_WINDOW.spellings()[1], &regions, Some(names))
        .unwrap();
    assert_eq!(
        (always_on.base_physical_address(), always_on.size_bytes()),
        (ALWAYS_ON_BASE_PHYSICAL_ADDRESS, ALWAYS_ON_SIZE_BYTES)
    );
    let system = SYSTEM_WINDOW
        .locate(&SYSTEM_WINDOW.spellings()[1], &regions, Some(names))
        .unwrap();
    assert_eq!(system.base_physical_address(), SYSTEM_BASE_PHYSICAL_ADDRESS);
    let reset_window = SYSTEM_TOP_GROUP_WINDOW
        .locate(
            &SYSTEM_TOP_GROUP_WINDOW.spellings()[2],
            &regions,
            Some(b"syscrg\0stgcrg\0aoncrg\0"),
        )
        .unwrap();
    assert_eq!(
        (
            reset_window.base_physical_address(),
            reset_window.compatible()
        ),
        (
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_RESET_GENERATOR)
        )
    );
}

#[test]
fn a_multi_window_node_refuses_rather_than_guesses() {
    let regions = [
        region(SYSTEM_BASE_PHYSICAL_ADDRESS, SYSTEM_SIZE_BYTES),
        region(
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            SYSTEM_TOP_GROUP_SIZE_BYTES,
        ),
    ];
    let vendor = &SYSTEM_TOP_GROUP_WINDOW.spellings()[1];
    // No `reg-names`, and `reg-names` without the entry.
    assert_eq!(
        SYSTEM_TOP_GROUP_WINDOW.locate(vendor, &regions, None),
        Err(Error::RegisterNamesAbsent)
    );
    assert_eq!(
        SYSTEM_TOP_GROUP_WINDOW.locate(vendor, &regions, Some(b"sys\0aon\0")),
        Err(Error::RegisterNameNotFound)
    );
    // "stg" names index 2 of a two-entry `reg`: one past the end, never read.
    assert_eq!(
        SYSTEM_TOP_GROUP_WINDOW.locate(vendor, &regions, Some(b"sys\0aon\0stg\0")),
        Err(Error::RegisterNamePastEntries {
            index: 2,
            entry_count: 2,
        })
    );
    // No `reg` at all is refused whatever `reg-names` says.
    assert_eq!(
        SYSTEM_TOP_GROUP_WINDOW.locate(vendor, &[], Some(b"stg\0")),
        Err(Error::RegisterEntriesAbsent)
    );
}

#[test]
fn each_window_tries_the_upstream_tree_first_and_falls_back_to_the_published_constant() {
    fn check<D>(window: &RegisterWindow<D>, upstream: &[u8], base: u64) {
        let spellings = window.spellings();
        assert_eq!(spellings[0].compatible, upstream);
        assert_eq!(spellings[0].window, None);
        assert_eq!(spellings[1].compatible, COMPATIBLE_VENDOR_CLOCK_GENERATOR);
        assert_eq!(spellings[2].compatible, COMPATIBLE_VENDOR_RESET_GENERATOR);
        assert_eq!(window.base_physical_address(), base);
        assert_eq!(window.size_bytes(), 0x1_0000);
        let fallback = window.fallback();
        assert_eq!(fallback, at(base, 0x1_0000));
        assert_eq!(fallback.base_physical_address(), base);
        assert_eq!(fallback.size_bytes(), 0x1_0000);
        assert!(!fallback.is_from_tree());
        assert_eq!(fallback.compatible(), None);
    }
    check(
        &SYSTEM_TOP_GROUP_WINDOW,
        COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR,
        SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
    );
    check(
        &ALWAYS_ON_WINDOW,
        COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR,
        ALWAYS_ON_BASE_PHYSICAL_ADDRESS,
    );
    check(
        &SYSTEM_WINDOW,
        COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR,
        SYSTEM_BASE_PHYSICAL_ADDRESS,
    );
}

/// A location no tree named, at `base` and `size_bytes` long.
const fn at<D>(base: u64, size_bytes: u64) -> WindowLocation<D> {
    WindowLocation {
        base_physical_address: base,
        size_bytes,
        from_tree: false,
        compatible: None,
        domain: PhantomData,
    }
}

#[test]
fn no_window_locates_by_another_windows_spelling() {
    fn check<D, E>(window: &RegisterWindow<D>, other: &RegisterWindow<E>) {
        for spelling in other.spellings() {
            // The names every spelling asks for, so only the spelling can be at fault.
            let names = Some(&b"sys\0stg\0aon\0syscrg\0stgcrg\0aoncrg\0"[..]);
            let regions = [region(0x1000_0000, 0x1_0000); 6];
            assert!(other.locate(spelling, &regions, names).is_ok());
            assert_eq!(
                window.locate(spelling, &regions, names),
                Err(Error::SpellingOfAnotherWindow)
            );
        }
    }
    check(&SYSTEM_WINDOW, &SYSTEM_TOP_GROUP_WINDOW);
    check(&SYSTEM_WINDOW, &ALWAYS_ON_WINDOW);
    check(&SYSTEM_TOP_GROUP_WINDOW, &SYSTEM_WINDOW);
    check(&SYSTEM_TOP_GROUP_WINDOW, &ALWAYS_ON_WINDOW);
    check(&ALWAYS_ON_WINDOW, &SYSTEM_WINDOW);
    check(&ALWAYS_ON_WINDOW, &SYSTEM_TOP_GROUP_WINDOW);
}

#[test]
fn a_physical_address_is_the_windows_base_plus_the_offset() {
    let location = SYSTEM_WINDOW.fallback();
    // The manual's SYS window starts at 0x1302_0000; clock 143's word is at 0x23c.
    assert_eq!(
        SYSTEM.clock_physical_address(&location, ClockId::new(143)),
        Some(0x1302_023c)
    );
    assert_eq!(
        SYSTEM.clock_physical_address(&location, SYSTEM_CLOCK_BUS_ROOT),
        Some(0x1302_0014)
    );
    assert_eq!(
        SYSTEM.reset_bit_physical_addresses(&location, ResetId::new(110)),
        Some(ResetBitPhysicalAddresses {
            assert_physical_address: 0x1302_0304,
            status_physical_address: 0x1302_0314,
            mask: 1 << 14,
        })
    );
    assert_eq!(
        SYSTEM.clock_physical_address(&location, ClockId::new(190)),
        None
    );
    assert_eq!(
        SYSTEM.reset_bit_physical_addresses(&location, ResetId::new(126)),
        None
    );
}

#[test]
fn a_word_past_the_window_or_the_last_physical_address_is_refused() {
    let clock = ClockId::new(15);
    let reset = ResetId::new(3);
    // Clock 15's word is bytes 0x3c to 0x3f.
    for (base, size, expected) in [
        (0x1023_0000, 0x40, Some(0x1023_003c)),
        (0x1023_0000, 0x3f, None),
        (0x1023_0000, 0x3c, None),
        (0x1023_0000, 0, None),
        // The last word there is, and the first base that puts it past the end.
        (u64::MAX - 0x3f, u64::MAX, Some(u64::MAX - 3)),
        (u64::MAX - 0x3b, u64::MAX, None),
        (u64::MAX, u64::MAX, None),
        // A base that is no word's.
        (0x1023_0002, 0x1_0000, None),
    ] {
        assert_eq!(
            SYSTEM_TOP_GROUP.clock_physical_address(&at(base, size), clock),
            expected,
            "{base:#x} {size:#x}"
        );
    }
    // The assert word ends at 0x78 and the status word at 0x7c.
    let physical_address =
        |base, size| SYSTEM_TOP_GROUP.reset_bit_physical_addresses(&at(base, size), reset);
    assert!(physical_address(0x1023_0000, 0x7c).is_some());
    assert_eq!(physical_address(0x1023_0000, 0x7b), None);
    assert_eq!(physical_address(0x1023_0000, 0x77), None);
    assert!(physical_address(u64::MAX - 0x7b, u64::MAX).is_some());
    assert_eq!(physical_address(u64::MAX - 0x77, u64::MAX), None);
    assert_eq!(physical_address(0x1023_0001, 0x1_0000), None);
}

#[test]
fn a_domain_whose_words_overflow_is_refused() {
    let past: Domain<System> = Domain::new(u32::MAX - 3, u32::MAX - 7, 64, u32::MAX);
    assert_eq!(past.clock_offset(ClockId::new(u32::MAX / 4 + 1)), None);
    assert!(past.reset_bit(ResetId::new(31)).is_some());
    assert_eq!(past.reset_bit(ResetId::new(32)), None);
    let location = at(0x1302_0000, u64::MAX);
    assert_eq!(
        past.reset_bit_physical_addresses(&location, ResetId::new(32)),
        None
    );
    let status_past: Domain<System> = Domain::new(0, u32::MAX - 3, 64, 0);
    assert!(status_past.reset_bit(ResetId::new(31)).is_some());
    assert_eq!(status_past.reset_bit(ResetId::new(32)), None);
}

#[test]
fn the_rate_chain_clocks_land_where_the_manual_puts_them() {
    for (clock, offset) in [
        (SYSTEM_CLOCK_BUS_ROOT, 0x14),
        (SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0, 0x1c),
        (
            SYSTEM_CLOCK_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS,
            0x20,
        ),
        (SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION, 0x2c),
    ] {
        assert_eq!(SYSTEM.clock_offset(clock), Some(offset));
    }
}

#[test]
fn window_types_print_and_compare_their_values() {
    let window = ALWAYS_ON_WINDOW;
    assert_eq!(window, ALWAYS_ON_WINDOW);
    assert!(format!("{window:?}").starts_with("RegisterWindow { spellings: ["));
    let location = window.fallback();
    let mut other = window;
    other.spellings = &[];
    assert_ne!(window, other);
    other = window;
    other.base_physical_address += 4;
    assert_ne!(window, other);
    other = window;
    other.size_bytes += 4;
    assert_ne!(window, other);
    assert_eq!(location, window.fallback());
    let mut other = location;
    other.base_physical_address += 4;
    assert_ne!(location, other);
    other = location;
    other.size_bytes += 4;
    assert_ne!(location, other);
    other = location;
    other.from_tree = true;
    assert_ne!(location, other);
    other = location;
    other.compatible = Some(b"another");
    assert_ne!(location, other);
    assert_eq!(
        format!("{location:?}"),
        "WindowLocation { base_physical_address: 385875968, size_bytes: 65536, \
         from_tree: false, compatible: None }"
    );
}

/// [`provider`]'s phandles for the upstream tree's `aoncrg` and `syscrg`.
const ALWAYS_ON_PHANDLE: u32 = 4;
const SYSTEM_PHANDLE: u32 = 1;

#[test]
fn a_v1_3b_tree_assigns_gmac0_transmit_the_rmii_clock() {
    // `&gmac0 { assigned-clocks = <&aoncrg 5>; assigned-clock-parents = <&aoncrg 4>; }`
    let clocks = specifiers(&[(ALWAYS_ON_PHANDLE, 5)]);
    let parents = specifiers(&[(ALWAYS_ON_PHANDLE, 4)]);
    assert_eq!(
        gmac0_transmit_parent(Some(&clocks), Some(&parents), provider),
        Ok(Some(TransmitParent::ReducedMediaIndependentInterfaceRtx))
    );
}

#[test]
fn a_tree_may_feed_gmac0_transmit_from_the_system_gigabit_clock_among_other_assignments() {
    // The receive clock's rate-only entry and an unrelated clock are passed over.
    let clocks = specifiers(&[
        (SYSTEM_PHANDLE, 60),
        (ALWAYS_ON_PHANDLE, 5),
        (ALWAYS_ON_PHANDLE, 7),
    ]);
    let parents = specifiers(&[(SYSTEM_PHANDLE, 61), (SYSTEM_PHANDLE, 108)]);
    // gmac0_transmit's id under a provider that is not `aoncrg` is not gmac0_transmit.
    let other = specifiers(&[(6, 5)]);
    assert_eq!(
        gmac0_transmit_parent(Some(&other), Some(&specifiers(&[(6, 4)])), provider),
        Ok(None)
    );
    assert_eq!(
        gmac0_transmit_parent(Some(&clocks), Some(&parents), provider),
        Ok(Some(TransmitParent::GigabitTransmitSource))
    );
}

#[test]
fn a_tree_without_assigned_clock_parents_gives_no_parent_step() {
    let clocks = specifiers(&[(ALWAYS_ON_PHANDLE, 5)]);
    assert_eq!(
        gmac0_transmit_parent(Some(&clocks), None, provider),
        Ok(None)
    );
    assert_eq!(gmac0_transmit_parent(None, None, provider), Ok(None));
    // Parents for other clocks only, and gmac0_transmit's entry past the end of the parents list
    // (a rate-only assignment), say nothing about gmac0_transmit either.
    let clocks = specifiers(&[(SYSTEM_PHANDLE, 60), (ALWAYS_ON_PHANDLE, 5)]);
    let parents = specifiers(&[(SYSTEM_PHANDLE, 61)]);
    assert_eq!(
        gmac0_transmit_parent(Some(&clocks), Some(&parents), provider),
        Ok(None)
    );
}

#[test]
fn a_malformed_assignment_is_refused() {
    let refused = |clocks: &[u8], parents: &[u8], error: Error<()>| {
        assert_eq!(
            gmac0_transmit_parent(Some(clocks), Some(parents), provider),
            Err(error)
        );
    };
    let gmac0_transmit = specifiers(&[(ALWAYS_ON_PHANDLE, 5)]);
    let rmii = specifiers(&[(ALWAYS_ON_PHANDLE, 4)]);
    // A length that is not whole specifiers.
    refused(
        &gmac0_transmit[..7],
        &rmii,
        Error::PartialSpecifier {
            property: "assigned-clocks",
            length_bytes: 7,
        },
    );
    refused(
        &gmac0_transmit,
        &rmii[..4],
        Error::PartialSpecifier {
            property: "assigned-clock-parents",
            length_bytes: 4,
        },
    );
    // More parents than clocks.
    refused(
        &gmac0_transmit,
        &specifiers(&[(ALWAYS_ON_PHANDLE, 4), (ALWAYS_ON_PHANDLE, 4)]),
        Error::MoreParentsThanClocks {
            clock_count: 1,
            parent_count: 2,
        },
    );
    // A provider the lookup does not know, the binding's "leave this one" phandle 0 and a
    // two-cell provider.
    for pointer_handle in [0x99, 0, 5] {
        refused(
            &gmac0_transmit,
            &specifiers(&[(pointer_handle, 4)]),
            Error::ProviderNotOneCell {
                property: "assigned-clock-parents",
                pointer_handle,
            },
        );
    }
    refused(
        &specifiers(&[(5, 5)]),
        &rmii,
        Error::ProviderNotOneCell {
            property: "assigned-clocks",
            pointer_handle: 5,
        },
    );
    // A parent that is neither of the mux's inputs: a one-cell provider that is neither
    // generator (giving the system generator's gigabit clock id, which is no parent unless
    // syscrg answers it), the always-on generator's clock 3 and the system generator's clock 4.
    for (pointer_handle, id) in [
        (6, 4),
        (2, SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE.index()),
        (ALWAYS_ON_PHANDLE, 3),
        (SYSTEM_PHANDLE, 4),
    ] {
        refused(
            &gmac0_transmit,
            &specifiers(&[(pointer_handle, id)]),
            Error::TransmitParentNotAnInput {
                pointer_handle,
                clock: id,
            },
        );
    }
    // gmac0_transmit assigned twice.
    refused(
        &specifiers(&[(ALWAYS_ON_PHANDLE, 5), (ALWAYS_ON_PHANDLE, 5)]),
        &specifiers(&[(ALWAYS_ON_PHANDLE, 4), (ALWAYS_ON_PHANDLE, 4)]),
        Error::TransmitClockAssignedTwice,
    );
}

#[test]
fn a_provider_error_reaches_the_caller() {
    let clocks = specifiers(&[(ALWAYS_ON_PHANDLE, 5)]);
    let parents = specifiers(&[(ALWAYS_ON_PHANDLE, 4)]);
    assert_eq!(
        gmac0_transmit_parent(
            Some(&clocks),
            Some(&parents),
            |_, _| Err::<Option<&[u8]>, _>(7)
        ),
        Err(Error::Lookup { source: 7 })
    );
}

/// A lookup error that is a [`core::error::Error`], so [`Error`]'s `source` can be checked.
#[derive(Debug, PartialEq)]
struct LookupFailed;

impl core::fmt::Display for LookupFailed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("lookup failed")
    }
}

impl core::error::Error for LookupFailed {}

#[test]
fn each_error_displays_in_lower_case_without_a_closing_period() {
    let errors: [Error<LookupFailed>; 19] = [
        Error::Lookup {
            source: LookupFailed,
        },
        Error::PartialSpecifier {
            property: "clocks",
            length_bytes: 7,
        },
        Error::ProviderNotOneCell {
            property: "resets",
            pointer_handle: 5,
        },
        Error::ProviderCellsUnreadable {
            property: "clocks",
            pointer_handle: 6,
        },
        Error::MoreParentsThanClocks {
            clock_count: 1,
            parent_count: 2,
        },
        Error::TransmitClockAssignedTwice,
        Error::TransmitParentNotAnInput {
            pointer_handle: 4,
            clock: 3,
        },
        Error::SpellingOfAnotherWindow,
        Error::RegisterEntriesAbsent,
        Error::RegisterNamesAbsent,
        Error::RegisterNameNotFound,
        Error::RegisterNamePastEntries {
            index: 2,
            entry_count: 2,
        },
        Error::ParentTooWide { parent: 64 },
        Error::DividerTooWide {
            divider: 0x0100_0000,
        },
        Error::ClockNotEnabled { clock_word: 2 },
        Error::ResetNotDeasserted { status_word: 0x20 },
        Error::ClockOutsideDomain { clock: 29 },
        Error::ResetOutsideDomain { reset: 23 },
        Error::SpecifierNotAStep { pointer_handle: 9 },
    ];
    let mut seen = std::collections::HashSet::new();
    for error in errors {
        let text = error.to_string();
        assert!(text.starts_with(char::is_lowercase), "{text}");
        assert!(!text.ends_with('.'), "{text}");
        assert!(seen.insert(text.clone()), "{text} repeats");
    }
    assert_eq!(
        Error::<u8>::PartialSpecifier {
            property: "clocks",
            length_bytes: 7,
        }
        .to_string(),
        "property clocks is 7 bytes, not a whole number of specifiers"
    );
    assert_eq!(
        Error::Lookup { source: 7u8 }.to_string(),
        "the pointer_handle lookup failed: 7"
    );
}

#[test]
fn only_a_lookup_error_has_a_source() {
    use core::error::Error as _;
    let lookup: Error<LookupFailed> = Error::Lookup {
        source: LookupFailed,
    };
    assert_eq!(
        lookup.source().map(ToString::to_string).as_deref(),
        Some("lookup failed")
    );
    let refused: Error<LookupFailed> = Error::RegisterEntriesAbsent;
    assert!(refused.source().is_none());
}

// The PCI Express bring-up plans.

#[test]
fn each_pci_express_plan_stays_in_its_domain_and_names_only_its_own_ports_ids() {
    for s in PCI_EXPRESS_SYSTEM_BRING_UP.steps() {
        match *s {
            Step::EnableClock(i) => assert_eq!(SYSTEM.clock_offset(i), Some(0x180)),
            Step::DeassertReset(i) => {
                let r = SYSTEM.reset_bit(i).unwrap();
                assert_eq!((r.assert_offset, r.mask), (0x2f8, 1 << 30));
            }
            _ => panic!("unexpected step {s:?}"),
        }
    }
    for (port, plan) in PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP.iter().enumerate() {
        let plan = plan.steps();
        assert_eq!(plan.len(), 9);
        let clocks: Vec<u32> = plan
            .iter()
            .filter_map(|s| match *s {
                Step::EnableClock(i) => Some(i.index()),
                _ => None,
            })
            .collect();
        let resets: Vec<u32> = plan
            .iter()
            .filter_map(|s| match *s {
                Step::DeassertReset(i) => Some(i.index()),
                _ => None,
            })
            .collect();
        // The binding header: port 0's clocks are 8 to 10 and resets 11 to 16, port 1's three and
        // six higher.
        let mut sorted = clocks.clone();
        sorted.sort_unstable();
        let first_clock = 8 + 3 * port as u32;
        assert_eq!(sorted, [first_clock, first_clock + 1, first_clock + 2]);
        let first_reset = 11 + 6 * port as u32;
        assert_eq!(resets, (first_reset..first_reset + 6).collect::<Vec<_>>());
        for i in clocks {
            assert!(SYSTEM_TOP_GROUP.clock_offset(ClockId::new(i)).is_some());
        }
        for i in resets {
            assert!(SYSTEM_TOP_GROUP.reset_bit(ResetId::new(i)).is_some());
        }
    }
}

#[test]
fn each_pci_express_tear_down_is_its_ports_resets_then_its_clocks() {
    for port in 0..2 {
        let steps = port_tear_down_steps(port);
        assert_eq!(steps.len(), 9);
        assert!(
            steps[..6]
                .iter()
                .all(|step| matches!(step, TearDownStep::AssertReset(_)))
        );
        assert!(
            steps[6..]
                .iter()
                .all(|step| matches!(step, TearDownStep::DisableClock(_)))
        );
        let first_reset = 11 + 6 * port as u32;
        let resets: Vec<u32> = steps[..6]
            .iter()
            .map(|step| match *step {
                TearDownStep::AssertReset(reset) => reset.index(),
                TearDownStep::DisableClock(_) => unreachable!(),
            })
            .collect();
        assert_eq!(
            resets,
            SYSTEM_TOP_GROUP_RESETS_PCI_EXPRESS[port]
                .iter()
                .rev()
                .map(|reset| reset.index())
                .collect::<Vec<_>>()
        );
        assert_eq!(resets[5], first_reset);
        let first_clock = 8 + 3 * port as u32;
        let clocks: Vec<u32> = steps[6..]
            .iter()
            .map(|step| match *step {
                TearDownStep::DisableClock(clock) => clock.index(),
                TearDownStep::AssertReset(_) => unreachable!(),
            })
            .collect();
        assert_eq!(
            clocks,
            SYSTEM_TOP_GROUP_CLOCKS_PCI_EXPRESS[port]
                .iter()
                .rev()
                .map(|clock| clock.index())
                .collect::<Vec<_>>()
        );
        assert!(clocks.contains(&first_clock));
    }
}

// ===== The value traits, written by hand because the marker types have none =====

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
fn identifiers_compare_hash_and_print_by_their_number() {
    let (low, high) = (ClockId::<System>::new(3), ClockId::<System>::new(4));
    assert!(low < high && high > low && low != high);
    assert_eq!(low.partial_cmp(&high), Some(core::cmp::Ordering::Less));
    assert_eq!(hashed(&low), hashed(&ClockId::<System>::new(3)));
    assert_ne!(hashed(&low), hashed(&high));
    assert_eq!(std::format!("{low:?}"), "ClockId(3)");
    let reset = ResetId::<AlwaysOn>::new(7);
    assert!(reset > ResetId::new(6) && reset == cloned(&reset));
    assert_ne!(hashed(&reset), hashed(&ResetId::<AlwaysOn>::new(6)));
    assert_eq!(std::format!("{reset:?}"), "ResetId(7)");
}

/// One step of each kind, with two that differ only in their parent.
const EVERY_KIND: [Step<System>; 4] = [
    Step::EnableClock(ClockId::new(3)),
    Step::DeassertReset(ResetId::new(3)),
    Step::SelectParent {
        clock: ClockId::new(3),
        parent: 0,
    },
    Step::SelectParent {
        clock: ClockId::new(3),
        parent: 1,
    },
];

#[test]
fn steps_are_equal_and_hash_alike_only_when_kind_and_numbers_agree() {
    for (i, a) in EVERY_KIND.iter().enumerate() {
        for (j, b) in EVERY_KIND.iter().enumerate() {
            assert_eq!(cloned(a) == *b, i == j, "{a:?} {b:?}");
            assert_eq!(hashed(a) == hashed(b), i == j, "{a:?} {b:?}");
        }
    }
    assert_eq!(
        std::format!("{:?}", EVERY_KIND[0]),
        "EnableClock(ClockId(3))"
    );
    assert_eq!(
        std::format!("{:?}", EVERY_KIND[1]),
        "DeassertReset(ResetId(3))"
    );
    assert_eq!(
        std::format!("{:?}", EVERY_KIND[3]),
        "SelectParent { clock: ClockId(3), parent: 1 }"
    );
}

#[test]
fn plans_are_equal_and_hash_alike_only_when_their_steps_agree() {
    let (short, long) = (Plan::new(&EVERY_KIND[..1]), Plan::new(&EVERY_KIND[..2]));
    let copy = cloned(&short);
    assert!(short == copy && short != long);
    assert_eq!(hashed(&short), hashed(&copy));
    assert_ne!(hashed(&short), hashed(&long));
    assert_eq!(std::format!("{short:?}"), "Plan([EnableClock(ClockId(3))])");
}

#[test]
fn domains_are_equal_only_when_all_four_numbers_agree() {
    let domain = Domain::<System>::new(1, 2, 3, 4);
    assert!(domain == cloned(&domain));
    for other in [
        Domain::new(9, 2, 3, 4),
        Domain::new(1, 9, 3, 4),
        Domain::new(1, 2, 9, 4),
        Domain::new(1, 2, 3, 9),
    ] {
        assert!(domain != other, "{other:?}");
    }
    assert_eq!(
        std::format!("{domain:?}"),
        "Domain { reset_assert_offset: 1, reset_status_offset: 2, reset_count: 3, clock_count: 4 }"
    );
}

#[test]
fn device_specifiers_print_the_properties_and_not_the_lookup() {
    let clocks = [0, 0, 0, 1];
    let specifiers = DeviceSpecifiers::new(properties(Some(&clocks), None), provider);
    assert_eq!(
        std::format!("{specifiers:?}"),
        "DeviceSpecifiers { clocks: [0, 0, 0, 1], resets: [], failed: false, .. }"
    );
}

#[test]
fn a_one_cell_provider_naming_a_foreign_compatible_is_not_read_as_the_vendor_numbering() {
    // Clock 143 and reset 81 are in the vendor numbering, so a foreign provider taken for it
    // would give steps.
    let foreign = |_: u32, name: &[u8]| -> Result<Option<&'static [u8]>, ()> {
        Ok(match name {
            b"#clock-cells" | b"#reset-cells" => Some(&[0, 0, 0, 1]),
            b"compatible" => Some(b"example,clock-generator\0example,other\0"),
            _ => None,
        })
    };
    assert_eq!(
        walk(&specifiers(&[(9, 143)]), &specifiers(&[(9, 81)]), foreign),
        [
            Ok(DeviceSpecifier::Other {
                pointer_handle: 9,
                cells: &[0, 0, 0, 143],
            }),
            Ok(DeviceSpecifier::Other {
                pointer_handle: 9,
                cells: &[0, 0, 0, 81],
            }),
        ]
    );
}

#[test]
fn device_properties_name_each_property_at_the_call() {
    let (clocks, resets) = ([1u8, 2], [3u8]);
    let both = DeviceProperties::new()
        .with_clocks(&clocks)
        .with_resets(&resets);
    assert_eq!(both.clocks(), Some(&clocks[..]));
    assert_eq!(both.resets(), Some(&resets[..]));
    let only_resets = DeviceProperties::new().with_resets(&resets);
    assert_eq!(only_resets.clocks(), None);
    assert_eq!(only_resets.resets(), Some(&resets[..]));
    assert_eq!(DeviceProperties::default(), DeviceProperties::new());
    assert_eq!(DeviceProperties::new().clocks(), None);
    assert_eq!(DeviceProperties::new().resets(), None);
}
