//! **Machine-checked proofs (Kani) of the domains and plans**, run with `cargo kani`. The domains
//! and plans are this crate's own constants and the device-tree properties are symbolic bytes, so
//! each harness covers every word and every property value inside its stated bound.

use super::*;

/// True when every id in `plan` is inside `domain`, no clock is selected a parent after it was
/// enabled, and no clock step comes after a reset release.
fn ungates_before_releasing<D>(plan: &[Step<D>], domain: &Domain<D>) -> bool {
    let mut released = false;
    let mut i = 0;
    while i < plan.len() {
        match plan[i] {
            Step::EnableClock(clock) => {
                if released || domain.clock_offset(clock).is_none() {
                    return false;
                }
            }
            Step::SelectParent { clock, parent } => {
                if released || domain.clock_offset(clock).is_none() || parent > 0x3f {
                    return false;
                }
                let mut j = 0;
                while j < i {
                    if plan[j] == Step::EnableClock(clock) {
                        return false;
                    }
                    j += 1;
                }
            }
            Step::DeassertReset(reset) => {
                if domain.reset_bit(reset).is_none() {
                    return false;
                }
                released = true;
            }
        }
        i += 1;
    }
    true
}

/// True when every id in `plan` is inside `domain` and every reset is asserted before the first
/// clock is gated. A teardown plan is the reverse of a bring-up plan, so its asserts come first.
fn asserts_before_gating<D>(plan: &[TearDownStep<D>], domain: &Domain<D>) -> bool {
    let mut gated = false;
    let mut i = 0;
    while i < plan.len() {
        match plan[i] {
            TearDownStep::AssertReset(reset) => {
                if gated || domain.reset_bit(reset).is_none() {
                    return false;
                }
            }
            TearDownStep::DisableClock(clock) => {
                if domain.clock_offset(clock).is_none() {
                    return false;
                }
                gated = true;
            }
        }
        i += 1;
    }
    true
}

/// True when `gmac0`'s teardown, in the order [`tear_down_gmac0`] walks it, takes its two
/// always-on resets first, then its three always-on clocks, then its three SYS clocks: the
/// always-on half is five steps that assert before they gate, and the SYS half three gates, so
/// every reset of the walk comes before its first gate.
fn is_gmac0_tear_down_in_order(plan: &Gmac0TearDown) -> bool {
    let (always_on, system) = (plan.always_on().steps(), plan.system().steps());
    always_on.len() == 5
        && matches!(always_on[0], TearDownStep::AssertReset(_))
        && matches!(always_on[1], TearDownStep::AssertReset(_))
        && asserts_before_gating(always_on, &ALWAYS_ON)
        && system.len() == 3
        && system
            .iter()
            .all(|step| matches!(step, TearDownStep::DisableClock(_)))
        && asserts_before_gating(system, &SYSTEM)
}

/// True when `gmac0`'s plan, as [`Gmac0BringUp::steps`] orders it, takes its three SYS steps
/// first and its always-on steps after, with the transmit parent first among them when there is
/// one, and each domain's half holds only its own ids, ungates before it releases, and picks a
/// parent before it enables that clock. The halves are fixed arrays matched by position: a half
/// built with a running length cost the solver minutes where these cost seconds.
fn is_gmac0_in_order(plan: &Gmac0BringUp) -> bool {
    use Gmac0Step::{AlwaysOn as On, System as Sys};
    let mut steps = plan.steps();
    let (Some(Sys(a)), Some(Sys(b)), Some(Sys(c))) = (steps.next(), steps.next(), steps.next())
    else {
        return false;
    };
    let parent = match plan.select_transmit_parent {
        None => None,
        Some(_) => steps.next(),
    };
    let (Some(On(d)), Some(On(e)), Some(On(f)), Some(On(g)), Some(On(h)), None) = (
        steps.next(),
        steps.next(),
        steps.next(),
        steps.next(),
        steps.next(),
        steps.next(),
    ) else {
        return false;
    };
    let always_on = match parent {
        None => ungates_before_releasing(&[d, e, f, g, h], &ALWAYS_ON),
        Some(On(p)) => {
            plan.select_transmit_parent == Some(p)
                && ungates_before_releasing(&[p, d, e, f, g, h], &ALWAYS_ON)
        }
        Some(Sys(_)) => false,
    };
    always_on && ungates_before_releasing(&[a, b, c], &SYSTEM)
}

/// The phandle lookup a caller supplies, modeled as a SYS controller with one cell. Every
/// specifier in the bytes the solver chooses therefore reaches the id bounds check, which is
/// the step that makes a store. The solver cannot afford a lookup that answers differently on
/// every call (the plan harnesses then run for over an hour), nor more than three specifiers, so
/// other providers, the vendor numbering and an error are covered by the host tests, not proved. A partial specifier
/// and a provider of another cell count each have a harness of their own below.
fn system_provider(_phandle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, ()> {
    if name == b"compatible" {
        Ok(Some(COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR))
    } else {
        Ok(Some(&[0, 0, 0, 1]))
    }
}

/// The phandle lookup for an assigned-clocks list: an even phandle is `aoncrg` and an odd one
/// `syscrg`, both with one cell. The other answers (another provider, a different cell count, an
/// error) are covered by the host tests, not proved.
fn split_provider(pointer_handle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, ()> {
    if name != b"compatible" {
        Ok(Some(&[0, 0, 0, 1]))
    } else if pointer_handle.is_multiple_of(2) {
        Ok(Some(COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR))
    } else {
        Ok(Some(COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR))
    }
}

/// Falsification: replayable `falsifications/verification.with_parent_changes_only_the_mux_field.patch`
/// **`with_parent` changes only the mux field, and refuses a parent too wide for it**: for every
/// word and every parent, a parent of six bits or fewer gives a word whose bits outside
/// [`CLOCK_MULTIPLEXER_MASK`] are as they were (the enable bit and the divider among them) and
/// whose field holds the parent; any wider parent is refused, never reduced to another parent.
#[kani::proof]
fn with_parent_changes_only_the_mux_field() {
    let word: u32 = kani::any();
    let parent: u32 = kani::any();
    match ClockWord::from_bits(word).with_parent(parent) {
        Ok(result) => {
            let result = result.to_bits();
            assert!(parent <= 0x3f);
            assert_eq!(
                result & !CLOCK_MULTIPLEXER_MASK,
                word & !CLOCK_MULTIPLEXER_MASK
            );
            assert_eq!(result & CLOCK_ENABLE, word & CLOCK_ENABLE);
            assert_eq!((result & CLOCK_MULTIPLEXER_MASK) >> 24, parent);
        }
        Err(error) => {
            assert!(parent > 0x3f);
            assert_eq!(error, Error::ParentTooWide { parent });
        }
    }
}

/// Falsification: replayable `falsifications/verification.with_divider_changes_only_the_divider_field.patch`
/// **`with_divider` changes only the divider field, and refuses a divider too wide for it**: for
/// every word and every divider, a divider of 24 bits or fewer gives a word whose bits 31:24 (the
/// enable bit and the mux field) are as they were and whose divider is the one asked for; any
/// wider divider is refused, never cut to its low bits.
#[kani::proof]
fn with_divider_changes_only_the_divider_field() {
    let word: u32 = kani::any();
    let divider: u32 = kani::any();
    match ClockWord::from_bits(word).with_divider(divider) {
        Ok(result) => {
            assert!(divider <= 0x00ff_ffff);
            assert_eq!(result.to_bits() >> 24, word >> 24);
            assert_eq!(result.divider(), divider);
        }
        Err(error) => {
            assert!(divider > 0x00ff_ffff);
            assert_eq!(error, Error::DividerTooWide { divider });
        }
    }
}

/// Falsification: replayable `falsifications/verification.a_clock_offset_is_one_of_the_domains_own_words.patch`
/// **A clock offset is one of the domain's own words**: `clock_offset` answers `None` exactly
/// for an index at or past the domain's clock count, and otherwise a word-aligned offset below
/// `4 * clocks`, which ends before the domain's first reset word.
#[kani::proof]
fn a_clock_offset_is_one_of_the_domains_own_words() {
    match kani::any::<u8>() % 5 {
        0 => clock_offset_is_an_own_word(&SYSTEM_TOP_GROUP),
        1 => clock_offset_is_an_own_word(&ALWAYS_ON),
        2 => clock_offset_is_an_own_word(&SYSTEM),
        3 => clock_offset_is_an_own_word(&IMAGE_SIGNAL_PROCESSOR),
        _ => clock_offset_is_an_own_word(&VIDEO_OUTPUT),
    }
}

/// The body of the harness above for one domain.
fn clock_offset_is_an_own_word<D>(domain: &Domain<D>) {
    let index: u32 = kani::any();
    match domain.clock_offset(ClockId::new(index)) {
        None => {
            assert!(index >= domain.clock_count());
        }
        Some(offset) => {
            assert!(index < domain.clock_count());
            assert_eq!(offset % 4, 0);
            assert!(offset < 4 * domain.clock_count());
            assert!(offset + 4 <= domain.reset_assert_offset());
        }
    }
}

/// Falsification: replayable `falsifications/verification.a_reset_line_is_one_bit_of_one_of_the_domains_own_words.patch`
/// **A reset line is one bit of one of the domain's own words**: `reset_bit` answers `None`
/// exactly for an id at or past the domain's reset count, and otherwise word-aligned assert and
/// status offsets that sit the same distance from their first words, a word index of
/// `id / 32` at most, and a mask of exactly one bit, the bit `id % 32`.
#[kani::proof]
fn a_reset_line_is_one_bit_of_one_of_the_domains_own_words() {
    match kani::any::<u8>() % 5 {
        0 => reset_line_is_an_own_bit(&SYSTEM_TOP_GROUP),
        1 => reset_line_is_an_own_bit(&ALWAYS_ON),
        2 => reset_line_is_an_own_bit(&SYSTEM),
        3 => reset_line_is_an_own_bit(&IMAGE_SIGNAL_PROCESSOR),
        _ => reset_line_is_an_own_bit(&VIDEO_OUTPUT),
    }
}

/// The body of the harness above for one domain.
fn reset_line_is_an_own_bit<D>(domain: &Domain<D>) {
    let id: u32 = kani::any();
    match domain.reset_bit(ResetId::new(id)) {
        None => {
            assert!(id >= domain.reset_count());
        }
        Some(bit) => {
            assert!(id < domain.reset_count());
            assert_eq!(bit.assert_offset % 4, 0);
            assert_eq!(bit.status_offset % 4, 0);
            let word = bit.assert_offset - domain.reset_assert_offset();
            assert_eq!(word, bit.status_offset - domain.reset_status_offset());
            assert_eq!(word, (id / 32) * 4);
            assert_eq!(bit.mask, 1u32 << (id % 32));
            assert!(bit.mask.is_power_of_two());
        }
    }
}

/// Falsification: replayable `falsifications/verification.every_fixed_plan_ungates_its_clocks_before_releasing_a_reset.patch`
/// **Every fixed plan ungates its clocks before it releases a reset**: the TRNG's, the PMIC
/// bus's, both SD/MMC slots', the PCI Express ports', the ISP controller's and camera serial interface (CSI) receiver's,
/// and the VOUT controller's and display controller's plans hold only ids inside their own
/// domain, put every clock step ahead of every reset release, and choose a clock's parent before
/// enabling that clock. The Ethernet controller's two-domain plan has a harness of its own below.
#[kani::proof]
#[kani::unwind(12)]
fn every_fixed_plan_ungates_its_clocks_before_releasing_a_reset() {
    assert!(ungates_before_releasing(
        ENTROPY_BRING_UP.steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP.steps(),
        &SYSTEM
    ));
    assert!(ungates_before_releasing(SD_IO_BRING_UP[0].steps(), &SYSTEM));
    assert!(ungates_before_releasing(SD_IO_BRING_UP[1].steps(), &SYSTEM));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_BRING_UP.steps(),
        &SYSTEM
    ));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0].steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[1].steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP.steps(),
        &SYSTEM
    ));
    assert!(ungates_before_releasing(
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP.steps(),
        &IMAGE_SIGNAL_PROCESSOR
    ));
    assert!(ungates_before_releasing(
        VIDEO_OUTPUT_SYSTEM_BRING_UP.steps(),
        &SYSTEM
    ));
    assert!(ungates_before_releasing(
        DISPLAY_CONTROLLER_BRING_UP.steps(),
        &VIDEO_OUTPUT
    ));
}

/// Falsification: replayable `falsifications/verification.every_fixed_tear_down_asserts_its_resets_before_it_gates_a_clock.patch`
/// **Every fixed teardown asserts its resets before it gates a clock**: the TRNG's, the PMIC bus's,
/// both SD/MMC slots', both PCI Express ports' STG, the ISP controller's SYS parent half, the
/// camera receiver's, the VOUT controller's SYS parent half, the display controller's, `gmac1`'s,
/// the pulse-width-modulation audio converter's and the DMA engine's teardowns
/// hold only ids inside their own domain and put every reset assert ahead of every clock gate. The
/// Ethernet controller's two-domain teardown has a harness of its own below.
#[kani::proof]
#[kani::unwind(12)]
fn every_fixed_tear_down_asserts_its_resets_before_it_gates_a_clock() {
    assert!(asserts_before_gating(
        ENTROPY_TEAR_DOWN.steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(asserts_before_gating(
        POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN.steps(),
        &SYSTEM
    ));
    assert!(asserts_before_gating(SD_IO_TEAR_DOWN[0].steps(), &SYSTEM));
    assert!(asserts_before_gating(SD_IO_TEAR_DOWN[1].steps(), &SYSTEM));
    assert!(asserts_before_gating(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[0].steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(asserts_before_gating(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN[1].steps(),
        &SYSTEM_TOP_GROUP
    ));
    assert!(asserts_before_gating(
        IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN.steps(),
        &SYSTEM
    ));
    assert!(asserts_before_gating(
        MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN.steps(),
        &IMAGE_SIGNAL_PROCESSOR
    ));
    assert!(asserts_before_gating(
        VIDEO_OUTPUT_SYSTEM_TEAR_DOWN.steps(),
        &SYSTEM
    ));
    assert!(asserts_before_gating(
        DISPLAY_CONTROLLER_TEAR_DOWN.steps(),
        &VIDEO_OUTPUT
    ));
    assert!(asserts_before_gating(GMAC1_TEAR_DOWN.steps(), &SYSTEM));
    assert!(asserts_before_gating(
        PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_TEAR_DOWN.steps(),
        &SYSTEM
    ));
    assert!(asserts_before_gating(
        AUDIO_DIRECT_MEMORY_ACCESS_TEAR_DOWN.steps(),
        &SYSTEM_TOP_GROUP
    ));
}

/// Falsification: replayable `falsifications/verification.gmac0_takes_its_system_clocks_first_and_ungates_before_releasing.patch`
/// **`gmac0`'s plan takes its SYS clocks first and ungates before it releases**: in the order
/// [`Gmac0BringUp::steps`] exports, with no transmit parent and with each of the two the mux
/// takes, the three SYS clocks come first, then the always-on steps with the parent ahead of
/// them, every id is inside its own domain, every clock comes before either reset, and the parent
/// is chosen before its clock is enabled.
#[kani::proof]
#[kani::unwind(10)]
fn gmac0_takes_its_system_clocks_first_and_ungates_before_releasing() {
    let plan = GMAC0_BRING_UP;
    assert!(is_gmac0_in_order(&plan));
    let plan =
        GMAC0_BRING_UP.with_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx);
    assert!(is_gmac0_in_order(&plan));
    let plan = GMAC0_BRING_UP.with_transmit_parent(TransmitParent::GigabitTransmitSource);
    assert!(is_gmac0_in_order(&plan));
}

/// Falsification: replayable `falsifications/verification.gmac0s_tear_down_asserts_its_resets_before_it_gates_a_clock.patch`
/// **`gmac0`'s teardown asserts its resets before it gates a clock**: in the order
/// [`tear_down_gmac0`] walks it, the two always-on resets come first, then the three always-on
/// clocks, then the three SYS clocks, every id is inside its own domain, and every reset assert
/// comes before the first clock gate.
#[kani::proof]
#[kani::unwind(10)]
fn gmac0s_tear_down_asserts_its_resets_before_it_gates_a_clock() {
    assert!(is_gmac0_tear_down_in_order(&GMAC0_TEAR_DOWN));
}

/// Falsification: replayable `falsifications/verification.a_transmit_parent_from_the_tree_is_one_of_the_clocks_two_inputs.patch`
/// **A transmit parent read from a tree is one of `gmac0_tx`'s two inputs**: for one
/// `assigned-clocks` specifier and one `assigned-clock-parents` specifier, each naming `aoncrg` or
/// `syscrg` with any clock id, an assigned parent selects a parent of `gmac0_tx` and no other clock,
/// with mux input 0 or 1, and the input answered is the one the tree named (`aoncrg`'s
/// `gmac0_rmii_rtx` or `syscrg`'s `gmac0_gtxclk`, and no other clock), and placed in [`GMAC0_BRING_UP`] it keeps that plan's order: the parent
/// is chosen while the clock is gated, ahead of every reset release.
///
/// The four provider pairs are separate calls with a constant phandle each, so every lookup
/// answers one known compatible string; a symbolic phandle made the solver compare against both
/// strings at once and ran past the queue's time limit. Every entry reaches the step through the
/// same match, so one entry covers it, and the host tests cover the rest: longer lists (another
/// clock's entry skipped, `gmac0_tx` assigned twice, more parents than clocks), other providers,
/// other cell counts and malformed lengths.
#[kani::proof]
#[kani::unwind(24)]
fn a_transmit_parent_from_the_tree_is_one_of_the_clocks_two_inputs() {
    // `split_provider` answers an even phandle as `aoncrg` and an odd one as `syscrg`.
    const ALWAYS_ON_PHANDLE: u32 = 2;
    const SYSTEM_PHANDLE: u32 = 3;
    let clock: u32 = kani::any();
    let parent: u32 = kani::any();
    match (kani::any::<bool>(), kani::any::<bool>()) {
        (false, false) => {
            transmit_parent_is_an_input(ALWAYS_ON_PHANDLE, clock, ALWAYS_ON_PHANDLE, parent);
        }
        (false, true) => {
            transmit_parent_is_an_input(ALWAYS_ON_PHANDLE, clock, SYSTEM_PHANDLE, parent);
        }
        (true, false) => {
            transmit_parent_is_an_input(SYSTEM_PHANDLE, clock, ALWAYS_ON_PHANDLE, parent);
        }
        (true, true) => {
            transmit_parent_is_an_input(SYSTEM_PHANDLE, clock, SYSTEM_PHANDLE, parent);
        }
    }
}

/// The body of the harness above for one provider pair: builds the two specifiers and checks
/// what `gmac0_transmit_parent` answers.
fn transmit_parent_is_an_input(
    clock_phandle: u32,
    clock_id: u32,
    parent_phandle: u32,
    parent_id: u32,
) {
    let specifier = |pointer_handle: u32, id: u32| {
        let ([p0, p1, p2, p3], [i0, i1, i2, i3]) = (pointer_handle.to_be_bytes(), id.to_be_bytes());
        [p0, p1, p2, p3, i0, i1, i2, i3]
    };
    let clocks = specifier(clock_phandle, clock_id);
    let parents = specifier(parent_phandle, parent_id);

    if let Ok(Some(transmit_parent)) =
        gmac0_transmit_parent(Some(&clocks), Some(&parents), split_provider)
    {
        let step = transmit_parent.step();
        let Step::SelectParent { clock, parent } = step else {
            panic!("a transmit parent is a parent step");
        };
        assert_eq!(clock, ALWAYS_ON_CLOCK_GMAC0_TRANSMIT);
        assert!(parent <= 1);
        // The tree assigned `gmac0_tx`, and the parent it named is the input answered: `aoncrg`'s
        // `gmac0_rmii_rtx` or `syscrg`'s `gmac0_gtxclk`, and nothing else.
        assert!(
            clock_phandle.is_multiple_of(2) && clock_id == ALWAYS_ON_CLOCK_GMAC0_TRANSMIT.index()
        );
        let from_always_on = parent_phandle.is_multiple_of(2);
        if from_always_on {
            assert_eq!(
                parent_id,
                ALWAYS_ON_CLOCK_GMAC0_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX.index()
            );
            assert_eq!(
                transmit_parent,
                TransmitParent::ReducedMediaIndependentInterfaceRtx
            );
        } else {
            assert_eq!(
                parent_id,
                SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE.index()
            );
            assert_eq!(transmit_parent, TransmitParent::GigabitTransmitSource);
        }
        let plan = GMAC0_BRING_UP.with_transmit_parent(transmit_parent);
        assert!(is_gmac0_in_order(&plan));
    }
}

/// Falsification: replayable `falsifications/verification.specifiers_from_a_system_controller_are_steps_inside_its_domain.patch`
/// **The specifiers a SYS controller answers are steps inside its domain, clocks first**: for a
/// `clocks` property of up to two specifiers and a `resets` property of up to one, of any length
/// and any bytes, every item is a SYS step whose id is in the domain's bounds (an enable for a
/// clock, a release for a reset) or a specifier this crate makes no step of, and every clock comes
/// ahead of every reset. Whole properties yield exactly one item per specifier and no error. A
/// property that is not whole specifiers yields its whole specifiers, then one error, then
/// nothing. Host tests check that `validate` answers that same first error: unrolling its loop over
/// a symbolic length took ten minutes here, too long for the queue.
#[kani::proof]
#[kani::unwind(24)]
fn specifiers_from_a_system_controller_are_steps_inside_its_domain() {
    let clocks: [u8; 16] = kani::any();
    let resets: [u8; 8] = kani::any();
    let clocks_length: usize = kani::any();
    let resets_length: usize = kani::any();
    kani::assume(clocks_length <= 16 && resets_length <= 8);
    let properties = DeviceProperties::new()
        .with_clocks(&clocks[..clocks_length])
        .with_resets(&resets[..resets_length]);
    let specifiers = DeviceSpecifiers::new(properties, system_provider);
    // Three items bound every walk here, so four fixed calls see its end without a loop over a
    // property of symbolic length.
    let mut walk = specifiers;
    let walked = [walk.next(), walk.next(), walk.next(), walk.next()];
    let mut first_error = None;
    let mut released = false;
    let mut ended = false;
    let mut items = 0;
    for item in walked {
        let Some(item) = item else {
            ended = true;
            continue;
        };
        assert!(!ended, "the walk stays ended");
        assert!(first_error.is_none(), "nothing follows an error");
        items += 1;
        match item {
            Ok(DeviceSpecifier::System(Step::EnableClock(clock))) => {
                assert!(!released);
                assert!(SYSTEM.clock_offset(clock).is_some());
            }
            Ok(DeviceSpecifier::System(Step::DeassertReset(reset))) => {
                assert!(SYSTEM.reset_bit(reset).is_some());
                released = true;
            }
            Ok(DeviceSpecifier::Other { cells, .. }) => assert_eq!(cells.len(), 4),
            Ok(_) => panic!("a SYS controller gives only SYS steps"),
            Err(error) => first_error = Some(error),
        }
    }
    assert!(ended, "the walk ends");
    let whole_clocks = clocks_length / 8;
    if !clocks_length.is_multiple_of(8) {
        assert_eq!(items, whole_clocks + 1);
        assert_eq!(
            first_error,
            Some(Error::PartialSpecifier {
                property: "clocks",
                length_bytes: clocks_length,
            })
        );
    } else if !resets_length.is_multiple_of(8) {
        assert_eq!(items, whole_clocks + 1);
        assert_eq!(
            first_error,
            Some(Error::PartialSpecifier {
                property: "resets",
                length_bytes: resets_length,
            })
        );
    } else {
        assert_eq!(items, whole_clocks + resets_length / 8);
        assert_eq!(first_error, None);
    }
    kani::cover!(
        first_error.is_some() && items > 1,
        "an error after a whole specifier"
    );
}

/// The first error of a walk's first three items. Three bound every walk the refusal harnesses
/// build, and calling `next` a fixed number of times keeps Kani from unrolling `validate`'s loop
/// over a property of symbolic length.
fn first_error_of_three<'a, E, P>(mut walk: DeviceSpecifiers<'a, P>) -> Option<Error<E>>
where
    DeviceSpecifiers<'a, P>: Iterator<Item = Result<DeviceSpecifier<'a>, Error<E>>>,
{
    let items = [walk.next(), walk.next(), walk.next()];
    assert!(walk.next().is_none(), "three items bound the walk");
    items.into_iter().flatten().find_map(Result::err)
}

/// Falsification: replayable `falsifications/verification.a_partial_specifier_is_refused.patch`
/// **A property that is not whole specifiers is refused**: for a `clocks` property of any
/// length up to two specifiers and any bytes, answered by a SYS controller, a length that is not
/// a multiple of eight is refused as [`Error::PartialSpecifier`] with that length, and a whole
/// one never is. A short tail is never read as a specifier, and never dropped unseen.
#[kani::proof]
#[kani::unwind(24)]
fn a_partial_specifier_is_refused() {
    let bytes: [u8; 16] = kani::any();
    let length: usize = kani::any();
    kani::assume(length <= 16);
    let properties = DeviceProperties::new().with_clocks(&bytes[..length]);
    let result = first_error_of_three(DeviceSpecifiers::new(properties, system_provider));
    if length.is_multiple_of(8) {
        assert_eq!(result, None);
    } else {
        assert_eq!(
            result,
            Some(Error::PartialSpecifier {
                property: "clocks",
                length_bytes: length,
            })
        );
    }
}

/// Falsification: replayable `falsifications/verification.a_provider_without_one_cell_is_refused.patch`
/// **A SYS controller without exactly one cell is refused**: for one `clocks` specifier of any
/// phandle and id, whose provider calls itself the SYS controller and answers `#clock-cells`
/// with any four bytes or not at all, the walk is refused as [`Error::ProviderCellsUnreadable`]
/// when there is no answer and as [`Error::ProviderNotOneCell`] when the answer is not one cell,
/// each naming that phandle. With one cell it is not refused.
#[kani::proof]
#[kani::unwind(24)]
fn a_provider_without_one_cell_is_refused() {
    let specifier: [u8; 8] = kani::any();
    let cells: [u8; 4] = kani::any();
    let has_cells: bool = kani::any();
    let provider = |_phandle: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
        if name == b"compatible" {
            Ok(Some(COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR))
        } else if has_cells {
            Ok(Some(&cells[..]))
        } else {
            Ok(None)
        }
    };
    let properties = DeviceProperties::new().with_clocks(&specifier[..]);
    let result = first_error_of_three(DeviceSpecifiers::new(properties, provider));
    let [p0, p1, p2, p3, ..] = specifier;
    let pointer_handle = u32::from_be_bytes([p0, p1, p2, p3]);
    let property = "clocks";
    if !has_cells {
        assert_eq!(
            result,
            Some(Error::ProviderCellsUnreadable {
                property,
                pointer_handle
            })
        );
    } else if cells == [0, 0, 0, 1] {
        assert_eq!(result, None);
    } else {
        assert_eq!(
            result,
            Some(Error::ProviderNotOneCell {
                property,
                pointer_handle
            })
        );
    }
}

/// The address `location`'s word at `offset` has, worked out in 128 bits where nothing wraps, or
/// `None` when the word is not whole in the window, below the end of the address space and aligned.
fn word_physical_address_without_wrapping<D>(
    location: &WindowLocation<D>,
    offset: u32,
) -> Option<u64> {
    let first = u128::from(location.base_physical_address) + u128::from(offset);
    let inside = u128::from(offset) + 4 <= u128::from(location.size_bytes);
    let addressable = first + 4 <= 1 << 64;
    (inside && addressable && first % 4 == 0).then_some(first as u64)
}

/// A location with any base and any size.
fn any_location<D>() -> WindowLocation<D> {
    WindowLocation {
        base_physical_address: kani::any(),
        size_bytes: kani::any(),
        from_tree: kani::any(),
        compatible: None,
        domain: core::marker::PhantomData,
    }
}

fn check_clock_physical_address<D>(domain: &Domain<D>) {
    let location = any_location::<D>();
    let clock = ClockId::new(kani::any());
    let expected = match domain.clock_offset(clock) {
        Some(offset) => word_physical_address_without_wrapping(&location, offset),
        None => None,
    };
    assert_eq!(domain.clock_physical_address(&location, clock), expected);
}

/// Falsification: replayable `falsifications/verification.a_clock_physical_address_is_one_whole_word_of_the_window.patch`
/// **A clock address is one whole word of the window**: for every domain, location and index,
/// `clock_physical_address` answers the base plus the clock's offset, and answers it exactly when the
/// domain has the clock and the word is inside the window, addressable and aligned.
#[kani::proof]
fn a_clock_physical_address_is_one_whole_word_of_the_window() {
    check_clock_physical_address(&SYSTEM_TOP_GROUP);
    check_clock_physical_address(&ALWAYS_ON);
    check_clock_physical_address(&SYSTEM);
    check_clock_physical_address(&IMAGE_SIGNAL_PROCESSOR);
    check_clock_physical_address(&VIDEO_OUTPUT);
}

fn check_reset_bit_physical_addresses<D>(domain: &Domain<D>) {
    let location = any_location::<D>();
    let reset = ResetId::new(kani::any());
    let expected = match domain.reset_bit(reset) {
        Some(bit) => match (
            word_physical_address_without_wrapping(&location, bit.assert_offset),
            word_physical_address_without_wrapping(&location, bit.status_offset),
        ) {
            (Some(assert_physical_address), Some(status_physical_address)) => {
                Some(ResetBitPhysicalAddresses {
                    assert_physical_address,
                    status_physical_address,
                    mask: bit.mask,
                })
            }
            _ => None,
        },
        None => None,
    };
    assert_eq!(
        domain.reset_bit_physical_addresses(&location, reset),
        expected
    );
}

/// Falsification: replayable `falsifications/verification.a_reset_bit_physical_addresses_is_two_whole_words_of_the_window.patch`
/// **A reset's addresses are two whole words of the window**: for every domain, location and
/// index, `reset_bit_physical_addresses` answers the assert and status words' addresses with the line's mask,
/// exactly when the domain has the reset and both words are inside the window, addressable and
/// aligned.
#[kani::proof]
fn a_reset_bit_physical_addresses_is_two_whole_words_of_the_window() {
    check_reset_bit_physical_addresses(&SYSTEM_TOP_GROUP);
    check_reset_bit_physical_addresses(&ALWAYS_ON);
    check_reset_bit_physical_addresses(&SYSTEM);
    check_reset_bit_physical_addresses(&IMAGE_SIGNAL_PROCESSOR);
    check_reset_bit_physical_addresses(&VIDEO_OUTPUT);
}

/// Falsification: replayable `falsifications/verification.is_deasserted_reads_the_bit_the_mask_names.patch`
/// **`is_deasserted` reads the bit the mask names**: for a one-bit mask and any status word,
/// the answer is that bit, and a status word with the bit clear is never released.
#[kani::proof]
fn is_deasserted_reads_the_bit_the_mask_names() {
    let status: u32 = kani::any();
    let bit: u32 = kani::any();
    kani::assume(bit < 32);
    let mask = 1u32 << bit;
    assert_eq!(is_deasserted(status, mask), (status >> bit) & 1 == 1);
    assert!(!is_deasserted(status & !mask, mask));
    assert!(is_deasserted(status | mask, mask));
}

/// Falsification: replayable `falsifications/verification.is_enabled_reads_bit_31_and_nothing_else.patch`
/// **`is_enabled` reads bit 31 and nothing else**: for any word the answer is the top bit,
/// whatever the mux and divider fields hold.
#[kani::proof]
fn is_enabled_reads_bit_31_and_nothing_else() {
    let word: u32 = kani::any();
    assert_eq!(ClockWord::from_bits(word).is_enabled(), word >> 31 == 1);
    assert!(ClockWord::from_bits(word).with_enable(true).is_enabled());
    assert!(!ClockWord::from_bits(word).with_enable(false).is_enabled());
}

/// Falsification: replayable `falsifications/verification.divider_is_the_low_24_bits_and_nothing_else.patch`
/// **`divider` is the low 24 bits and nothing else**: for any word the answer is the word's bits
/// 23:0, so it never exceeds `0x00ff_ffff`, and neither the enable bit nor the mux field moves it.
#[kani::proof]
fn divider_is_the_low_24_bits_and_nothing_else() {
    let word = ClockWord::from_bits(kani::any());
    assert_eq!(word.divider(), (word.to_bits() << 8) >> 8);
    assert!(word.divider() <= 0x00ff_ffff);
    assert_eq!(word.with_enable(true).divider(), word.divider());
    if let Ok(switched) = word.with_parent(kani::any()) {
        assert_eq!(switched.divider(), word.divider());
    }
}

// ===== The walks =====
//
// A walk's harnesses run it against a window whose every read answers a word the solver picks, so
// each covers every register content and every status a line can show, and record its accesses.

/// How many accesses a harness window records: past the most any harness below makes.
const ACCESS_LOG_ENTRIES: usize = 24;

/// One access a harness window recorded.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Logged {
    Read { offset: u32, value: u32 },
    Write { offset: u32, value: u32 },
}

/// **A window whose reads answer any word**, recording each access in order.
struct AnyWindow {
    log: [Option<Logged>; ACCESS_LOG_ENTRIES],
    accesses_made: usize,
}

impl AnyWindow {
    fn new() -> Self {
        AnyWindow {
            log: [None; ACCESS_LOG_ENTRIES],
            accesses_made: 0,
        }
    }

    fn push(&mut self, access: Logged) {
        if self.accesses_made < ACCESS_LOG_ENTRIES {
            self.log[self.accesses_made] = Some(access);
        }
        self.accesses_made += 1;
    }

    /// The recorded accesses, after checking none was lost past the log's end.
    fn accesses(&self) -> &[Option<Logged>] {
        assert!(self.accesses_made <= ACCESS_LOG_ENTRIES);
        &self.log[..self.accesses_made]
    }

    /// How many writes the window took.
    fn writes(&self) -> usize {
        let mut writes = 0;
        for access in self.accesses() {
            if let Some(Logged::Write { .. }) = access {
                writes += 1;
            }
        }
        writes
    }
}

impl<D> RegisterAccess<D> for AnyWindow {
    fn read(&mut self, offset: u32) -> u32 {
        let value = kani::any();
        self.push(Logged::Read { offset, value });
        value
    }

    fn write(&mut self, offset: u32, value: u32) {
        self.push(Logged::Write { offset, value });
    }
}

/// Any step of the STG domain, its identifier and its parent any number at all.
fn any_step() -> Step<SystemTopGroup> {
    match kani::any::<u8>() % 3 {
        0 => Step::EnableClock(ClockId::new(kani::any())),
        1 => Step::SelectParent {
            clock: ClockId::new(kani::any()),
            parent: kani::any(),
        },
        _ => Step::DeassertReset(ResetId::new(kani::any())),
    }
}

/// Any teardown step of the STG domain, its identifier any number at all.
fn any_tear_down_step() -> TearDownStep<SystemTopGroup> {
    match kani::any::<u8>() % 2 {
        0 => TearDownStep::DisableClock(ClockId::new(kani::any())),
        _ => TearDownStep::AssertReset(ResetId::new(kani::any())),
    }
}

/// Falsification: replayable `falsifications/verification.a_walk_writes_every_clock_before_its_first_reset_write.patch`
/// **A walk writes every clock word before its first reset write**: for any plan of three STG
/// steps that ungates before it releases, any bound up to two and any register contents, no write
/// to a clock word follows a write to the reset assert word. With the harnesses above that prove
/// every fixed plan ungates before it releases, every walk of a fixed plan does the same.
#[kani::proof]
#[kani::unwind(26)]
fn a_walk_writes_every_clock_before_its_first_reset_write() {
    let steps = [any_step(), any_step(), any_step()];
    kani::assume(ungates_before_releasing(&steps, &SYSTEM_TOP_GROUP));
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 2);
    let mut window = AnyWindow::new();
    let _ = bring_up(
        &SYSTEM_TOP_GROUP,
        Plan::new(&steps),
        &mut window,
        maximum_status_reads,
    );
    let mut reset_written = false;
    for access in window.accesses() {
        if let Some(Logged::Write { offset, .. }) = *access {
            if offset == SYSTEM_TOP_GROUP.reset_assert_offset() {
                reset_written = true;
            } else {
                assert!(!reset_written);
            }
        }
    }
}

/// Falsification: replayable `falsifications/verification.a_tear_down_walk_asserts_every_reset_before_its_first_gate_write.patch`
/// **A teardown walk asserts every reset before its first gate write**: for any plan of three STG
/// teardown steps that asserts before it gates, any bound up to two and any register contents, no
/// write to the reset assert word follows a write to a clock word. With the harnesses above that
/// prove every fixed teardown asserts before it gates, every walk of a fixed teardown does the same.
#[kani::proof]
#[kani::unwind(26)]
fn a_tear_down_walk_asserts_every_reset_before_its_first_gate_write() {
    let steps = [
        any_tear_down_step(),
        any_tear_down_step(),
        any_tear_down_step(),
    ];
    kani::assume(asserts_before_gating(&steps, &SYSTEM_TOP_GROUP));
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 2);
    let mut window = AnyWindow::new();
    let _ = tear_down(
        &SYSTEM_TOP_GROUP,
        TearDownPlan::new(&steps),
        &mut window,
        maximum_status_reads,
    );
    let mut gate_written = false;
    for access in window.accesses() {
        if let Some(Logged::Write { offset, .. }) = *access {
            if offset == SYSTEM_TOP_GROUP.reset_assert_offset() {
                assert!(!gate_written);
            } else {
                gate_written = true;
            }
        }
    }
}

/// Falsification: replayable `falsifications/verification.a_walk_selects_a_parent_before_it_enables_that_clock.patch`
/// **A walk selects a parent before it enables that clock**: for any STG clock and parent and any
/// register contents, a plan that selects the parent and then enables the clock writes the parent
/// with the enable bit as it read it, and only then sets the enable bit. The same holds for
/// `gmac0`'s transmit clock with either parent, across both of its windows.
#[kani::proof]
#[kani::unwind(12)]
fn a_walk_selects_a_parent_before_it_enables_that_clock() {
    let clock = ClockId::<SystemTopGroup>::new(kani::any());
    let parent: u32 = kani::any();
    let steps = [
        Step::SelectParent { clock, parent },
        Step::EnableClock(clock),
    ];
    let mut window = AnyWindow::new();
    if bring_up(&SYSTEM_TOP_GROUP, Plan::new(&steps), &mut window, 0).is_ok() {
        let offset = SYSTEM_TOP_GROUP.clock_offset(clock).unwrap();
        parent_write_then_enable_write(window.accesses(), offset, 3);
    }

    let transmit_parent = if kani::any() {
        TransmitParent::ReducedMediaIndependentInterfaceRtx
    } else {
        TransmitParent::GigabitTransmitSource
    };
    let mut windows = AnyWindows {
        system: AnyWindow::new(),
        always_on: AnyWindow::new(),
    };
    let plan = GMAC0_BRING_UP.with_transmit_parent(transmit_parent);
    if bring_up_gmac0(&plan, &mut windows, 0).is_ok() {
        // The parent's two accesses, then three for each of the two bus clocks, then the transmit
        // clock's read and its write.
        let transmit = ALWAYS_ON
            .clock_offset(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT)
            .unwrap();
        parent_write_then_enable_write(windows.always_on.accesses(), transmit, 9);
    }
}

/// Checks that `accesses` opens with a parent's read and write of the word at `offset`, which
/// keep the enable bit as read, and that the write at `enable` is to the same word with the enable
/// bit set. The positions are fixed, because a walk that finished made every access of its plan;
/// a search over the log cost the solver more memory than a runner has.
fn parent_write_then_enable_write(accesses: &[Option<Logged>], offset: u32, enable: usize) {
    let (
        Some(Logged::Read {
            offset: read_at,
            value: found,
        }),
        Some(Logged::Write {
            offset: parent_at,
            value: parent_word,
        }),
        Some(Logged::Write {
            offset: enable_at,
            value: enable_word,
        }),
    ) = (accesses[0], accesses[1], accesses[enable])
    else {
        panic!("a parent's read and write, and an enable's write");
    };
    assert!(read_at == offset && parent_at == offset && enable_at == offset);
    assert_eq!(parent_word & CLOCK_ENABLE, found & CLOCK_ENABLE);
    assert_ne!(enable_word & CLOCK_ENABLE, 0);
}

/// The SYS and always-on windows of `gmac0`'s walk, each answering any word.
struct AnyWindows {
    system: AnyWindow,
    always_on: AnyWindow,
}

impl RegisterAccess<System> for AnyWindows {
    fn read(&mut self, offset: u32) -> u32 {
        RegisterAccess::<System>::read(&mut self.system, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        RegisterAccess::<System>::write(&mut self.system, offset, value);
    }
}

impl RegisterAccess<AlwaysOn> for AnyWindows {
    fn read(&mut self, offset: u32) -> u32 {
        RegisterAccess::<AlwaysOn>::read(&mut self.always_on, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        RegisterAccess::<AlwaysOn>::write(&mut self.always_on, offset, value);
    }
}

/// Falsification: replayable `falsifications/verification.a_reset_takes_at_most_the_bounds_count_of_status_reads.patch`
/// **A reset takes at most the bound's count of status reads, so the walk ends**: for any STG
/// reset, any bound up to four and any status words, the walk reads the status word no more than
/// the bound after its write to the assert word. It finishes only when the last read shows the
/// line released, and with a bound of zero it never finishes.
#[kani::proof]
#[kani::unwind(26)]
fn a_reset_takes_at_most_the_bounds_count_of_status_reads() {
    let reset = ResetId::<SystemTopGroup>::new(kani::any());
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 4);
    let steps = [Step::DeassertReset(reset)];
    let mut window = AnyWindow::new();
    let walked = bring_up(
        &SYSTEM_TOP_GROUP,
        Plan::new(&steps),
        &mut window,
        maximum_status_reads,
    );
    let Some(bit) = SYSTEM_TOP_GROUP.reset_bit(reset) else {
        assert_eq!(window.accesses_made, 0);
        return;
    };
    let accesses = window.accesses();
    let mut status_reads = 0;
    let mut written = false;
    let mut last_status = None;
    for access in accesses {
        match *access {
            Some(Logged::Write { .. }) => written = true,
            Some(Logged::Read { offset, value }) if written => {
                assert_eq!(offset, bit.status_offset);
                status_reads += 1;
                last_status = Some(value);
            }
            _ => {}
        }
    }
    assert!(written);
    assert!(status_reads <= maximum_status_reads);
    match walked {
        Ok(_) => assert!(last_status.is_some_and(|word| is_deasserted(word, bit.mask))),
        Err(_) => assert_eq!(status_reads, maximum_status_reads),
    }
    if maximum_status_reads == 0 {
        assert!(walked.is_err());
    }
}

/// Falsification: replayable `falsifications/verification.an_assert_takes_at_most_the_bounds_count_of_status_reads.patch`
/// **An assert takes at most the bound's count of status reads, so the walk ends**: for any STG
/// reset, any bound up to four and any status words, the teardown reads the status word no more
/// than the bound after its write to the assert word. It finishes only when the last read shows the
/// line asserted, and with a bound of zero it never finishes.
#[kani::proof]
#[kani::unwind(26)]
fn an_assert_takes_at_most_the_bounds_count_of_status_reads() {
    let reset = ResetId::<SystemTopGroup>::new(kani::any());
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 4);
    let steps = [TearDownStep::AssertReset(reset)];
    let mut window = AnyWindow::new();
    let walked = tear_down(
        &SYSTEM_TOP_GROUP,
        TearDownPlan::new(&steps),
        &mut window,
        maximum_status_reads,
    );
    let Some(bit) = SYSTEM_TOP_GROUP.reset_bit(reset) else {
        assert_eq!(window.accesses_made, 0);
        return;
    };
    let accesses = window.accesses();
    let mut status_reads = 0;
    let mut written = false;
    let mut last_status = None;
    for access in accesses {
        match *access {
            Some(Logged::Write { .. }) => written = true,
            Some(Logged::Read { offset, value }) if written => {
                assert_eq!(offset, bit.status_offset);
                status_reads += 1;
                last_status = Some(value);
            }
            _ => {}
        }
    }
    assert!(written);
    assert!(status_reads <= maximum_status_reads);
    match walked {
        Ok(_) => assert!(last_status.is_some_and(|word| !is_deasserted(word, bit.mask))),
        Err(_) => assert_eq!(status_reads, maximum_status_reads),
    }
    if maximum_status_reads == 0 {
        assert!(walked.is_err());
    }
}

/// Falsification: replayable `falsifications/verification.after_a_refusal_the_walk_makes_no_further_write.patch`
/// **After a refusal, the walk makes no further write**: for any plan of three STG steps, with
/// any identifiers and parents, any bound up to two and any register contents, each step the walk
/// takes writes once, a refusal after the step's write (a clock not enabled or a reset not
/// released) adds that one write, any other refusal adds none, and no write follows.
#[kani::proof]
#[kani::unwind(26)]
fn after_a_refusal_the_walk_makes_no_further_write() {
    let steps = [any_step(), any_step(), any_step()];
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 2);
    let mut window = AnyWindow::new();
    match bring_up(
        &SYSTEM_TOP_GROUP,
        Plan::new(&steps),
        &mut window,
        maximum_status_reads,
    ) {
        Ok(done) => {
            assert_eq!(done.steps_taken(), 3);
            assert_eq!(window.writes(), 3);
        }
        Err(refused) => {
            assert!(refused.step_index() < 3);
            let wrote = match refused.error() {
                Error::ClockNotEnabled { .. } | Error::ResetNotDeasserted { .. } => 1,
                _ => 0,
            };
            assert_eq!(window.writes(), refused.step_index() + wrote);
            let last = window.accesses().last().copied().flatten();
            if wrote == 1 && maximum_status_reads > 0 {
                assert!(matches!(last, Some(Logged::Read { .. })));
            }
        }
    }
}

/// Falsification: replayable `falsifications/verification.each_write_changes_only_the_bits_its_step_names.patch`
/// **Each write changes only the bits its step names**: for any STG step and any register
/// contents, an enable writes the word it read with bit 31 set, a parent writes it with only the
/// parent field changed, and a reset release writes the assert word it read with only the line's
/// bit cleared.
#[kani::proof]
#[kani::unwind(26)]
fn each_write_changes_only_the_bits_its_step_names() {
    let step = any_step();
    let steps = [step];
    let mut window = AnyWindow::new();
    let _ = bring_up(&SYSTEM_TOP_GROUP, Plan::new(&steps), &mut window, 1);
    let accesses = window.accesses();
    let mut index = 1;
    while index < accesses.len() {
        if let (
            Some(Logged::Read {
                offset: read_at,
                value: found,
            }),
            Some(Logged::Write { offset, value }),
        ) = (accesses[index - 1], accesses[index])
        {
            assert_eq!(read_at, offset);
            match step {
                Step::EnableClock(_) => assert_eq!(value, found | CLOCK_ENABLE),
                Step::SelectParent { parent, .. } => {
                    assert_eq!(
                        value & !CLOCK_MULTIPLEXER_MASK,
                        found & !CLOCK_MULTIPLEXER_MASK
                    );
                    assert_eq!((value & CLOCK_MULTIPLEXER_MASK) >> 24, parent);
                }
                Step::DeassertReset(reset) => {
                    let bit = SYSTEM_TOP_GROUP.reset_bit(reset).unwrap();
                    assert_eq!(value, found & !bit.mask);
                }
            }
        }
        index += 1;
    }
    assert!(window.writes() <= 1);
}

/// Falsification: replayable `falsifications/verification.clock_rate_is_total.patch`
/// **Every clock's rate is an answer**: `axi_cfg0`'s two words symbolic, its chain answers a rate
/// no greater than the largest source rate or a refusal; a clock past any table is refused rather than
/// indexed past. The host test `every_clock_in_every_tree_reaches_a_root_with_every_word_dividing_by_one`
/// walks every clock.
#[kani::proof]
#[kani::unwind(3)]
fn clock_rate_is_total() {
    let rates = ClockSourceRates {
        oscillator_hertz: 24_000_000,
        phase_locked_loop_0_hertz: 1_000_000_000,
        phase_locked_loop_1_hertz: 1_000_000_000,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_clock_hertz: [50_000_000; BoardClock::COUNT],
    };
    let mut system =
        [0u32; SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0.index() as usize + 1];
    system[SYSTEM_CLOCK_BUS_ROOT.index() as usize] = kani::any();
    system[SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0.index() as usize] =
        kani::any();
    let words = ClockWords::new().with_system(&system);
    if let Ok(hertz) = clock_hertz(
        RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
        &words,
        &rates,
    ) {
        assert!(hertz <= 1_188_000_000);
    }
    let clock = RateClock::System(SYSTEM_CLOCK_TREE.len() as u32);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::UnknownClock { clock })
    );
    let clock = RateClock::SystemTopGroup(SYSTEM_TOP_GROUP_CLOCK_TREE.len() as u32);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::UnknownClock { clock })
    );
    let clock = RateClock::AlwaysOn(ALWAYS_ON_CLOCK_TREE.len() as u32);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::UnknownClock { clock })
    );
    let clock = RateClock::ImageSignalProcessor(IMAGE_SIGNAL_PROCESSOR_CLOCK_TREE.len() as u32);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::UnknownClock { clock })
    );
    let clock = RateClock::VideoOutput(VIDEO_OUTPUT_CLOCK_TREE.len() as u32);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::UnknownClock { clock })
    );
}

/// Falsification: replayable `falsifications/verification.a_zero_divider_is_refused.patch`
/// **A divider field that reads zero is refused**: for any `bus_root` word and any `axi_cfg0` word
/// whose low 24 bits read zero, `axi_cfg0` is refused as a zero divider, never given a rate.
#[kani::proof]
#[kani::unwind(4)]
fn a_zero_divider_is_refused() {
    let bus_root: u32 = kani::any();
    let axi_cfg0: u32 = kani::any();
    kani::assume(axi_cfg0 & CLOCK_DIVIDER_MASK == 0);
    let mut system =
        [0u32; SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0.index() as usize + 1];
    system[SYSTEM_CLOCK_BUS_ROOT.index() as usize] = bus_root;
    system[SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0.index() as usize] = axi_cfg0;
    let words = ClockWords::new().with_system(&system);
    let rates = ClockSourceRates {
        oscillator_hertz: 24_000_000,
        phase_locked_loop_0_hertz: 1_000_000_000,
        phase_locked_loop_1_hertz: 1_000_000_000,
        phase_locked_loop_2_hertz: 1_188_000_000,
        board_clock_hertz: [50_000_000; BoardClock::COUNT],
    };
    let clock = RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0);
    assert_eq!(
        clock_hertz(clock, &words, &rates),
        Err(RateError::ZeroDivider { clock })
    );
}

/// Falsification: replayable `falsifications/verification.after_a_refusal_the_teardown_makes_no_further_write.patch`
/// **After a refusal, the teardown makes no further write**: for any plan of three STG teardown
/// steps, with any identifiers, any bound up to two and any register contents, each step the walk
/// takes writes once, a refusal after the step's write (a clock not gated or a reset not asserted)
/// adds that one write, any other refusal adds none, and no write follows.
#[kani::proof]
#[kani::unwind(26)]
fn after_a_refusal_the_teardown_makes_no_further_write() {
    let steps = [
        any_tear_down_step(),
        any_tear_down_step(),
        any_tear_down_step(),
    ];
    let maximum_status_reads: u32 = kani::any();
    kani::assume(maximum_status_reads <= 2);
    let mut window = AnyWindow::new();
    match tear_down(
        &SYSTEM_TOP_GROUP,
        TearDownPlan::new(&steps),
        &mut window,
        maximum_status_reads,
    ) {
        Ok(done) => {
            assert_eq!(done.steps_taken(), 3);
            assert_eq!(window.writes(), 3);
        }
        Err(refused) => {
            assert!(refused.step_index() < 3);
            let wrote = match refused.error() {
                Error::ClockNotDisabled { .. } | Error::ResetNotAsserted { .. } => 1,
                _ => 0,
            };
            assert_eq!(window.writes(), refused.step_index() + wrote);
            let last = window.accesses().last().copied().flatten();
            if wrote == 1 && maximum_status_reads > 0 {
                assert!(matches!(last, Some(Logged::Read { .. })));
            }
        }
    }
}

/// Falsification: replayable `falsifications/verification.each_teardown_write_changes_only_the_bits_its_step_names.patch`
/// **Each teardown write changes only the bits its step names**: for any STG teardown step and any
/// register contents, a gate writes the word it read with bit 31 clear, and a reset assert writes
/// the assert word it read with only the line's bit set.
#[kani::proof]
#[kani::unwind(26)]
fn each_teardown_write_changes_only_the_bits_its_step_names() {
    let step = any_tear_down_step();
    let steps = [step];
    let mut window = AnyWindow::new();
    let _ = tear_down(&SYSTEM_TOP_GROUP, TearDownPlan::new(&steps), &mut window, 1);
    let accesses = window.accesses();
    let mut index = 1;
    while index < accesses.len() {
        if let (
            Some(Logged::Read {
                offset: read_at,
                value: found,
            }),
            Some(Logged::Write { offset, value }),
        ) = (accesses[index - 1], accesses[index])
        {
            assert_eq!(read_at, offset);
            match step {
                TearDownStep::DisableClock(_) => assert_eq!(value, found & !CLOCK_ENABLE),
                TearDownStep::AssertReset(reset) => {
                    let bit = SYSTEM_TOP_GROUP.reset_bit(reset).unwrap();
                    assert_eq!(value, found | bit.mask);
                }
            }
        }
        index += 1;
    }
    assert!(window.writes() <= 1);
}
