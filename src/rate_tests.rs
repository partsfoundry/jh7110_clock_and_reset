//! Host tests for the rate tree: the tables' shape, the general function, its refusals, and the
//! chains the crate already named.

use crate::*;

/// **The rates a test hands the table**: the oscillator, three PLLs and every board clock at a
/// value that makes a missing source obvious.
fn test_rates() -> ClockSourceRates {
    let mut board_clock_hertz = [0u64; BoardClock::COUNT];
    let mut index = 0;
    while index < board_clock_hertz.len() {
        board_clock_hertz[index] = 50_000_000 + index as u64;
        index += 1;
    }
    ClockSourceRates {
        oscillator_hertz: 24_000_000,
        phase_locked_loop_0_hertz: 1_000_000_000,
        phase_locked_loop_1_hertz: 1_000_000_000,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_clock_hertz,
    }
}

/// The words of a SYS chain, at the numbers the table gives them.
fn system_words(words: &[u32]) -> ClockWords<'_> {
    ClockWords::new().with_system(words)
}

/// A table entry's divider width, zero when it has none; `None` when the format is unsettled.
fn divider_width(definition: &ClockDefinition) -> Option<u8> {
    match definition.divider {
        rate::Divider::None => Some(0),
        rate::Divider::Field { width } => Some(width),
        rate::Divider::Unsettled => None,
    }
}

/// The three universal asynchronous receiver-transmitter (UART) core clocks whose divider format the sources disagree on.
const UNSETTLED_UART_CORES: [u32; 3] = [152, 154, 156];

#[test]
fn each_rate_tree_holds_one_definition_per_clock_and_every_parent_is_in_a_tree() {
    assert_eq!(SYSTEM_CLOCK_TREE.len(), SYSTEM.clock_count() as usize);
    assert_eq!(
        SYSTEM_TOP_GROUP_CLOCK_TREE.len(),
        SYSTEM_TOP_GROUP.clock_count() as usize
    );
    assert_eq!(ALWAYS_ON_CLOCK_TREE.len(), ALWAYS_ON.clock_count() as usize);
    assert_eq!(
        IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE.len(),
        IMAGE_SIGNAL_PROCESSOR.clock_count() as usize
    );
    assert_eq!(
        VIDEO_OUTPUT_CLOCK_TREE.len(),
        VIDEO_OUTPUT.clock_count() as usize
    );

    let trees = [
        &SYSTEM_CLOCK_TREE[..],
        &SYSTEM_TOP_GROUP_CLOCK_TREE[..],
        &ALWAYS_ON_CLOCK_TREE[..],
        &IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE[..],
        &VIDEO_OUTPUT_CLOCK_TREE[..],
    ];
    for tree in trees {
        for definition in tree {
            assert!(!definition.parents.is_empty());
            assert!(!definition.name.is_empty());
            assert!(definition.multiplexer_width <= 6);
            if let Some(width) = divider_width(definition) {
                assert!(width <= 24);
            }
            if definition.multiplexer_width == 0 {
                assert_eq!(definition.parents.len(), 1);
            } else {
                let choices = 1usize << definition.multiplexer_width;
                assert!(definition.parents.len() <= choices);
            }
            for parent in definition.parents {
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
                    RateClock::ImageSignalProcessor(index) => {
                        assert!((index as usize) < IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE.len());
                    }
                    RateClock::VideoOutput(index) => {
                        assert!((index as usize) < VIDEO_OUTPUT_CLOCK_TREE.len());
                    }
                    RateClock::PhaseLockedLoop(number) => assert!(number <= 2),
                    RateClock::Board(board) => assert!((board as usize) < BoardClock::COUNT),
                    RateClock::Oscillator => {}
                }
            }
        }
    }
}

/// **How many clocks the chain from `clock` visits** when every multiplexer selects `input` (or
/// its last input, when it has fewer).
fn chain_length(clock: RateClock, input: usize) -> usize {
    let mut clock = clock;
    let mut length = 0;
    loop {
        let definition = match clock {
            RateClock::System(index) => &SYSTEM_CLOCK_TREE[index as usize],
            RateClock::SystemTopGroup(index) => &SYSTEM_TOP_GROUP_CLOCK_TREE[index as usize],
            RateClock::AlwaysOn(index) => &ALWAYS_ON_CLOCK_TREE[index as usize],
            RateClock::ImageSignalProcessor(index) => {
                &IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE[index as usize]
            }
            RateClock::VideoOutput(index) => &VIDEO_OUTPUT_CLOCK_TREE[index as usize],
            _ => return length,
        };
        length += 1;
        assert!(length <= 64, "a cycle through {clock:?}");
        clock = definition.parents[input.min(definition.parents.len() - 1)];
    }
}

/// A domain's `RateClock` constructor from a clock number.
type NumberedClock = fn(u32) -> RateClock;

#[test]
fn every_chain_ends_within_the_bound() {
    let mut longest = 0;
    let trees: [(&[ClockDefinition], NumberedClock); 5] = [
        (&SYSTEM_CLOCK_TREE, RateClock::System),
        (&SYSTEM_TOP_GROUP_CLOCK_TREE, RateClock::SystemTopGroup),
        (&ALWAYS_ON_CLOCK_TREE, RateClock::AlwaysOn),
        (
            &IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE,
            RateClock::ImageSignalProcessor,
        ),
        (&VIDEO_OUTPUT_CLOCK_TREE, RateClock::VideoOutput),
    ];
    for (tree, make) in trees {
        for index in 0..tree.len() {
            for input in 0..4 {
                longest = longest.max(chain_length(make(index as u32), input));
            }
        }
    }
    assert_eq!(longest, 7);
    assert!(longest < rate::MAXIMUM_RATE_CHAIN_ENTRIES);
}

#[test]
fn every_clock_in_every_tree_reaches_a_root_with_every_word_dividing_by_one() {
    let rates = test_rates();
    // Every word reads input 0 and a divider of one.
    let system = [1u32; 190];
    let system_top_group = [1u32; 29];
    let always_on = [1u32; 14];
    let image_signal_processor = [1u32; 14];
    let video_output = [1u32; 18];
    let words = ClockWords::new()
        .with_system(&system)
        .with_system_top_group(&system_top_group)
        .with_always_on(&always_on)
        .with_image_signal_processor(&image_signal_processor)
        .with_video_output(&video_output);
    for index in 0..SYSTEM_CLOCK_TREE.len() as u32 {
        let answer = clock_hertz(RateClock::System(index), &words, &rates);
        if UNSETTLED_UART_CORES.contains(&index) {
            assert_eq!(
                answer,
                Err(RateError::DividerFormatUnsettled {
                    clock: RateClock::System(index)
                })
            );
        } else {
            assert!(answer.is_ok(), "SYS clock {index}: {answer:?}");
        }
    }
    for index in 0..SYSTEM_TOP_GROUP_CLOCK_TREE.len() as u32 {
        let answer = clock_hertz(RateClock::SystemTopGroup(index), &words, &rates);
        assert!(answer.is_ok(), "STG clock {index}: {answer:?}");
    }
    for index in 0..ALWAYS_ON_CLOCK_TREE.len() as u32 {
        let answer = clock_hertz(RateClock::AlwaysOn(index), &words, &rates);
        assert!(answer.is_ok(), "AON clock {index}: {answer:?}");
    }
    for index in 0..IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE.len() as u32 {
        let answer = clock_hertz(RateClock::ImageSignalProcessor(index), &words, &rates);
        assert!(answer.is_ok(), "ISP clock {index}: {answer:?}");
    }
    for index in 0..VIDEO_OUTPUT_CLOCK_TREE.len() as u32 {
        let answer = clock_hertz(RateClock::VideoOutput(index), &words, &rates);
        assert!(answer.is_ok(), "VOUT clock {index}: {answer:?}");
    }
}

#[test]
fn the_tables_name_the_three_special_cases_parents_and_widths() {
    let cases: [(usize, &str, &[RateClock], u8, u8); 6] = [
        (
            5,
            "bus_root",
            &[RateClock::Oscillator, RateClock::PhaseLockedLoop(2)],
            1,
            0,
        ),
        (7, "axi_cfg0", &[RateClock::System(5)], 0, 2),
        (8, "stg_axiahb", &[RateClock::System(7)], 0, 2),
        (11, "apb_bus", &[RateClock::System(8)], 0, 4),
        (93, "sdio0_sdcard", &[RateClock::System(7)], 0, 4),
        (143, "i2c5_apb", &[RateClock::System(11)], 0, 0),
    ];
    for (index, name, parents, multiplexer_width, divider) in cases {
        let definition = &SYSTEM_CLOCK_TREE[index];
        assert_eq!(definition.name, name);
        assert_eq!(definition.parents, parents);
        assert_eq!(definition.multiplexer_width, multiplexer_width);
        assert_eq!(divider_width(definition), Some(divider));
    }
    for index in UNSETTLED_UART_CORES {
        let definition = &SYSTEM_CLOCK_TREE[index as usize];
        assert!(definition.name.starts_with("uart") && definition.name.ends_with("_core"));
        assert_eq!(definition.divider, rate::Divider::Unsettled);
    }
}

#[test]
fn the_isp_and_vout_tables_name_every_parent_and_width() {
    let dvp = RateClock::Board(BoardClock::DigitalVideoPortClockExternal);
    let pixel =
        RateClock::Board(BoardClock::HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal);
    let isp_cases: [(usize, &str, &[RateClock], u8, u8); 14] = [
        (0, "dom4_apb_func", &[RateClock::System(52)], 0, 4),
        (1, "mipi_rx0_pxl", &[RateClock::System(51)], 0, 4),
        (2, "dvp_inv", &[dvp], 0, 0),
        (3, "m31dphy_cfg_in", &[RateClock::System(51)], 0, 5),
        (4, "m31dphy_ref_in", &[RateClock::System(51)], 0, 5),
        (5, "m31dphy_tx_esc_lan0", &[RateClock::System(51)], 0, 6),
        (6, "vin_apb", &[RateClock::ImageSignalProcessor(0)], 0, 0),
        (7, "vin_sys", &[RateClock::System(51)], 0, 4),
        (
            8,
            "vin_pixel_if0",
            &[RateClock::ImageSignalProcessor(1)],
            0,
            0,
        ),
        (
            9,
            "vin_pixel_if1",
            &[RateClock::ImageSignalProcessor(1)],
            0,
            0,
        ),
        (
            10,
            "vin_pixel_if2",
            &[RateClock::ImageSignalProcessor(1)],
            0,
            0,
        ),
        (
            11,
            "vin_pixel_if3",
            &[RateClock::ImageSignalProcessor(1)],
            0,
            0,
        ),
        (
            12,
            "vin_p_axi_wr",
            &[
                RateClock::ImageSignalProcessor(1),
                RateClock::ImageSignalProcessor(2),
            ],
            1,
            0,
        ),
        (
            13,
            "ispv2_top_wrapper_c",
            &[
                RateClock::ImageSignalProcessor(1),
                RateClock::ImageSignalProcessor(2),
            ],
            1,
            0,
        ),
    ];
    for (index, name, parents, multiplexer_width, divider) in isp_cases {
        let definition = &IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE[index];
        assert_eq!(definition.name, name, "ISP clock {index}");
        assert_eq!(definition.parents, parents, "ISP clock {index}");
        assert_eq!(
            definition.multiplexer_width, multiplexer_width,
            "ISP clock {index}"
        );
        assert_eq!(
            divider_width(definition),
            Some(divider),
            "ISP clock {index}"
        );
    }
    let vout_cases: [(usize, &str, &[RateClock], u8, u8); 18] = [
        (0, "apb", &[RateClock::System(61)], 0, 4),
        (1, "dc8200_pix", &[RateClock::System(58)], 0, 6),
        (2, "dsi_sys", &[RateClock::System(58)], 0, 5),
        (3, "tx_esc", &[RateClock::System(61)], 0, 5),
        (4, "dc8200_axi", &[RateClock::System(62)], 0, 0),
        (5, "dc8200_core", &[RateClock::System(62)], 0, 0),
        (6, "dc8200_ahb", &[RateClock::System(61)], 0, 0),
        (7, "dc8200_pix0", &[RateClock::VideoOutput(1), pixel], 1, 0),
        (8, "dc8200_pix1", &[RateClock::VideoOutput(1), pixel], 1, 0),
        (
            9,
            "dom_vout_top_lcd",
            &[RateClock::VideoOutput(7), RateClock::VideoOutput(8)],
            1,
            0,
        ),
        (10, "dsiTx_apb", &[RateClock::VideoOutput(2)], 0, 0),
        (11, "dsiTx_sys", &[RateClock::VideoOutput(2)], 0, 0),
        (12, "dsiTx_dpi", &[RateClock::VideoOutput(1), pixel], 1, 0),
        (13, "dsiTx_txesc", &[RateClock::VideoOutput(3)], 0, 0),
        (14, "mipitx_dphy_txesc", &[RateClock::VideoOutput(3)], 0, 0),
        (15, "hdmi_tx_mclk", &[RateClock::System(63)], 0, 0),
        (16, "hdmi_tx_bclk", &[RateClock::System(165)], 0, 0),
        (17, "hdmi_tx_sys", &[RateClock::VideoOutput(0)], 0, 0),
    ];
    for (index, name, parents, multiplexer_width, divider) in vout_cases {
        let definition = &VIDEO_OUTPUT_CLOCK_TREE[index];
        assert_eq!(definition.name, name, "VOUT clock {index}");
        assert_eq!(definition.parents, parents, "VOUT clock {index}");
        assert_eq!(
            definition.multiplexer_width, multiplexer_width,
            "VOUT clock {index}"
        );
        assert_eq!(
            divider_width(definition),
            Some(divider),
            "VOUT clock {index}"
        );
    }
}

#[test]
fn an_isp_and_a_vout_clock_follow_their_chains_across_domains() {
    let rates = test_rates();
    // `dom4_apb_func` (ISP 0) divides `isp_top_axi` (SYS 52), a gate off `isp_axi` (SYS 21),
    // which divides PLL2 by its field.
    let mut system = [1u32; 53];
    system[21] = 2;
    let mut image_signal_processor = [1u32; 14];
    image_signal_processor[0] = 2;
    let words = ClockWords::new()
        .with_system(&system)
        .with_image_signal_processor(&image_signal_processor);
    assert_eq!(
        clock_hertz(
            RateClock::image_signal_processor(
                IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION
            ),
            &words,
            &rates
        ),
        Ok(1_188_000_000 / 2 / 2)
    );
    // `dc8200_pix0` (VOUT 7) selecting the board's HDMI transmit pixel clock.
    let mut video_output = [1u32; 18];
    video_output[7] = 1 << 24;
    let words = ClockWords::new().with_video_output(&video_output);
    assert_eq!(
        clock_hertz(
            RateClock::video_output(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0),
            &words,
            &rates
        ),
        Ok(rates.board_clock_hertz
            [BoardClock::HighDefinitionMultimediaInterfaceTransmit0PixelClockExternal as usize])
    );
}

#[test]
fn the_general_function_agrees_with_the_published_functions_where_both_answer() {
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
    let rates = ClockSourceRates {
        oscillator_hertz: OSCILLATOR_HERTZ,
        phase_locked_loop_0_hertz: 0,
        phase_locked_loop_1_hertz: 0,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_clock_hertz: [0; BoardClock::COUNT],
    };
    assert_eq!(inter_integrated_circuit_5_clock_hertz(&words), 49_500_000);
    assert_eq!(
        clock_hertz(
            RateClock::system(SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
            &system_words(&system),
            &rates
        ),
        Ok(49_500_000)
    );
    assert_eq!(
        advanced_extensible_interface_configuration_0_hertz(&words),
        594_000_000
    );
    assert_eq!(
        clock_hertz(
            RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
            &system_words(&system),
            &rates,
        ),
        Ok(594_000_000)
    );
    // The card clock's own divider is on its word, not in the parent chain.
    system[93] = 8;
    assert_eq!(
        clock_hertz(
            RateClock::system(SYSTEM_CLOCK_SD_IO_0_SD_CARD),
            &system_words(&system),
            &rates,
        ),
        Ok(74_250_000)
    );
}

#[test]
fn a_zero_divider_is_refused_where_the_published_functions_divide_by_one() {
    let words = InterIntegratedCircuitClockWords {
        bus_root: 0,
        advanced_extensible_interface_configuration_0: 0,
        system_top_group_advanced_extensible_interface_advanced_high_performance_bus: 0,
        advanced_peripheral_bus_function: 0,
        phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: 0,
        phase_locked_loop_2_post_divider_1_word: 0,
        phase_locked_loop_2_pre_divider_word: 0,
    };
    // 0.1.0's reading, unchanged: a zero field divides by one.
    assert_eq!(
        advanced_extensible_interface_configuration_0_hertz(&words),
        24_000_000
    );
    assert_eq!(inter_integrated_circuit_5_clock_hertz(&words), 24_000_000);
    assert_eq!(one_based_divider(0, 2), 1);
    // The general function refuses the same words.
    let system = [0u32; 8];
    assert_eq!(
        clock_hertz(
            RateClock::System(7),
            &system_words(&system),
            &ClockSourceRates::new(24_000_000)
        ),
        Err(RateError::ZeroDivider {
            clock: RateClock::System(7)
        })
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
    let gtx_words = ClockWords::new()
        .with_system(&system)
        .with_always_on(&always_on);
    assert_eq!(
        clock_hertz(
            RateClock::always_on(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
            &gtx_words,
            &rates
        ),
        Ok(1_000_000_000 / 5)
    );
    always_on[5] = 1 << 24; // `gmac0_tx` selects `gmac0_rmii_rtx`.
    let rmii_words = ClockWords::new()
        .with_system(&system)
        .with_always_on(&always_on);
    assert_eq!(
        clock_hertz(
            RateClock::always_on(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
            &rmii_words,
            &rates
        ),
        Ok(rates.board_clock_hertz
            [BoardClock::Gmac0ReducedMediaIndependentInterfaceReferenceInput as usize]
            / 2)
    );
}

#[test]
fn a_clock_in_no_table_is_refused() {
    let rates = test_rates();
    let words = ClockWords::new();
    for clock in [
        RateClock::System(SYSTEM_CLOCK_TREE.len() as u32),
        RateClock::SystemTopGroup(SYSTEM_TOP_GROUP_CLOCK_TREE.len() as u32),
        RateClock::AlwaysOn(ALWAYS_ON_CLOCK_TREE.len() as u32),
        RateClock::ImageSignalProcessor(IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE.len() as u32),
        RateClock::VideoOutput(VIDEO_OUTPUT_CLOCK_TREE.len() as u32),
        RateClock::PhaseLockedLoop(3),
    ] {
        assert_eq!(
            clock_hertz(clock, &words, &rates),
            Err(RateError::UnknownClock { clock })
        );
    }
}

#[test]
fn a_word_past_the_slices_is_refused_unless_the_clock_reads_no_field() {
    let rates = test_rates();
    // `axi_cfg0` has a divider, and no SYS word was given.
    assert_eq!(
        clock_hertz(RateClock::System(7), &ClockWords::new(), &rates),
        Err(RateError::WordNotSupplied {
            clock: RateClock::System(7)
        })
    );
    // `gmac0_tx` (AON 5) selects `gmac0_gtxclk` (SYS 108), whose divider word is past the SYS
    // words given.
    let system = [1u32; 8];
    let always_on = [0u32; 6];
    assert_eq!(
        clock_hertz(
            RateClock::AlwaysOn(5),
            &ClockWords::new()
                .with_system(&system)
                .with_always_on(&always_on),
            &rates
        ),
        Err(RateError::WordNotSupplied {
            clock: RateClock::System(108)
        })
    );
    // `uart0_core` is a gate off the oscillator: it reads no field, so it needs no word.
    assert_eq!(
        clock_hertz(RateClock::System(146), &ClockWords::new(), &rates),
        Ok(24_000_000)
    );
    // `i2c5_apb` is a gate too; the chain above it reads every word it needs.
    let mut chain = [1u32; 144];
    chain[143] = 0;
    assert_eq!(
        clock_hertz(RateClock::System(143), &system_words(&chain), &rates),
        Ok(24_000_000)
    );
    assert_eq!(
        clock_hertz(RateClock::System(7), &system_words(&system), &rates),
        Ok(24_000_000)
    );
}

#[test]
fn a_zero_divider_anywhere_on_the_chain_is_refused_at_its_clock() {
    let rates = test_rates();
    // `stg_axiahb` (8) is fine; its parent `axi_cfg0` (7) reads zero.
    let mut system = [1u32; 9];
    system[7] = 0;
    assert_eq!(
        clock_hertz(RateClock::System(8), &system_words(&system), &rates),
        Err(RateError::ZeroDivider {
            clock: RateClock::System(7)
        })
    );
    // Bits outside the divider field do not make it nonzero.
    system[7] = 0xff00_0000;
    assert_eq!(
        clock_hertz(RateClock::System(7), &system_words(&system), &rates),
        Err(RateError::ZeroDivider {
            clock: RateClock::System(7)
        })
    );
}

#[test]
fn review_scenario_a_a_multiplexer_value_past_the_inputs_is_refused() {
    let rates = test_rates();
    // `cpu_root` (0) has two inputs; its six-bit field reads 2.
    let system = [2u32 << 24];
    assert_eq!(
        clock_hertz(RateClock::System(0), &system_words(&system), &rates),
        Err(RateError::ParentNotAnInput {
            clock: RateClock::System(0),
            parent: 2
        })
    );
    // Input 1, PLL0, is accepted, and so is the field's last value refused at 63.
    let system = [1u32 << 24];
    assert_eq!(
        clock_hertz(RateClock::System(0), &system_words(&system), &rates),
        Ok(1_000_000_000)
    );
    let system = [63u32 << 24];
    assert_eq!(
        clock_hertz(RateClock::System(0), &system_words(&system), &rates),
        Err(RateError::ParentNotAnInput {
            clock: RateClock::System(0),
            parent: 63
        })
    );
}

#[test]
fn a_four_input_multiplexer_refuses_its_fifth_value() {
    let rates = test_rates();
    let mut system = [1u32; 44];
    // `ddr_bus` (43) has four inputs; the field reads 4.
    system[43] = 4 << 24;
    assert_eq!(
        clock_hertz(RateClock::System(43), &system_words(&system), &rates),
        Err(RateError::ParentNotAnInput {
            clock: RateClock::System(43),
            parent: 4
        })
    );
}

#[test]
fn review_scenario_b_the_divider_is_read_whole_as_clock_word_reads_it() {
    let rates = test_rates();
    // `cpu_core` (1) has a 3-bit divider in the drivers' tables; its field reads 8. `cpu_root`
    // (0) selects PLL0.
    let system = [1u32 << 24, 8];
    assert_eq!(ClockWord::from_bits(system[1]).divider(), 8);
    assert_eq!(
        clock_hertz(RateClock::System(1), &system_words(&system), &rates),
        Ok(1_000_000_000 / 8)
    );
    // The field's largest value divides by itself too.
    let system = [1u32 << 24, CLOCK_DIVIDER_MASK];
    assert_eq!(
        clock_hertz(RateClock::System(1), &system_words(&system), &rates),
        Ok(1_000_000_000 / u64::from(CLOCK_DIVIDER_MASK))
    );
}

#[test]
fn the_uart_cores_with_an_unsettled_divider_are_refused_at_the_reset_value() {
    let rates = test_rates();
    let mut system = [1u32; 157];
    for index in UNSETTLED_UART_CORES {
        // The manual's reset value, 2,560: 10 to the vendor U-Boot, 2,560 to Linux.
        system[index as usize] = 2560;
        assert_eq!(
            clock_hertz(RateClock::System(index), &system_words(&system), &rates),
            Err(RateError::DividerFormatUnsettled {
                clock: RateClock::System(index)
            })
        );
    }
}

#[test]
fn a_root_left_at_zero_is_refused() {
    let words = ClockWords::new();
    let rates = ClockSourceRates::new(24_000_000);
    for source in [
        RateClock::PhaseLockedLoop(0),
        RateClock::PhaseLockedLoop(1),
        RateClock::PhaseLockedLoop(2),
        RateClock::Board(BoardClock::RealTimeClockOscillator),
    ] {
        assert_eq!(
            clock_hertz(source, &words, &rates),
            Err(RateError::RateNotSupplied { source })
        );
    }
    assert_eq!(
        clock_hertz(RateClock::Oscillator, &words, &ClockSourceRates::new(0)),
        Err(RateError::RateNotSupplied {
            source: RateClock::Oscillator
        })
    );
    // `rtc_32k` (AON 12) selecting the board's RTC oscillator, which was not supplied.
    let always_on = [0u32; 13];
    assert_eq!(
        clock_hertz(
            RateClock::AlwaysOn(12),
            &ClockWords::new().with_always_on(&always_on),
            &rates
        ),
        Err(RateError::RateNotSupplied {
            source: RateClock::Board(BoardClock::RealTimeClockOscillator)
        })
    );
    // `cpu_root` selecting PLL0, which was not supplied.
    let system = [1u32 << 24];
    assert_eq!(
        clock_hertz(RateClock::System(0), &system_words(&system), &rates),
        Err(RateError::RateNotSupplied {
            source: RateClock::PhaseLockedLoop(0)
        })
    );
}

#[test]
fn a_chain_past_the_bound_is_refused() {
    let rates = test_rates();
    let system = [1u32; 12];
    // `apb_bus` (11) -> `stg_axiahb` (8) -> `axi_cfg0` (7) -> `bus_root` (5) -> oscillator.
    assert_eq!(
        rate::clock_hertz_within(RateClock::System(11), &system_words(&system), &rates, 4),
        Ok(24_000_000)
    );
    assert_eq!(
        rate::clock_hertz_within(RateClock::System(11), &system_words(&system), &rates, 3),
        Err(RateError::ChainTooLong)
    );
}

#[test]
fn the_root_constructors_and_the_empty_words_answer_their_inputs() {
    let rates = ClockSourceRates::new(24_000_000);
    assert_eq!(rates.oscillator_hertz, 24_000_000);
    assert_eq!(rates.phase_locked_loop_0_hertz, 0);
    assert_eq!(rates.phase_locked_loop_1_hertz, 0);
    assert_eq!(rates.phase_locked_loop_2_hertz, 0);
    assert_eq!(rates.board_clock_hertz, [0; BoardClock::COUNT]);
    assert_eq!(
        RateClock::system_top_group(SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
        RateClock::SystemTopGroup(
            SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS.index()
        )
    );
    assert_eq!(
        RateClock::image_signal_processor(
            IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION
        ),
        RateClock::ImageSignalProcessor(
            IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION.index()
        )
    );
    assert_eq!(
        RateClock::video_output(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0),
        RateClock::VideoOutput(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0.index())
    );
    let words = ClockWords::new();
    assert_eq!(words.get(RateClock::Oscillator), None);
    assert_eq!(words.get(RateClock::PhaseLockedLoop(0)), None);
    assert_eq!(words.get(RateClock::System(0)), None);
    assert_eq!(ClockWords::default().get(RateClock::AlwaysOn(0)), None);
    assert_eq!(
        clock_hertz(RateClock::Oscillator, &words, &rates),
        Ok(24_000_000)
    );
}

#[test]
fn each_words_slice_reads_its_own_domain() {
    let system = [11u32, 12];
    let system_top_group = [21u32, 22];
    let always_on = [31u32, 32];
    let image_signal_processor = [41u32, 42];
    let video_output = [51u32, 52];
    let words = ClockWords::new()
        .with_system(&system)
        .with_system_top_group(&system_top_group)
        .with_always_on(&always_on)
        .with_image_signal_processor(&image_signal_processor)
        .with_video_output(&video_output);
    assert_eq!(words.get(RateClock::System(1)), Some(12));
    assert_eq!(words.get(RateClock::SystemTopGroup(1)), Some(22));
    assert_eq!(words.get(RateClock::AlwaysOn(1)), Some(32));
    assert_eq!(words.get(RateClock::ImageSignalProcessor(1)), Some(42));
    assert_eq!(words.get(RateClock::VideoOutput(1)), Some(52));
    assert_eq!(words.get(RateClock::AlwaysOn(2)), None);
    assert_eq!(words.get(RateClock::VideoOutput(2)), None);
}

#[test]
fn each_refusal_says_what_it_refused() {
    let clock = RateClock::System(7);
    let cases = [
        (RateError::UnknownClock { clock }, "not in any rate table"),
        (
            RateError::WordNotSupplied { clock },
            "past the words supplied",
        ),
        (
            RateError::ParentNotAnInput { clock, parent: 2 },
            "selects input 2",
        ),
        (RateError::ZeroDivider { clock }, "reads zero"),
        (
            RateError::DividerFormatUnsettled { clock },
            "format of System(7) is unsettled",
        ),
        (
            RateError::RateNotSupplied {
                source: RateClock::Oscillator,
            },
            "Oscillator was not supplied",
        ),
        (RateError::ChainTooLong, "longer than the bound"),
    ];
    for (error, expected) in cases {
        let text = std::format!("{error}");
        assert!(text.contains(expected), "{text}");
    }
}
