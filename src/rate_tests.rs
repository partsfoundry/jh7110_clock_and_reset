//! Host tests for the rate tree: the tables' shape, the general function, and the chains the crate
//! already named.

use crate::*;

/// **The rates a test hands the table**: the oscillator, three PLLs and every board clock at a
/// value that makes a missing root obvious.
fn test_rates() -> ClockSourceRates {
    let mut board_hertz = [0u64; BoardClock::COUNT];
    let mut index = 0;
    while index < board_hertz.len() {
        board_hertz[index] = 50_000_000 + index as u64;
        index += 1;
    }
    ClockSourceRates {
        oscillator_hertz: 24_000_000,
        phase_locked_loop_0_hertz: 1_000_000_000,
        phase_locked_loop_1_hertz: 1_000_000_000,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_hertz,
    }
}

/// The words of a SYS chain, at the numbers the table gives them.
fn system_words(words: &[u32; 144]) -> ClockWords<'_> {
    ClockWords::new(words, &[], &[])
}

/// A definition's parents without the padding.
fn parents(definition: &ClockDefinition) -> &[RateClock] {
    &definition.parents[..definition.parent_count as usize]
}

#[test]
fn each_rate_tree_holds_one_definition_per_clock_and_every_parent_is_in_a_tree() {
    assert_eq!(SYSTEM_CLOCK_TREE.len(), SYSTEM.clock_count() as usize);
    assert_eq!(
        SYSTEM_TOP_GROUP_CLOCK_TREE.len(),
        SYSTEM_TOP_GROUP.clock_count() as usize
    );
    assert_eq!(ALWAYS_ON_CLOCK_TREE.len(), ALWAYS_ON.clock_count() as usize);

    let trees = [
        &SYSTEM_CLOCK_TREE[..],
        &SYSTEM_TOP_GROUP_CLOCK_TREE[..],
        &ALWAYS_ON_CLOCK_TREE[..],
    ];
    for tree in trees {
        for definition in tree {
            assert!(!parents(definition).is_empty());
            assert!(!definition.name.is_empty());
            assert!(definition.multiplexer_width <= 6);
            assert!(definition.divider_width <= 24);
            if definition.multiplexer_width == 0 {
                assert_eq!(parents(definition).len(), 1);
            } else {
                let choices = 1usize << definition.multiplexer_width;
                assert!(parents(definition).len() <= choices);
            }
            for parent in parents(definition) {
                match *parent {
                    RateClock::System(index) => {
                        assert!((index as usize) < SYSTEM_CLOCK_TREE.len());
                    }
                    RateClock::SystemTopGroup(index) => {
                        assert!((index as usize) < SYSTEM_TOP_GROUP_CLOCK_TREE.len());
                    }
                    RateClock::AlwaysOn(index) => {
                        assert!((index as usize) < ALWAYS_ON_CLOCK_TREE.len());
                    }
                    RateClock::PhaseLockedLoop(number) => assert!(number <= 2),
                    RateClock::Board(board) => assert!((board as usize) < BoardClock::COUNT),
                    RateClock::Oscillator => {}
                }
            }
        }
    }
}

#[test]
fn every_clock_in_every_tree_reaches_a_root_within_the_bound() {
    let rates = test_rates();
    let words = ClockWords::new(&[], &[], &[]);
    for index in 0..SYSTEM_CLOCK_TREE.len() {
        assert_ne!(
            clock_hertz(RateClock::System(index as u32), &words, &rates),
            0,
            "SYS clock {index}"
        );
    }
    for index in 0..SYSTEM_TOP_GROUP_CLOCK_TREE.len() {
        assert_ne!(
            clock_hertz(RateClock::SystemTopGroup(index as u32), &words, &rates),
            0,
            "STG clock {index}"
        );
    }
    for index in 0..ALWAYS_ON_CLOCK_TREE.len() {
        assert_ne!(
            clock_hertz(RateClock::AlwaysOn(index as u32), &words, &rates),
            0,
            "AON clock {index}"
        );
    }
}

#[test]
fn the_tables_name_the_three_special_cases_parents_and_widths() {
    assert_eq!(SYSTEM_CLOCK_TREE[5].name, "bus_root");
    assert_eq!(
        parents(&SYSTEM_CLOCK_TREE[5]),
        [RateClock::Oscillator, RateClock::PhaseLockedLoop(2)]
    );
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[5].multiplexer_width,
            SYSTEM_CLOCK_TREE[5].divider_width
        ),
        (1, 0)
    );

    assert_eq!(SYSTEM_CLOCK_TREE[7].name, "axi_cfg0");
    assert_eq!(parents(&SYSTEM_CLOCK_TREE[7]), [RateClock::System(5)]);
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[7].multiplexer_width,
            SYSTEM_CLOCK_TREE[7].divider_width
        ),
        (0, 2)
    );

    assert_eq!(SYSTEM_CLOCK_TREE[8].name, "stg_axiahb");
    assert_eq!(parents(&SYSTEM_CLOCK_TREE[8]), [RateClock::System(7)]);
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[8].multiplexer_width,
            SYSTEM_CLOCK_TREE[8].divider_width
        ),
        (0, 2)
    );

    assert_eq!(SYSTEM_CLOCK_TREE[11].name, "apb_bus");
    assert_eq!(parents(&SYSTEM_CLOCK_TREE[11]), [RateClock::System(8)]);
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[11].multiplexer_width,
            SYSTEM_CLOCK_TREE[11].divider_width
        ),
        (0, 4)
    );

    assert_eq!(SYSTEM_CLOCK_TREE[93].name, "sdio0_sdcard");
    assert_eq!(parents(&SYSTEM_CLOCK_TREE[93]), [RateClock::System(7)]);
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[93].multiplexer_width,
            SYSTEM_CLOCK_TREE[93].divider_width
        ),
        (0, 4)
    );

    assert_eq!(SYSTEM_CLOCK_TREE[143].name, "i2c5_apb");
    assert_eq!(parents(&SYSTEM_CLOCK_TREE[143]), [RateClock::System(11)]);
    assert_eq!(
        (
            SYSTEM_CLOCK_TREE[143].multiplexer_width,
            SYSTEM_CLOCK_TREE[143].divider_width
        ),
        (0, 0)
    );
}

#[test]
fn the_general_function_reproduces_the_three_special_cases() {
    // The same words the crate's own rate tests use: PLL2 at 1.188 GHz, then dividers 2, 2 and 6.
    let words = InterIntegratedCircuitClockWords {
        bus_root: 1 << 24,
        advanced_extensible_interface_configuration_0: 2,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 2,
        advanced_peripheral_bus_function: 6,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: (1 << 15)
            | (1 << 16)
            | (99 << 17),
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 2,
    };
    let mut system = [0u32; 144];
    system[5] = words.bus_root;
    system[7] = words.advanced_extensible_interface_configuration_0;
    system[8] = words.system_top_group_advanced_extensible_interface_advanced_high_performance_bus;
    system[11] = words.advanced_peripheral_bus_function;
    let clock_words = system_words(&system);
    let rates = ClockSourceRates {
        oscillator_hertz: OSCILLATOR_HERTZ,
        phase_locked_loop_0_hertz: 0,
        phase_locked_loop_1_hertz: 0,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_hertz: [0; BoardClock::COUNT],
    };
    assert_eq!(inter_integrated_circuit_5_clock_hertz(&words), 49_500_000);
    assert_eq!(
        clock_hertz(RateClock::system(SYSCLK_I2C5_APB), &clock_words, &rates),
        49_500_000
    );
    assert_eq!(
        advanced_extensible_interface_configuration_0_hertz(&words),
        1_188_000_000 / 2
    );
    assert_eq!(
        clock_hertz(
            RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
            &clock_words,
            &rates,
        ),
        594_000_000
    );
    // The card clock's own divider is on its word, not in the parent chain.
    system[93] = 8;
    let card_words = system_words(&system);
    assert_eq!(
        clock_hertz(
            RateClock::system(SYSTEM_CLOCK_SD_IO_0_SD_CARD),
            &card_words,
            &rates,
        ),
        74_250_000
    );
}

#[test]
fn gmac0_transmit_follows_either_parent_across_the_two_domains() {
    let rates = test_rates();
    let mut system = [0u32; 109];
    system[108] = 5; // `gmac0_gtxclk`: PLL0 over 5.
    let mut always_on = [0u32; 6];
    always_on[4] = 2; // `gmac0_rmii_rtx`: the board's RMII reference over 2.
    always_on[5] = 0; // `gmac0_tx` selects `gmac0_gtxclk`.
    let gtx_words = ClockWords::new(&system, &[], &always_on);
    assert_eq!(
        clock_hertz(
            RateClock::always_on(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
            &gtx_words,
            &rates
        ),
        1_000_000_000 / 5
    );
    always_on[5] = 1 << 24; // `gmac0_tx` selects `gmac0_rmii_rtx`.
    let rmii_words = ClockWords::new(&system, &[], &always_on);
    assert_eq!(
        clock_hertz(
            RateClock::always_on(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
            &rmii_words,
            &rates
        ),
        rates.board_hertz[BoardClock::Gmac0ReducedMediaIndependentInterfaceReference as usize] / 2
    );
}

#[test]
fn a_clock_past_the_table_answers_zero() {
    let rates = test_rates();
    let words = ClockWords::new(&[], &[], &[]);
    assert_eq!(
        clock_hertz(
            RateClock::System(SYSTEM_CLOCK_TREE.len() as u32),
            &words,
            &rates
        ),
        0
    );
    assert_eq!(
        clock_hertz(
            RateClock::SystemTopGroup(SYSTEM_TOP_GROUP_CLOCK_TREE.len() as u32),
            &words,
            &rates
        ),
        0
    );
    assert_eq!(
        clock_hertz(
            RateClock::AlwaysOn(ALWAYS_ON_CLOCK_TREE.len() as u32),
            &words,
            &rates
        ),
        0
    );
}

#[test]
fn a_word_outside_the_slices_and_a_zero_divider_both_read_as_one() {
    let rates = test_rates();
    // No word at all: every divider is one and `bus_root` selects the oscillator.
    assert_eq!(
        clock_hertz(
            RateClock::System(7),
            &ClockWords::new(&[], &[], &[]),
            &rates
        ),
        24_000_000
    );
    // A word whose divider field reads zero still divides by one.
    let mut system = [0u32; 8];
    system[5] = 0;
    system[7] = 0;
    assert_eq!(
        clock_hertz(
            RateClock::System(7),
            &ClockWords::new(&system, &[], &[]),
            &rates
        ),
        24_000_000
    );
}

#[test]
fn the_root_constructors_and_an_empty_word_slice_answer_their_inputs() {
    let rates = ClockSourceRates::new(24_000_000);
    assert_eq!(rates.oscillator_hertz, 24_000_000);
    assert_eq!(rates.phase_locked_loop_0_hertz, 0);
    assert_eq!(rates.phase_locked_loop_1_hertz, 0);
    assert_eq!(rates.phase_locked_loop_2_hertz, 0);
    assert_eq!(rates.board_hertz, [0; BoardClock::COUNT]);
    assert_eq!(
        RateClock::system_top_group(STGCLK_SECURITY_AHB),
        RateClock::SystemTopGroup(STGCLK_SECURITY_AHB.index())
    );
    let words = ClockWords::new(&[], &[], &[]);
    assert_eq!(words.word(RateClock::Oscillator), 0);
    assert_eq!(words.word(RateClock::PhaseLockedLoop(0)), 0);
    assert_eq!(
        clock_hertz(RateClock::Oscillator, &words, &rates),
        24_000_000
    );
    assert_eq!(
        clock_hertz(
            RateClock::Board(BoardClock::RealTimeClockOscillator),
            &words,
            &rates
        ),
        0
    );
}

#[test]
fn each_words_slice_reads_its_own_domain() {
    let system = [11u32, 12];
    let system_top_group = [21u32, 22];
    let always_on = [31u32, 32];
    let words = ClockWords::new(&system, &system_top_group, &always_on);
    assert_eq!(words.word(RateClock::System(1)), 12);
    assert_eq!(words.word(RateClock::SystemTopGroup(1)), 22);
    assert_eq!(words.word(RateClock::AlwaysOn(1)), 32);
}

#[test]
fn a_four_input_multiplexer_reads_only_its_own_field() {
    let rates = test_rates();
    let mut system = [0u32; 44];
    // `ddr_bus` has four inputs in a two-bit field, so value 4 is input 0 after the mask.
    system[43] = 4 << 24;
    assert_eq!(
        clock_hertz(
            RateClock::System(43),
            &ClockWords::new(&system, &[], &[]),
            &rates,
        ),
        24_000_000
    );
}
