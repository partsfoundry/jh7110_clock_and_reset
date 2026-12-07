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
fn split_provider(phandle: u32, name: &[u8]) -> Result<Option<&'static [u8]>, ()> {
    if name != b"compatible" {
        Ok(Some(&[0, 0, 0, 1]))
    } else if phandle.is_multiple_of(2) {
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
    match kani::any::<u8>() % 3 {
        0 => clock_offset_is_an_own_word(&SYSTEM_TOP_GROUP),
        1 => clock_offset_is_an_own_word(&ALWAYS_ON),
        _ => clock_offset_is_an_own_word(&SYSTEM),
    }
}

/// The body of the harness above for one domain.
fn clock_offset_is_an_own_word<D>(domain: &Domain<D>) {
    let index: u32 = kani::any();
    match domain.clock_offset(ClockId::new(index)) {
        None => {
            assert!(index >= domain.clocks());
        }
        Some(offset) => {
            assert!(index < domain.clocks());
            assert_eq!(offset % 4, 0);
            assert!(offset < 4 * domain.clocks());
            assert!(offset + 4 <= domain.reset_assert());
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
    match kani::any::<u8>() % 3 {
        0 => reset_line_is_an_own_bit(&SYSTEM_TOP_GROUP),
        1 => reset_line_is_an_own_bit(&ALWAYS_ON),
        _ => reset_line_is_an_own_bit(&SYSTEM),
    }
}

/// The body of the harness above for one domain.
fn reset_line_is_an_own_bit<D>(domain: &Domain<D>) {
    let id: u32 = kani::any();
    match domain.reset_bit(ResetId::new(id)) {
        None => {
            assert!(id >= domain.resets());
        }
        Some(bit) => {
            assert!(id < domain.resets());
            assert_eq!(bit.assert_offset % 4, 0);
            assert_eq!(bit.status_offset % 4, 0);
            let word = bit.assert_offset - domain.reset_assert();
            assert_eq!(word, bit.status_offset - domain.reset_status());
            assert_eq!(word, (id / 32) * 4);
            assert_eq!(bit.mask, 1u32 << (id % 32));
            assert!(bit.mask.is_power_of_two());
        }
    }
}

/// Falsification: replayable `falsifications/verification.every_fixed_plan_ungates_its_clocks_before_releasing_a_reset.patch`
/// **Every fixed plan ungates its clocks before it releases a reset**: the TRNG's, the PMIC
/// bus's, both SD/MMC slots' and the PCI Express ports' plans hold only ids inside their own
/// domain, put every clock step ahead of every reset release, and choose a clock's parent before
/// enabling that clock. The Ethernet controller's two-domain plan has a harness of its own below.
#[kani::proof]
#[kani::unwind(10)]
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
    let plan = GMAC0_BRING_UP
        .with_transmit_parent(GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX);
    assert!(is_gmac0_in_order(&plan));
    let plan = GMAC0_BRING_UP.with_transmit_parent(TransmitParent::GigabitTransmit);
    assert!(is_gmac0_in_order(&plan));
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
    let specifier = |phandle: u32, id: u32| {
        let ([p0, p1, p2, p3], [i0, i1, i2, i3]) = (phandle.to_be_bytes(), id.to_be_bytes());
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
            assert_eq!(parent_id, SYSCLK_GMAC0_GTXCLK.index());
            assert_eq!(transmit_parent, TransmitParent::GigabitTransmit);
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
    let properties = DeviceProperties {
        clocks: Some(&clocks[..clocks_length]),
        resets: Some(&resets[..resets_length]),
    };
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
    let properties = DeviceProperties {
        clocks: Some(&bytes[..length]),
        resets: None,
    };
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
    let properties = DeviceProperties {
        clocks: Some(&specifier[..]),
        resets: None,
    };
    let result = first_error_of_three(DeviceSpecifiers::new(properties, provider));
    let [p0, p1, p2, p3, ..] = specifier;
    let phandle = u32::from_be_bytes([p0, p1, p2, p3]);
    let property = "clocks";
    if !has_cells {
        assert_eq!(
            result,
            Some(Error::ProviderCellsUnreadable { property, phandle })
        );
    } else if cells == [0, 0, 0, 1] {
        assert_eq!(result, None);
    } else {
        assert_eq!(
            result,
            Some(Error::ProviderNotOneCell { property, phandle })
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
}

fn check_reset_bit_physical_address<D>(domain: &Domain<D>) {
    let location = any_location::<D>();
    let reset = ResetId::new(kani::any());
    let expected = match domain.reset_bit(reset) {
        Some(bit) => match (
            word_physical_address_without_wrapping(&location, bit.assert_offset),
            word_physical_address_without_wrapping(&location, bit.status_offset),
        ) {
            (Some(assert_physical_address), Some(status_physical_address)) => {
                Some(ResetBitPhysicalAddress {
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
        domain.reset_bit_physical_address(&location, reset),
        expected
    );
}

/// Falsification: replayable `falsifications/verification.a_reset_bit_physical_address_is_two_whole_words_of_the_window.patch`
/// **A reset's addresses are two whole words of the window**: for every domain, location and
/// index, `reset_bit_physical_address` answers the assert and status words' addresses with the line's mask,
/// exactly when the domain has the reset and both words are inside the window, addressable and
/// aligned.
#[kani::proof]
fn a_reset_bit_physical_address_is_two_whole_words_of_the_window() {
    check_reset_bit_physical_address(&SYSTEM_TOP_GROUP);
    check_reset_bit_physical_address(&ALWAYS_ON);
    check_reset_bit_physical_address(&SYSTEM);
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
