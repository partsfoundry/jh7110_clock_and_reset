//! The crate's host tests: the arithmetic, the plans, the clock word, the device-tree decoders on
//! hand-built property values, and each refusal.

use super::*;

#[test]
fn inter_integrated_circuit_5s_clock_and_reset_land_where_the_manual_puts_them() {
    // The manual's "U5 Clock I2C APB" word at 0x23c (SYS CRG table 144), and the OpenSBI of a
    // VisionFive 2, `0x13020228 + 5 * 4`, for the same gate: two derivations of 0x23c. The reset is
    // the manual's `rstn_u5_i2c_rstn_apb`, bit 17 of the selector at 0x300 (table 193).
    assert_eq!(SYSTEM.clock_offset(SYSCLK_I2C5_APB), Some(0x23c));
    assert_eq!(0x228 + 5 * 4, 0x23c);
    let r = SYSTEM.reset_bit(SYSRST_I2C5_APB).unwrap();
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
    let last = SYSTEM.clock_offset(SYSTEM.clocks() - 1).unwrap();
    assert_eq!(last, 0x2f4);
    assert!(last + 4 <= SYSTEM.reset_assert());
    assert_eq!(SYSTEM.clock_offset(SYSTEM.clocks()), None);
    assert_eq!(
        SYSTEM.clock_offset(298),
        None,
        "the vendor tree's virtual core clock"
    );
    assert_eq!(SYSTEM.reset_bit(125).unwrap().assert_offset, 0x2f8 + 12);
    assert_eq!(SYSTEM.reset_bit(126), None);
}

#[test]
fn the_power_management_chip_plan_ungates_before_it_releases() {
    assert!(matches!(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP[0],
        Step::EnableClock(_)
    ));
    assert!(matches!(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP[POWER_MANAGEMENT_CHIP_BUS_BRING_UP.len() - 1],
        Step::DeassertReset(_)
    ));
}

#[test]
fn a_reset_word_past_the_first_multiplies_the_word_index_by_four() {
    // STG has only 23 resets, so every id this crate ever asks for lands in word 0 and
    // `* 4`/`/ 4` are indistinguishable there. A larger domain (SYS has 126, per this
    // module's own doc comment) is the shape `reset_bit`'s arithmetic is written for, so
    // construct one and ask for id 35, which is word 1.
    let big = Domain::new(0x10, 0x20, 128, 0);
    assert_eq!(
        (
            big.reset_assert(),
            big.reset_status(),
            big.resets(),
            big.clocks()
        ),
        (0x10, 0x20, 128, 0)
    );
    let r = big.reset_bit(35).unwrap();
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
        .iter()
        .position(|s| matches!(s, Step::DeassertReset(_)))
        .expect("the plan must deassert something");
    let clocks = ENTROPY_BRING_UP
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
        STGCLK_SECURITY_AHB
    );
    assert_eq!(
        VENDOR_SECURITY_MISCAHB_CLK - VENDOR_SYSTEM_TOP_GROUP_CLOCK_BASE,
        STGCLK_SECURITY_MISC_AHB
    );
    assert_eq!(
        VENDOR_SECURITY_TOP_HRESETN - VENDOR_SYSTEM_TOP_GROUP_RESET_BASE,
        SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS
    );
}

#[test]
fn clock_words_are_one_per_index_and_bounded() {
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(0), Some(0x00));
    assert_eq!(
        SYSTEM_TOP_GROUP.clock_offset(STGCLK_SECURITY_AHB),
        Some(0x3c)
    );
    assert_eq!(
        SYSTEM_TOP_GROUP.clock_offset(STGCLK_SECURITY_MISC_AHB),
        Some(0x40)
    );
    // 29 clocks, so 28 is the last. An identifier from another domain gets nothing rather
    // than an offset that lands somewhere plausible.
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(28), Some(0x70));
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(29), None);
    assert_eq!(SYSTEM_TOP_GROUP.clock_offset(205), None); // the vendor number, un-rebased
}

#[test]
fn the_last_clock_word_does_not_reach_the_reset_words() {
    // 0x70 is the last clock word and 0x74 is the assert register. They abut, which means an
    // off-by-one in `clocks` would write an enable bit into a reset word: a stuck-on clock
    // would be the *good* outcome, and resetting the STG matrix mid-boot the bad one.
    let last = SYSTEM_TOP_GROUP
        .clock_offset(SYSTEM_TOP_GROUP.clocks() - 1)
        .unwrap();
    assert!(last + 4 <= SYSTEM_TOP_GROUP.reset_assert());
}

#[test]
fn resets_are_thirty_two_to_a_word_and_bounded() {
    let r = SYSTEM_TOP_GROUP
        .reset_bit(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS)
        .unwrap();
    assert_eq!(r.assert_offset, 0x74);
    assert_eq!(r.status_offset, 0x78);
    assert_eq!(r.mask, 1 << 3);
    assert_eq!(SYSTEM_TOP_GROUP.reset_bit(22).unwrap().mask, 1 << 22);
    assert_eq!(SYSTEM_TOP_GROUP.reset_bit(23), None);
    assert_eq!(SYSTEM_TOP_GROUP.reset_bit(131), None); // the vendor number, un-rebased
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

#[test]
fn gmac0s_plans_ungate_every_clock_before_either_reset_and_leave_the_parent_to_the_tree() {
    let first_reset = GMAC0_ALWAYS_ON_BRING_UP
        .iter()
        .position(|s| matches!(s, Step::DeassertReset(_)))
        .unwrap();
    assert!(
        GMAC0_ALWAYS_ON_BRING_UP[first_reset..]
            .iter()
            .all(|s| matches!(s, Step::DeassertReset(_)))
    );
    assert!(
        GMAC0_SYSTEM_BRING_UP
            .iter()
            .all(|s| matches!(s, Step::EnableClock(_)))
    );
    // The board's parent is not the chip's plan: the tree assigns it.
    assert!(
        !GMAC0_ALWAYS_ON_BRING_UP
            .iter()
            .any(|s| matches!(s, Step::SelectParent { .. }))
    );
    assert!(GMAC0_ALWAYS_ON_BRING_UP.contains(&Step::EnableClock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT)));
    let Step::SelectParent { clock, parent } =
        GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX
    else {
        panic!("the v1.3B parent is a parent step");
    };
    assert_eq!(clock, ALWAYS_ON_CLOCK_GMAC0_TRANSMIT);
    assert!(ALWAYS_ON.clock_offset(clock).is_some());
    assert_eq!(parent, 1);
    // Every identifier is inside its domain, so neither plan can be rejected.
    for s in GMAC0_ALWAYS_ON_BRING_UP {
        match *s {
            Step::EnableClock(i) | Step::SelectParent { clock: i, .. } => {
                assert!(ALWAYS_ON.clock_offset(i).is_some());
            }
            Step::DeassertReset(i) => assert!(ALWAYS_ON.reset_bit(i).is_some()),
        }
    }
    for s in GMAC0_SYSTEM_BRING_UP {
        if let Step::EnableClock(i) = *s {
            assert!(SYSTEM.clock_offset(i).is_some());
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
    assert_eq!(ALWAYS_ON.clock_offset(7), Some(0x1c));
    assert_eq!(
        ALWAYS_ON
            .reset_bit(ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS)
            .unwrap()
            .mask,
        1 << 1
    );
    assert_eq!(SYSTEM.clock_offset(SYSCLK_GMAC0_GTXC), Some(0x1bc));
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
        inter_integrated_circuit_5_clock_frequency(&oscillator_words),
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
        inter_integrated_circuit_5_clock_frequency(&phase_locked_loop_2_words),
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
        inter_integrated_circuit_5_clock_frequency(&zeros),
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
        inter_integrated_circuit_5_clock_frequency(&fractional_words),
        1_228_800_000
    );
    let half_unit = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_post_divider_1_word: 1 << 23,
        ..fractional_words
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_frequency(&half_unit),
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
        inter_integrated_circuit_5_clock_frequency(&integer),
        1_228_800_000 / 2
    );
    // dacpd alone is fractional mode, which is the vendor's default rate.
    let dacpd_only = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15) | (768 << 17),
        ..integer
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_frequency(&dacpd_only),
        PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
    );
    // Integer mode with feedback_divider 0 would be a zero rate; it is the default instead.
    let no_fbdiv = InterIntegratedCircuitClockWords {
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15) | (1 << 16),
        ..integer
    };
    assert_eq!(
        inter_integrated_circuit_5_clock_frequency(&no_fbdiv),
        PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
    );
}

// The SD/MMC bring-up plans.

#[test]
fn each_sd_input_output_plan_ungates_both_clocks_before_its_reset_and_stays_in_the_system_domain() {
    for plan in SD_IO_BRING_UP {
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
    assert_eq!(
        inter_integrated_circuit_5_clock_frequency(&words),
        49_500_000
    );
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
        .flat_map(|&(phandle, id)| [phandle.to_be_bytes(), id.to_be_bytes()])
        .flatten()
        .collect()
}

/// A tree's providers by phandle: 1 is the upstream tree's `syscrg` (one cell for clocks and resets), 2 the
/// vendor `clkgen` (one clock cell), 3 the vendor `rstgen` (one reset cell), 4 the upstream tree's
/// `aoncrg` (another domain), 5 a two-cell provider, and 6 a one-cell provider naming no
/// `compatible`.
#[allow(clippy::unnecessary_wraps)]
fn provider(phandle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, ()> {
    const ONE: &[u8] = &[0, 0, 0, 1];
    const TWO: &[u8] = &[0, 0, 0, 2];
    Ok(match (phandle, name) {
        (1 | 4 | 6, b"#clock-cells") | (1 | 4, b"#reset-cells") => Some(ONE),
        (2, b"#clock-cells") | (3, b"#reset-cells") => Some(ONE),
        (5, b"#clock-cells" | b"#reset-cells") => Some(TWO),
        (1, b"compatible") => Some(b"starfive,jh7110-syscrg\0"),
        (2, b"compatible") => Some(b"starfive,jh7110-clkgen\0"),
        (3, b"compatible") => Some(b"starfive,jh7110-reset\0"),
        (4, b"compatible") => Some(b"starfive,jh7110-aoncrg\0"),
        _ => None,
    })
}

/// A node's `clocks` and `resets`, as [`DevicePlan::from_specifiers`] takes them.
fn properties<'a>(clocks: Option<&'a [u8]>, resets: Option<&'a [u8]>) -> DeviceProperties<'a> {
    DeviceProperties { clocks, resets }
}

#[test]
fn a_vendor_shaped_node_skips_the_virtual_clock_and_keeps_its_one_gate_and_one_reset() {
    // The vendor tree names clock 298 first, a divide-by-one child of 143 with no register:
    // writing "word 298" would be a store past every clock and reset word.
    let clocks = specifiers(&[(2, 298), (2, 143)]);
    let resets = specifiers(&[(3, 81)]);
    let plan =
        DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider).unwrap();
    assert_eq!(plan.plan(), POWER_MANAGEMENT_CHIP_BUS_BRING_UP);
    assert_eq!((plan.skipped, plan.truncated), (1, false));
}

#[test]
fn an_upstream_shaped_node_gives_the_same_plan_through_the_system_clock_and_reset_generator() {
    let clocks = specifiers(&[(1, 143)]);
    let resets = specifiers(&[(1, 81)]);
    let plan =
        DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider).unwrap();
    assert_eq!(plan.plan(), POWER_MANAGEMENT_CHIP_BUS_BRING_UP);
    assert_eq!((plan.skipped, plan.truncated), (0, false));
}

#[test]
fn foreign_specifiers_are_counted_and_not_planned() {
    // Another domain and an id past SYS's bounds; in `resets`, an id past the bounds and a
    // one-cell reset provider naming no generator.
    let clocks = specifiers(&[(4, 3), (1, 190)]);
    let resets = specifiers(&[(1, 126), (4, 81)]);
    let plan =
        DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider).unwrap();
    assert!(plan.plan().is_empty());
    assert_eq!((plan.skipped, plan.truncated), (4, false));
}

#[test]
fn a_partial_specifier_is_refused_before_any_lookup() {
    // A short tail, in either property. Before the refusal the walk kept the specifiers before
    // the tail and counted the tail as skipped.
    let mut short = specifiers(&[(1, 143)]);
    short.extend_from_slice(&[0, 0, 0, 1]);
    let whole = specifiers(&[(1, 81)]);
    let mut lookups = 0;
    let counting = |phandle: u32, name: &[u8]| {
        lookups += 1;
        provider(phandle, name)
    };
    assert_eq!(
        DevicePlan::from_specifiers(properties(Some(&whole), Some(&short)), counting),
        Err(Error::PartialSpecifier {
            property: "resets",
            length_bytes: 12,
        })
    );
    assert_eq!(lookups, 0, "the refusal comes before the first lookup");
    assert_eq!(
        DevicePlan::from_specifiers(properties(Some(&short[..7]), None), provider),
        Err(Error::PartialSpecifier {
            property: "clocks",
            length_bytes: 7,
        })
    );
    // Whole specifiers, however many, are not refused.
    assert!(DevicePlan::from_specifiers(properties(Some(&[]), Some(&[])), provider).is_ok());
}

#[test]
fn a_provider_without_one_cell_is_refused() {
    // A two-cell provider makes the stride of the rest of the list unknown; so do a provider
    // without the property (the clock generator asked for `#reset-cells`) and one the lookup does
    // not know. Before the refusal, the rest of the list was counted as skipped.
    for (clocks, resets, property, phandle) in [
        (vec![(1, 143), (5, 143), (1, 144)], vec![], "clocks", 5),
        (vec![], vec![(1, 81), (2, 81)], "resets", 2),
        (vec![], vec![(6, 81)], "resets", 6),
        (vec![(0x99, 1)], vec![], "clocks", 0x99),
    ] {
        let clocks = specifiers(&clocks);
        let resets = specifiers(&resets);
        assert_eq!(
            DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider),
            Err(Error::ProviderNotOneCell { property, phandle }),
            "{property} through provider {phandle}"
        );
    }
}

#[test]
fn a_provider_error_stops_the_walk_and_reaches_the_caller() {
    let failing = |_: u32, _: &[u8]| -> Result<Option<&'static [u8]>, u8> { Err(7) };
    let clocks = specifiers(&[(1, 143)]);
    assert_eq!(
        DevicePlan::from_specifiers(properties(Some(&clocks), None), failing),
        Err(Error::Lookup { source: 7 })
    );
}

#[test]
fn a_device_plan_takes_its_clocks_before_its_resets_and_has_no_fallback() {
    let clocks = specifiers(&[(2, 123), (1, 122)]);
    let resets = specifiers(&[(3, 110), (1, 109)]);
    let plan =
        DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider).unwrap();
    assert_eq!(
        plan.plan(),
        &[
            Step::EnableClock(123),
            Step::EnableClock(122),
            Step::DeassertReset(110),
            Step::DeassertReset(109)
        ]
    );
    assert_eq!((plan.skipped, plan.truncated), (0, false));
    let empty = DevicePlan::from_specifiers(DeviceProperties::default(), provider).unwrap();
    assert!(empty.plan().is_empty());
    assert_eq!((empty.skipped, empty.truncated), (0, false));
    let clocks = specifiers(&[(1, 1), (1, 2), (1, 3), (1, 4), (4, 5)]);
    let resets = specifiers(&[(1, 6)]);
    let over =
        DevicePlan::from_specifiers(properties(Some(&clocks), Some(&resets)), provider).unwrap();
    assert_eq!(over.plan().len(), MAXIMUM_DEVICE_STEPS);
    assert_eq!((over.skipped, over.truncated), (1, true));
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
    let found = WindowLocation::from_regions(
        &SYSTEM_TOP_GROUP_WINDOW.spellings[0],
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
        }
    );
    assert_eq!(
        WindowLocation::from_regions(&SYSTEM_TOP_GROUP_WINDOW.spellings[0], &[], None),
        Err(Error::NoRegisterEntries)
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
    let system_top_group =
        WindowLocation::from_regions(&SYSTEM_TOP_GROUP_WINDOW.spellings[1], &regions, Some(names))
            .unwrap();
    assert_eq!(
        (
            system_top_group.base_physical_address,
            system_top_group.compatible
        ),
        (
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
            Some(COMPATIBLE_VENDOR_CLOCK_GENERATOR)
        )
    );
    let always_on =
        WindowLocation::from_regions(&ALWAYS_ON_WINDOW.spellings[1], &regions, Some(names))
            .unwrap();
    assert_eq!(
        (always_on.base_physical_address, always_on.size_bytes),
        (ALWAYS_ON_BASE_PHYSICAL_ADDRESS, ALWAYS_ON_SIZE_BYTES)
    );
    let system =
        WindowLocation::from_regions(&SYSTEM_WINDOW.spellings[1], &regions, Some(names)).unwrap();
    assert_eq!(system.base_physical_address, SYSTEM_BASE_PHYSICAL_ADDRESS);
    let reset_window = WindowLocation::from_regions(
        &SYSTEM_TOP_GROUP_WINDOW.spellings[2],
        &regions,
        Some(b"syscrg\0stgcrg\0aoncrg\0"),
    )
    .unwrap();
    assert_eq!(
        (reset_window.base_physical_address, reset_window.compatible),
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
    let vendor = &SYSTEM_TOP_GROUP_WINDOW.spellings[1];
    // No `reg-names`, and `reg-names` without the entry.
    assert_eq!(
        WindowLocation::from_regions(vendor, &regions, None),
        Err(Error::RegisterNamesAbsent)
    );
    assert_eq!(
        WindowLocation::from_regions(vendor, &regions, Some(b"sys\0aon\0")),
        Err(Error::RegisterNameNotFound)
    );
    // "stg" names index 2 of a two-entry `reg`: one past the end, never read.
    assert_eq!(
        WindowLocation::from_regions(vendor, &regions, Some(b"sys\0aon\0stg\0")),
        Err(Error::RegisterNamePastEntries {
            index: 2,
            entries: 2,
        })
    );
    // No `reg` at all is refused whatever `reg-names` says.
    assert_eq!(
        WindowLocation::from_regions(vendor, &[], Some(b"stg\0")),
        Err(Error::NoRegisterEntries)
    );
}

#[test]
fn each_window_tries_the_upstream_tree_first_and_falls_back_to_the_published_constant() {
    for (window, upstream, base) in [
        (
            SYSTEM_TOP_GROUP_WINDOW,
            COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR,
            SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
        ),
        (
            ALWAYS_ON_WINDOW,
            COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR,
            ALWAYS_ON_BASE_PHYSICAL_ADDRESS,
        ),
        (
            SYSTEM_WINDOW,
            COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR,
            SYSTEM_BASE_PHYSICAL_ADDRESS,
        ),
    ] {
        assert_eq!(window.spellings[0].compatible, upstream);
        assert_eq!(window.spellings[0].window, None);
        assert_eq!(
            window.spellings[1].compatible,
            COMPATIBLE_VENDOR_CLOCK_GENERATOR
        );
        assert_eq!(
            window.spellings[2].compatible,
            COMPATIBLE_VENDOR_RESET_GENERATOR
        );
        assert_eq!(
            window.fallback(),
            WindowLocation {
                base_physical_address: base,
                size_bytes: 0x1_0000,
                from_tree: false,
                compatible: None,
            }
        );
    }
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
        Ok(Some(
            GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX
        ))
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
        Ok(Some(Step::SelectParent {
            clock: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
            parent: 0,
        }))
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
            clocks: 1,
            parents: 2,
        },
    );
    // A provider the lookup does not know, the binding's "leave this one" phandle 0 and a
    // two-cell provider.
    for phandle in [0x99, 0, 5] {
        refused(
            &gmac0_transmit,
            &specifiers(&[(phandle, 4)]),
            Error::ProviderNotOneCell {
                property: "assigned-clock-parents",
                phandle,
            },
        );
    }
    refused(
        &specifiers(&[(5, 5)]),
        &rmii,
        Error::ProviderNotOneCell {
            property: "assigned-clocks",
            phandle: 5,
        },
    );
    // A parent that is neither of the mux's inputs: a one-cell provider that is neither
    // generator (giving the system generator's gigabit clock id, which is no parent unless
    // syscrg answers it), the always-on generator's clock 3 and the system generator's clock 4.
    for (phandle, id) in [
        (6, 4),
        (2, SYSCLK_GMAC0_GTXCLK),
        (ALWAYS_ON_PHANDLE, 3),
        (SYSTEM_PHANDLE, 4),
    ] {
        refused(
            &gmac0_transmit,
            &specifiers(&[(phandle, id)]),
            Error::TransmitParentNotAnInput { phandle, id },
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
    let errors: [Error<LookupFailed>; 12] = [
        Error::Lookup {
            source: LookupFailed,
        },
        Error::PartialSpecifier {
            property: "clocks",
            length_bytes: 7,
        },
        Error::ProviderNotOneCell {
            property: "resets",
            phandle: 5,
        },
        Error::MoreParentsThanClocks {
            clocks: 1,
            parents: 2,
        },
        Error::TransmitClockAssignedTwice,
        Error::TransmitParentNotAnInput { phandle: 4, id: 3 },
        Error::NoRegisterEntries,
        Error::RegisterNamesAbsent,
        Error::RegisterNameNotFound,
        Error::RegisterNamePastEntries {
            index: 2,
            entries: 2,
        },
        Error::ParentTooWide { parent: 64 },
        Error::DividerTooWide {
            divider: 0x0100_0000,
        },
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
        "the phandle lookup failed: 7"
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
    let refused: Error<LookupFailed> = Error::NoRegisterEntries;
    assert!(refused.source().is_none());
}

// The PCI Express bring-up plans.

#[test]
fn each_pci_express_plan_stays_in_its_domain_and_names_only_its_own_ports_ids() {
    for s in PCI_EXPRESS_SYSTEM_BRING_UP {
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
        assert_eq!(plan.len(), 9);
        let clocks: Vec<u32> = plan
            .iter()
            .filter_map(|s| match *s {
                Step::EnableClock(i) => Some(i),
                _ => None,
            })
            .collect();
        let resets: Vec<u32> = plan
            .iter()
            .filter_map(|s| match *s {
                Step::DeassertReset(i) => Some(i),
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
            assert!(SYSTEM_TOP_GROUP.clock_offset(i).is_some());
        }
        for i in resets {
            assert!(SYSTEM_TOP_GROUP.reset_bit(i).is_some());
        }
    }
}
