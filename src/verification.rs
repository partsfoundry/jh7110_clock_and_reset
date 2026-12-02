//! **Machine-checked proofs (Kani) of the domains and plans**, run with `cargo kani`. The domains
//! and plans are this crate's own constants and the device-tree properties are symbolic bytes, so
//! each harness covers every word and every property value inside its stated bound.

use super::*;

/// One of the three domains this crate describes, chosen by the solver.
fn any_domain() -> Domain {
    match kani::any::<u8>() % 3 {
        0 => SYSTEM_TOP_GROUP,
        1 => ALWAYS_ON,
        _ => SYSTEM,
    }
}

/// True when every id in `plan` is inside `domain`, no clock is selected a parent after it was
/// enabled, and no clock step comes after a reset release.
fn ungates_before_releasing(plan: &[Step], domain: &Domain) -> bool {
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

/// The phandle lookup a caller supplies, modeled as a SYS controller with one cell. Every
/// specifier in the bytes the solver chooses therefore reaches the id bounds check, which is
/// the step that makes a store. The solver cannot afford a lookup that answers differently on
/// every call (the plan harnesses then run for over an hour), nor more than three specifiers, so
/// another provider and an error are covered by the host tests, not proved. A partial specifier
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
    let domain = any_domain();
    let index: u32 = kani::any();
    match domain.clock_offset(index) {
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
    let domain = any_domain();
    let id: u32 = kani::any();
    match domain.reset_bit(id) {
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
/// **Every fixed plan ungates its clocks before it releases a reset**: the TRNG's, both halves
/// of the Ethernet controller's, the PMIC bus's, both SD/MMC slots' and the PCI Express ports' plans, and the v1.3B
/// transmit parent walked before the Ethernet controller's always-on half, hold only ids inside
/// their own domain, put every clock step ahead of every reset release, and choose a clock's
/// parent before enabling that clock.
#[kani::proof]
#[kani::unwind(10)]
fn every_fixed_plan_ungates_its_clocks_before_releasing_a_reset() {
    assert!(ungates_before_releasing(
        ENTROPY_BRING_UP,
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(GMAC0_SYSTEM_BRING_UP, &SYSTEM));
    assert!(ungates_before_releasing(
        GMAC0_ALWAYS_ON_BRING_UP,
        &ALWAYS_ON
    ));
    assert!(ungates_before_releasing(
        POWER_MANAGEMENT_CHIP_BUS_BRING_UP,
        &SYSTEM
    ));
    assert!(ungates_before_releasing(SD_IO_BRING_UP[0], &SYSTEM));
    assert!(ungates_before_releasing(SD_IO_BRING_UP[1], &SYSTEM));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_BRING_UP,
        &SYSTEM
    ));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[0],
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(
        PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP[1],
        &SYSTEM_TOP_GROUP
    ));
    assert!(ungates_before_releasing(
        &with_parent_first(GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX),
        &ALWAYS_ON
    ));
}

/// `parent` followed by [`GMAC0_ALWAYS_ON_BRING_UP`], the order a caller walks them in.
fn with_parent_first(parent: Step) -> [Step; 6] {
    let mut plan = [parent; 6];
    let mut i = 0;
    while i < GMAC0_ALWAYS_ON_BRING_UP.len() {
        plan[i + 1] = GMAC0_ALWAYS_ON_BRING_UP[i];
        i += 1;
    }
    plan
}

/// Falsification: replayable `falsifications/verification.a_transmit_parent_from_the_tree_is_one_of_the_clocks_two_inputs.patch`
/// **A transmit parent read from a tree is one of `gmac0_tx`'s two inputs**: for one
/// `assigned-clocks` specifier and one `assigned-clock-parents` specifier, each naming `aoncrg` or
/// `syscrg` with any clock id, an assigned step selects a parent of `gmac0_tx` and no other clock,
/// with mux input 0 or 1, and walked before [`GMAC0_ALWAYS_ON_BRING_UP`] it keeps that plan's
/// order: the parent is chosen while the clock is gated, ahead of every reset release.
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
fn transmit_parent_is_an_input(clock_phandle: u32, clock: u32, parent_phandle: u32, parent: u32) {
    let specifier = |phandle: u32, id: u32| {
        let ([p0, p1, p2, p3], [i0, i1, i2, i3]) = (phandle.to_be_bytes(), id.to_be_bytes());
        [p0, p1, p2, p3, i0, i1, i2, i3]
    };
    let clocks = specifier(clock_phandle, clock);
    let parents = specifier(parent_phandle, parent);

    if let Ok(Some(step)) = gmac0_transmit_parent(Some(&clocks), Some(&parents), split_provider) {
        assert!(matches!(
            step,
            Step::SelectParent {
                clock: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
                parent: 0 | 1,
            }
        ));
        assert!(ungates_before_releasing(
            &with_parent_first(step),
            &ALWAYS_ON
        ));
    }
}

/// Falsification: replayable `falsifications/verification.a_device_plan_from_specifiers_ungates_before_it_releases.patch`
/// **A plan built from a device's specifiers holds only usable steps, in order**: for two
/// clock specifiers and one reset specifier of any bytes, answered by a SYS controller, the
/// plan has at most `MAXIMUM_DEVICE_STEPS` steps, every id in the SYS domain's bounds, every
/// clock step ahead of every reset release.
#[kani::proof]
#[kani::unwind(24)]
fn a_device_plan_from_specifiers_ungates_before_it_releases() {
    let clocks: [u8; 16] = kani::any();
    let resets: [u8; 8] = kani::any();
    let properties = DeviceProperties {
        clocks: Some(&clocks[..]),
        resets: Some(&resets[..]),
    };

    if let Ok(device) = DevicePlan::from_specifiers(properties, system_provider) {
        assert!(device.plan().len() <= MAXIMUM_DEVICE_STEPS);
        assert!(ungates_before_releasing(device.plan(), &SYSTEM));
    }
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
    let result = DevicePlan::from_specifiers(properties, system_provider);
    if length.is_multiple_of(8) {
        assert!(!matches!(result, Err(Error::PartialSpecifier { .. })));
    } else {
        assert_eq!(
            result,
            Err(Error::PartialSpecifier {
                property: "clocks",
                length_bytes: length,
            })
        );
    }
}

/// Falsification: replayable `falsifications/verification.a_provider_without_one_cell_is_refused.patch`
/// **A provider without exactly one cell is refused**: for one `clocks` specifier of any phandle
/// and id, whose provider answers `#clock-cells` with any four bytes or not at all and calls
/// itself the SYS controller, the plan is refused as [`Error::ProviderNotOneCell`] naming that
/// phandle exactly when the answer is not one cell. The stride of the rest of the list is unknown
/// then, so nothing after it is read as a specifier.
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
    let result = DevicePlan::from_specifiers(properties, provider);
    let one_cell = has_cells && cells == [0, 0, 0, 1];
    if one_cell {
        assert!(result.is_ok());
    } else {
        let [p0, p1, p2, p3, ..] = specifier;
        assert_eq!(
            result,
            Err(Error::ProviderNotOneCell {
                property: "clocks",
                phandle: u32::from_be_bytes([p0, p1, p2, p3]),
            })
        );
    }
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
